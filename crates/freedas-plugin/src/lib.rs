//! Plugin host: WASM, JS, and process plugins.
//!
//! Plugins are discovered under `<project>/.freedas/plugins/` and
//! `~/.config/freedas/plugins/`. A plugin is a `.wasm`, `.js`/`.ts` file, a directory
//! containing one, or a `freedas-plugin.json` manifest that names the entry file.
//!
//! # Safety boundary
//!
//! WASM plugins run in a wasmtime store with no WASI and no host imports, so they cannot
//! read the filesystem, open sockets, or inspect the environment. Each call is bounded by
//! a fuel budget and a linear-memory cap. JS plugins run in a QuickJS context with only the
//! `freedas` global, under a memory cap and a wall-clock interrupt.
//!
//! Process plugins are executables and are therefore trusted code once started. A process
//! plugin runs only when its file hash is recorded in `<data>/trusted_plugins.json`; the
//! first run requires `FREEDAS_PLUGIN_TRUST=1`, which records the hash and asks again
//! whenever the file changes. Path-based WASM/JS entries need the same approval before
//! they load. Processes are spawned with a cleared environment plus a small
//! allowlist, and get a single JSON-RPC line before being stopped.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Component as PathComponent, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use wasmtime::component::{Component, Linker as ComponentLinker};
use wasmtime::{Engine, Linker, Memory, Module, Store, StoreLimits, StoreLimitsBuilder};

const MANIFEST_FILE: &str = "freedas-plugin.json";
const NO_INIT: &str = "plugin has no init export";
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
const PROCESS_REAP_TIMEOUT: Duration = Duration::from_millis(200);
const WASM_FUEL: u64 = 200_000_000;
const WASM_MEMORY_LIMIT: usize = 64 * 1024 * 1024;
const JS_MEMORY_LIMIT: usize = 64 * 1024 * 1024;
const JS_TIME_LIMIT: Duration = Duration::from_secs(2);
const MAX_HOOK_FAILURES: u32 = 3;
const TRUST_FILE: &str = "trusted_plugins.json";
const TRUST_ENV: &str = "FREEDAS_PLUGIN_TRUST";
/// Explicit headless/CI opt-in mirroring `Config::trust_project_code`.
const TRUST_PROJECT_ENV: &str = "FREEDAS_TRUST_PROJECT_CODE";
const MAX_MANIFEST_BYTES: usize = 1024 * 1024;
const MAX_TRUST_BYTES: usize = 4 * 1024 * 1024;
const MAX_JS_BYTES: usize = 4 * 1024 * 1024;
const MAX_WASM_BYTES: usize = 32 * 1024 * 1024;
const MAX_PROCESS_BINARY_BYTES: u64 = 128 * 1024 * 1024;
const MAX_PROCESS_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const MAX_REGISTRY_JSON_BYTES: usize = 8 * 1024 * 1024;
const MAX_TARBALL_BYTES: usize = 32 * 1024 * 1024;
const MAX_UNPACKED_BYTES: u64 = 64 * 1024 * 1024;
const MAX_TAR_ENTRIES: usize = 4096;

/// Variables a process plugin inherits. Provider keys, tokens, and the rest of the
/// host environment are deliberately absent.
const PROCESS_ENV_ALLOWLIST: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TMPDIR",
    "TERM",
    "SYSTEMROOT",
    "COMSPEC",
];

/// How a plugin is executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginKind {
    /// WebAssembly module or component. Sandboxed, no filesystem or network access.
    Wasm,
    /// JavaScript running in QuickJS.
    Js,
    /// Executable sidecar speaking JSON-RPC over stdio.
    Process,
}

impl PluginKind {
    /// Detect a kind from a file extension, with or without a leading dot.
    ///
    /// `.json` is not a plugin kind; only a manifest names a process plugin.
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.trim_start_matches('.') {
            "wasm" => Some(Self::Wasm),
            "js" | "ts" | "mjs" | "cjs" => Some(Self::Js),
            _ => None,
        }
    }

    /// Parse the `kind` value of a manifest.
    pub fn from_name(kind: &str) -> Option<Self> {
        match kind {
            "wasm" => Some(Self::Wasm),
            "js" | "ts" | "javascript" => Some(Self::Js),
            "process" | "sidecar" => Some(Self::Process),
            _ => None,
        }
    }

    /// Canonical manifest name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wasm => "wasm",
            Self::Js => "js",
            Self::Process => "process",
        }
    }
}

/// A plugin found on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginInfo {
    pub id: String,
    pub kind: PluginKind,
    pub path: PathBuf,
}

/// Contents of `freedas-plugin.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginManifest {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub entry: String,
    #[serde(default)]
    pub options: Map<String, Value>,
    /// A required plugin's hook failures are logged loudly instead of skipped.
    #[serde(default)]
    pub required: bool,
}

/// Scan the project and global plugin directories, plus npm-installed plugins
/// under `<data>/plugins/`.
///
/// The project directory wins when both define the same plugin ID.
pub fn discover(project_root: &Path) -> Vec<PluginInfo> {
    discover_entries(project_root, trust_project_code_opt_in())
        .into_iter()
        .map(|(info, _)| info)
        .collect()
}

/// Discover plugins for a session using explicit `Config::trust_project_code`
/// (or `FREEDAS_TRUST_PROJECT_CODE`) approval for sandboxed project plugins.
pub fn discover_configured(project_root: &Path, allow_project_code: bool) -> Vec<ConfiguredPlugin> {
    discover_entries(project_root, allow_project_code)
        .into_iter()
        .map(|(info, project_trusted)| ConfiguredPlugin {
            plugin: Plugin::from(info).with_project_trust(project_trusted),
            options: Value::Object(Map::new()),
        })
        .collect()
}

fn discover_entries(project_root: &Path, allow_project_code: bool) -> Vec<(PluginInfo, bool)> {
    let paths = freedas_core::Paths::resolve(project_root.to_path_buf());
    let project = project_root.join(".freedas").join("plugins");
    let global = paths.config_dir.join("plugins");
    let installed = paths.data_dir.join("plugins");
    let approved_project = allow_project_code || trust_project_code_opt_in();

    let mut seen = HashSet::new();
    let mut plugins = Vec::new();
    for info in scan_plugins(&project) {
        // Auto-discovered project plugins are repo-controlled code: apply the
        // same hash trust as configured path entries before they can load.
        let is_sandboxed = matches!(info.kind, PluginKind::Wasm | PluginKind::Js);
        if is_sandboxed && let Err(e) = ensure_config_plugin_trusted(&info, allow_project_code) {
            eprintln!("plugin {}: {e}", info.id);
            continue;
        }
        if seen.insert(info.id.clone()) {
            plugins.push((info, is_sandboxed && approved_project));
        }
    }
    for info in scan_plugins(&global)
        .into_iter()
        .chain(scan_installed(&installed))
    {
        if seen.insert(info.id.clone()) {
            plugins.push((info, false));
        }
    }
    plugins
}

/// A plugin from the `plugin` config array together with its `options`, which
/// are passed to [`Plugin::initialize`] as the config JSON.
#[derive(Debug, Clone)]
pub struct ConfiguredPlugin {
    pub plugin: Plugin,
    pub options: Value,
}

impl ConfiguredPlugin {
    pub fn initialize(&self) -> Result<String, String> {
        self.plugin.initialize(&self.options.to_string())
    }
}

/// Resolve the `plugin` config array into loadable plugins.
///
/// Entries are a bare package/path (`"@acme/freedas-plugin"`,
/// `"./plugins/x.wasm"`) or the tuple/map form with `options`. Relative paths
/// resolve against the project's `.freedas/` directory, then the global config
/// directory, then the project root. npm names resolve to the newest
/// `<data>/plugins/<name>@<version>` directory.
pub fn discover_from_config(
    specs: &[freedas_core::config::PluginSpec],
    data_dir: &Path,
    project_root: &Path,
    global_root: &Path,
) -> Vec<ConfiguredPlugin> {
    discover_from_config_with_approval(
        specs,
        data_dir,
        project_root,
        global_root,
        trust_project_code_opt_in(),
    )
}

/// Resolve the `plugin` config array, requiring the same explicit hash trust
/// as process plugins for path-based WASM/JS entries (project-sourced code
/// fails closed: unapproved entries are skipped with instructions instead of
/// loaded). Registry packages skip the check; they were explicitly installed.
/// `allow_project_code` mirrors `Config::trust_project_code`.
pub fn discover_from_config_with_approval(
    specs: &[freedas_core::config::PluginSpec],
    data_dir: &Path,
    project_root: &Path,
    global_root: &Path,
    allow_project_code: bool,
) -> Vec<ConfiguredPlugin> {
    let mut seen = HashSet::new();
    let mut plugins = Vec::new();
    for spec in specs {
        let (package, options) = match spec {
            freedas_core::config::PluginSpec::Simple(package) => {
                (package.as_str(), serde_json::json!({}))
            }
            freedas_core::config::PluginSpec::WithOptions { package, options } => {
                (package.as_str(), options.clone())
            }
        };
        let (expanded, from_path) = classify_spec(package, project_root);
        let Some(info) =
            resolve_expanded_spec(&expanded, from_path, data_dir, project_root, global_root)
        else {
            eprintln!("plugin {package}: not found");
            continue;
        };
        // shortcut: non-registry WASM/JS is repo-controlled until approved.
        let is_path_sandbox = from_path && matches!(info.kind, PluginKind::Wasm | PluginKind::Js);
        if is_path_sandbox && let Err(e) = ensure_config_plugin_trusted(&info, allow_project_code) {
            eprintln!("plugin {package}: {e}");
            continue;
        }
        if seen.insert(info.id.clone()) {
            let project_trusted =
                is_path_sandbox && (allow_project_code || trust_project_code_opt_in());
            plugins.push(ConfiguredPlugin {
                plugin: Plugin::from(info).with_project_trust(project_trusted),
                options,
            });
        }
    }
    plugins
}

fn classify_spec(package: &str, project_root: &Path) -> (String, bool) {
    let expanded = expand_tilde(package, project_root);
    let is_path = expanded.starts_with('.')
        || expanded.starts_with('/')
        || Path::new(&expanded).is_absolute();
    (expanded, is_path)
}

fn resolve_expanded_spec(
    expanded: &str,
    is_path: bool,
    data_dir: &Path,
    project_root: &Path,
    global_root: &Path,
) -> Option<PluginInfo> {
    if is_path {
        let path = if Path::new(expanded).is_absolute() {
            let abs = PathBuf::from(expanded);
            abs.exists().then_some(abs)?
        } else {
            let project_freedas = project_root.join(".freedas");
            [project_freedas.as_path(), global_root, project_root]
                .into_iter()
                .find_map(|base| {
                    let base_canon = fs::canonicalize(base).ok()?;
                    let candidate = base.join(expanded);
                    let cand_canon = fs::canonicalize(&candidate).ok()?;
                    cand_canon.starts_with(&base_canon).then_some(candidate)
                })?
        };
        return plugin_at(&path);
    }
    let dir = installed_package_dir(expanded, data_dir)?;
    installed_plugin(&dir)
}

/// Expand a leading `~` to the user's home directory.
fn expand_tilde(spec: &str, project_root: &Path) -> String {
    let Some(rest) = spec.strip_prefix('~') else {
        return spec.to_owned();
    };
    if !rest.is_empty() && !rest.starts_with('/') {
        return spec.to_owned();
    }
    let home = freedas_core::Paths::resolve(project_root.to_path_buf()).home;
    format!("{}{rest}", home.display())
}

fn plugin_at(path: &Path) -> Option<PluginInfo> {
    if path.is_dir() {
        return installed_plugin(path);
    }
    let kind = kind_of_file(path)?;
    let id = match load_manifest(path) {
        Some(manifest) => manifest.id,
        None => path.file_stem()?.to_str()?.to_owned(),
    };
    Some(PluginInfo {
        id,
        kind,
        path: path.to_path_buf(),
    })
}

fn is_valid_pkg_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && !segment.contains("..")
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn split_npm_package(name: &str) -> Option<(Option<&str>, &str)> {
    match name.strip_prefix('@') {
        Some(scoped) => {
            let (scope, package) = scoped.split_once('/')?;
            (is_valid_pkg_segment(scope) && is_valid_pkg_segment(package))
                .then_some((Some(scope), package))
        }
        None => is_valid_pkg_segment(name).then_some((None, name)),
    }
}

/// Newest installed `<name>@<version>` directory for an npm package name.
fn installed_package_dir(name: &str, data_dir: &Path) -> Option<PathBuf> {
    let root = data_dir.join("plugins");
    match split_npm_package(name)? {
        (Some(scope), package) => newest_version(&root.join(format!("@{scope}")), package),
        (None, package) => newest_version(&root, package),
    }
}

fn newest_version(dir: &Path, name: &str) -> Option<PathBuf> {
    let mut best: Option<(String, PathBuf)> = None;
    for entry in fs::read_dir(dir).ok()?.flatten() {
        if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy().to_string();
        let Some(version) = file_name
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('@'))
        else {
            continue;
        };
        let path = entry.path();
        if best
            .as_ref()
            .is_none_or(|(current, _)| version_cmp(version, current).is_gt())
        {
            best = Some((version.to_owned(), path));
        }
    }
    best.map(|(_, path)| path)
}

/// Semver ordering, falling back to a plain string comparison for tags that do not
/// parse. Prerelease identifiers order after the release (`1.0.0 > 1.0.0-rc.1`) and
/// numeric identifiers compare numerically.
fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;

    fn parse(version: &str) -> Option<(Vec<u64>, Vec<&str>)> {
        let (core, pre) = match version.split_once('-') {
            Some((core, pre)) => (core, pre.split('.').collect()),
            None => (version, Vec::new()),
        };
        let numbers = core
            .split('.')
            .map(|part| part.parse::<u64>().ok())
            .collect::<Option<Vec<u64>>>()?;
        Some((numbers, pre))
    }

    let (Some((a_core, a_pre)), Some((b_core, b_pre))) = (parse(a), parse(b)) else {
        return a.cmp(b);
    };
    for (left, right) in a_core.iter().zip(&b_core) {
        match left.cmp(right) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    match a_core.len().cmp(&b_core.len()) {
        Ordering::Equal => {}
        other => return other,
    }
    match (a_pre.is_empty(), b_pre.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    for (left, right) in a_pre.iter().zip(&b_pre) {
        let ordering = match (left.parse::<u64>(), right.parse::<u64>()) {
            (Ok(left), Ok(right)) => left.cmp(&right),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => left.cmp(right),
        };
        match ordering {
            Ordering::Equal => {}
            other => return other,
        }
    }
    a_pre.len().cmp(&b_pre.len())
}

/// Entry point of an installed package: its `package.json` `freedas` field,
/// else the usual index files.
fn installed_plugin(dir: &Path) -> Option<PluginInfo> {
    if let Some(info) = package_entry(dir) {
        return Some(info);
    }
    plugin_in_dir(dir)
}

fn package_entry(dir: &Path) -> Option<PluginInfo> {
    let text = read_capped_utf8(&dir.join("package.json"), MAX_MANIFEST_BYTES, true).ok()?;
    let package: Value = serde_json::from_str(&text).ok()?;
    let id = package
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| {
            let name = dir.file_name()?.to_str()?;
            Some(name.split('@').next()?.to_owned())
        })?;
    let entry = match package.get("freedas")? {
        Value::String(entry) => entry.clone(),
        Value::Object(map) => map.get("entry")?.as_str()?.to_owned(),
        _ => return None,
    };
    let path = contained_join(dir, &entry)?;
    let kind = kind_of_file(&path)?;
    Some(PluginInfo { id, kind, path })
}

/// Join a manifest- or package-declared relative entry onto `dir`, refusing paths that
/// escape it. Returns `None` when the entry is absolute, traverses upward, or resolves
/// outside `dir`.
fn contained_join(dir: &Path, entry: &str) -> Option<PathBuf> {
    let rel = Path::new(entry);
    if rel.is_absolute()
        || rel
            .components()
            .any(|part| !matches!(part, PathComponent::Normal(_) | PathComponent::CurDir))
    {
        return None;
    }
    let base = fs::canonicalize(dir).ok()?;
    let path = fs::canonicalize(base.join(rel)).ok()?;
    path.starts_with(&base).then_some(path)
}

fn scan_installed(dir: &Path) -> Vec<PluginInfo> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut plugins = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if name.starts_with('@') {
            if let Ok(scoped) = fs::read_dir(&path) {
                for package in scoped.flatten() {
                    if package.file_type().is_ok_and(|ft| ft.is_dir())
                        && let Some(info) = installed_plugin(&package.path())
                    {
                        plugins.push(info);
                    }
                }
            }
        } else if let Some(info) = installed_plugin(&path) {
            plugins.push(info);
        }
    }
    plugins.sort_by(|a, b| a.id.cmp(&b.id));
    plugins
}

/// Load a manifest from a file or from `freedas-plugin.json` inside a directory.
///
/// Returns `None` for a missing file, symlinked manifest, oversized file, invalid
/// JSON, or a manifest missing `id`, `kind`, or `entry`.
pub fn load_manifest(path: &Path) -> Option<PluginManifest> {
    let file = if path.is_dir() {
        path.join(MANIFEST_FILE)
    } else {
        path.to_path_buf()
    };
    let text = read_capped_utf8(&file, MAX_MANIFEST_BYTES, true).ok()?;
    let manifest: PluginManifest = serde_json::from_str(&text).ok()?;
    if manifest.id.is_empty() || manifest.kind.is_empty() || manifest.entry.is_empty() {
        return None;
    }
    Some(manifest)
}

/// Hook names a plugin may subscribe to.
/// Events that must never degrade to a silent no-op on plugin failure.
const SENSITIVE_HOOKS: &[&str] = &["permission.ask", "tool.before", "gate.result"];

pub fn hooks_available() -> Vec<&'static str> {
    vec![
        "session.start",
        "session.end",
        "prompt",
        "tool.before",
        "tool.after",
        "model.request",
        "model.response",
        "permission.ask",
        "gate.result",
    ]
}

/// An initialized-capable plugin handle.
#[derive(Debug, Clone)]
pub struct Plugin {
    pub id: String,
    pub kind: PluginKind,
    /// Entry file, or a directory holding a `freedas-plugin.json` manifest.
    pub path: PathBuf,
    project_trusted: bool,
}

impl From<PluginInfo> for Plugin {
    fn from(info: PluginInfo) -> Self {
        Self::new(info.id, info.kind, info.path)
    }
}

impl Plugin {
    /// Construct a plugin handle that fails closed until hash-approved.
    pub fn new(id: impl Into<String>, kind: PluginKind, path: PathBuf) -> Self {
        Self {
            id: id.into(),
            kind,
            path,
            project_trusted: false,
        }
    }

    fn with_project_trust(mut self, project_trusted: bool) -> Self {
        self.project_trusted =
            project_trusted && matches!(self.kind, PluginKind::Wasm | PluginKind::Js);
        self
    }

    /// Run the plugin's init entry point with `config_json`.
    ///
    /// Every failure is returned as `Err`; bad files, bad JSON, missing exports, and
    /// traps never panic.
    pub fn initialize(&self, config_json: &str) -> Result<String, String> {
        let entry = self.resolve_entry()?;
        match self.kind {
            PluginKind::Wasm => {
                let bytes = verify_and_read_entry(&entry, MAX_WASM_BYTES, self.project_trusted)?;
                wasm_call(&bytes, ComponentCall::Init(config_json))
            }
            PluginKind::Js => {
                let bytes = verify_and_read_entry(&entry, MAX_JS_BYTES, self.project_trusted)?;
                js_call(&entry, bytes, ComponentCall::Init(config_json))
            }
            PluginKind::Process => process_init(&entry, config_json),
        }
    }

    /// Run one lifecycle hook. Returns the plugin's replacement payload, or
    /// `None` when the plugin does not handle the event or leaves it unchanged.
    ///
    /// Failures are logged. A plugin that fails three hooks in a row is disabled for the
    /// rest of the process. A manifest marked `required` fails closed: its hook
    /// errors (including the disabled-plugin error) are returned as `Err` so the
    /// caller blocks instead of proceeding without the hook. Other plugins
    /// degrade to `Ok(None)`.
    pub fn hook(&self, event: &str, payload: &str) -> Result<Option<String>, String> {
        match self.try_hook(event, payload) {
            Ok(out) => Ok(out),
            Err(error) => {
                // Security-relevant hooks fail closed regardless of the
                // `required` flag: "no opinion" cannot silently stand in for
                // a permission gate, input rewrite, or gate verdict.
                if self.is_required() || SENSITIVE_HOOKS.contains(&event) {
                    eprintln!(
                        "plugin {} is required and failed hook {event}: {error}",
                        self.id
                    );
                    Err(error)
                } else {
                    eprintln!("plugin {}: hook {event} failed: {error}", self.id);
                    Ok(None)
                }
            }
        }
    }

    /// [`Plugin::hook`] with errors surfaced, including the disabled-plugin error.
    pub fn try_hook(&self, event: &str, payload: &str) -> Result<Option<String>, String> {
        if hook_disabled(&self.id) {
            return Err(format!(
                "plugin {} disabled after {MAX_HOOK_FAILURES} consecutive hook failures",
                self.id
            ));
        }
        match self.dispatch_hook(event, payload) {
            Ok(out) => {
                reset_hook_failures(&self.id);
                Ok(out)
            }
            Err(error) => {
                record_hook_failure(&self.id);
                Err(error)
            }
        }
    }

    fn dispatch_hook(&self, event: &str, payload: &str) -> Result<Option<String>, String> {
        let entry = self.resolve_entry()?;
        let out = match self.kind {
            PluginKind::Wasm => {
                let bytes = verify_and_read_entry(&entry, MAX_WASM_BYTES, self.project_trusted)?;
                wasm_call(&bytes, ComponentCall::Hook { event, payload })?
            }
            PluginKind::Js => {
                let bytes = verify_and_read_entry(&entry, MAX_JS_BYTES, self.project_trusted)?;
                js_call(&entry, bytes, ComponentCall::Hook { event, payload })?
            }
            PluginKind::Process => process_hook(&entry, event, payload)?,
        };
        Ok(if out.trim().is_empty() || out == "null" {
            None
        } else {
            Some(out)
        })
    }

    fn is_required(&self) -> bool {
        load_manifest(&self.path).is_some_and(|manifest| manifest.required)
    }

    fn resolve_entry(&self) -> Result<PathBuf, String> {
        let manifest_path = if self.path.is_dir() {
            self.path.join(MANIFEST_FILE)
        } else if self.path.extension().is_some_and(|e| e == "json") {
            // Any JSON file that parses as a manifest is one. The canonical
            // name is `freedas-plugin.json`, but treating another name as the
            // executable entry would spawn a manifest as a binary.
            self.path.clone()
        } else {
            return Ok(self.path.clone());
        };
        let manifest = load_manifest(&manifest_path)
            .ok_or_else(|| format!("invalid plugin manifest: {}", manifest_path.display()))?;
        let base = manifest_path.parent().unwrap_or(Path::new("."));
        contained_join(base, &manifest.entry).ok_or_else(|| {
            format!(
                "plugin entry {} is missing or escapes the plugin directory",
                manifest.entry
            )
        })
    }
}

static HOOK_FAILURES: LazyLock<Mutex<HashMap<String, u32>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn hook_disabled(id: &str) -> bool {
    HOOK_FAILURES
        .lock()
        .map(|failures| {
            failures
                .get(id)
                .is_some_and(|count| *count >= MAX_HOOK_FAILURES)
        })
        .unwrap_or(false)
}

fn record_hook_failure(id: &str) {
    let Ok(mut failures) = HOOK_FAILURES.lock() else {
        return;
    };
    let count = failures.entry(id.to_owned()).or_insert(0);
    *count += 1;
    if *count == MAX_HOOK_FAILURES {
        eprintln!("plugin {id}: disabled after {MAX_HOOK_FAILURES} consecutive hook failures");
    }
}

fn reset_hook_failures(id: &str) {
    if let Ok(mut failures) = HOOK_FAILURES.lock() {
        failures.remove(id);
    }
}

fn scan_plugins(dir: &Path) -> Vec<PluginInfo> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut plugins = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with('.'))
        {
            continue;
        }
        if ft.is_dir() {
            if let Some(info) = plugin_in_dir(&path) {
                plugins.push(info);
            }
        } else if ft.is_file()
            && let Some(kind) = kind_of_file(&path)
            && let Some(stem) = path.file_stem().and_then(|stem| stem.to_str())
        {
            plugins.push(PluginInfo {
                id: stem.to_owned(),
                kind,
                path,
            });
        }
    }
    plugins.sort_by(|a, b| a.id.cmp(&b.id));
    plugins
}

fn plugin_in_dir(dir: &Path) -> Option<PluginInfo> {
    if let Some(manifest) = load_manifest(dir) {
        let kind = PluginKind::from_name(&manifest.kind)?;
        return Some(PluginInfo {
            id: manifest.id,
            kind,
            path: dir.to_path_buf(),
        });
    }
    let id = dir.file_name()?.to_str()?.to_owned();
    let canon_dir = fs::canonicalize(dir).ok()?;
    let contained_file = |path: &Path| {
        fs::canonicalize(path)
            .ok()
            .filter(|canon| canon.is_file() && canon.starts_with(&canon_dir))
    };
    for name in [
        "index.wasm",
        "index.js",
        "index.ts",
        "index.mjs",
        "index.cjs",
    ] {
        let path = dir.join(name);
        if let Some(canon) = contained_file(&path)
            && let Some(kind) = kind_of_file(&canon)
        {
            return Some(PluginInfo {
                id,
                kind,
                path: canon,
            });
        }
    }
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .collect();
    files.sort();
    for path in files {
        if path.file_name().is_some_and(|name| name == MANIFEST_FILE) {
            continue;
        }
        if let Some(canon) = contained_file(&path)
            && let Some(kind) = kind_of_file(&canon)
        {
            return Some(PluginInfo {
                id,
                kind,
                path: canon,
            });
        }
    }
    None
}

fn kind_of_file(path: &Path) -> Option<PluginKind> {
    if path.file_name().is_some_and(|name| name == MANIFEST_FILE) {
        return PluginKind::from_name(&load_manifest(path)?.kind);
    }
    PluginKind::from_extension(path.extension()?.to_str()?)
}

static WASM_ENGINE: OnceLock<Result<Engine, String>> = OnceLock::new();

fn wasm_engine() -> Result<&'static Engine, String> {
    WASM_ENGINE
        .get_or_init(|| {
            let mut config = wasmtime::Config::new();
            config.consume_fuel(true);
            config.wasm_component_model(true);
            Engine::new(&config).map_err(|e| format!("wasm engine: {e}"))
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Every store gets the memory cap and a fresh fuel budget, so a plugin that loops or
/// allocates without bound traps instead of hanging the host.
fn wasm_store(engine: &Engine) -> Result<Store<StoreLimits>, String> {
    let limits = StoreLimitsBuilder::new()
        .memory_size(WASM_MEMORY_LIMIT)
        .build();
    let mut store = Store::new(engine, limits);
    store.limiter(|limits| limits);
    store
        .set_fuel(WASM_FUEL)
        .map_err(|e| format!("wasm fuel: {e}"))?;
    Ok(store)
}

/// Which WIT/JS entry point to call on a plugin.
enum ComponentCall<'a> {
    Init(&'a str),
    Hook { event: &'a str, payload: &'a str },
}

fn wasm_call(bytes: &[u8], call: ComponentCall<'_>) -> Result<String, String> {
    let engine = wasm_engine()?;
    if bytes.starts_with(b"\0asm") {
        // Component binaries carry version 0x0d; core modules carry 0x01.
        if bytes.len() >= 8
            && bytes[4] == 0x0d
            && bytes[5] == 0x00
            && bytes[6] == 0x01
            && bytes[7] == 0x00
        {
            let component = Component::new(engine, bytes)
                .map_err(|e| format!("invalid wasm component: {e}"))?;
            wasm_component_call(engine, &component, call)
        } else {
            wasm_core_dispatch(engine, bytes, call)
        }
    } else if let Ok(component) = Component::new(engine, bytes) {
        // WAT text: compile as component once and fall back to core module on mismatch.
        wasm_component_call(engine, &component, call)
    } else {
        wasm_core_dispatch(engine, bytes, call)
    }
}

/// Core modules use a small ABI because wasm has no string type:
/// `init(input_ptr: i32, input_len: i32) -> i64` returns `(output_ptr << 32) | output_len`
/// pointing at UTF-8 bytes in the exported `memory`. Input is written through the
/// optional `freedas_alloc(len: i32) -> i32` export, or at offset 0 when absent.
fn wasm_core_dispatch(
    engine: &Engine,
    bytes: &[u8],
    call: ComponentCall<'_>,
) -> Result<String, String> {
    match call {
        ComponentCall::Init(config_json) => wasm_core_call(engine, bytes, "init", config_json),
        ComponentCall::Hook { event, payload } => {
            let input = serde_json::json!({"event": event, "payload": payload}).to_string();
            wasm_core_call(engine, bytes, "hook", &input)
        }
    }
}

/// Call a component following the documented WIT world (`init`, `hooks`) with a
/// compatibility fallback to the earlier `(string) -> string` shapes and the legacy
/// single-argument `hook` export.
fn wasm_component_call(
    engine: &Engine,
    component: &Component,
    call: ComponentCall<'_>,
) -> Result<String, String> {
    let linker: ComponentLinker<StoreLimits> = ComponentLinker::new(engine);
    let mut store = wasm_store(engine)?;
    let instance = linker
        .instantiate(&mut store, component)
        .map_err(|e| format!("instantiate wasm component: {e}"))?;
    match call {
        ComponentCall::Init(config) => {
            if let Ok(func) =
                instance.get_typed_func::<(String,), (Result<(), String>,)>(&mut store, "init")
            {
                let (result,) = func
                    .call(&mut store, (config.to_owned(),))
                    .map_err(|e| format!("plugin init failed: {e:#}"))?;
                return result
                    .map(|()| String::new())
                    .map_err(|e| format!("plugin init failed: {e:#}"));
            }
            let func = instance
                .get_typed_func::<(String,), (String,)>(&mut store, "init")
                .map_err(|e| format!("plugin init has an unsupported signature: {e}"))?;
            let (out,) = func
                .call(&mut store, (config.to_owned(),))
                .map_err(|e| format!("plugin init failed: {e:#}"))?;
            Ok(out)
        }
        ComponentCall::Hook { event, payload } => {
            if let Ok(func) = instance
                .get_typed_func::<(String, String), (Result<String, String>,)>(&mut store, "hooks")
            {
                let (result,) = func
                    .call(&mut store, (event.to_owned(), payload.to_owned()))
                    .map_err(|e| format!("plugin hooks failed: {e:#}"))?;
                return result.map_err(|e| format!("plugin hooks failed: {e:#}"));
            }
            if let Ok(func) =
                instance.get_typed_func::<(String, String), (String,)>(&mut store, "hooks")
            {
                let (out,) = func
                    .call(&mut store, (event.to_owned(), payload.to_owned()))
                    .map_err(|e| format!("plugin hooks failed: {e:#}"))?;
                return Ok(out);
            }
            let input = serde_json::json!({"event": event, "payload": payload}).to_string();
            let func = instance
                .get_typed_func::<(String,), (String,)>(&mut store, "hook")
                .map_err(|e| format!("plugin has no hooks export: {e}"))?;
            let (out,) = func
                .call(&mut store, (input,))
                .map_err(|e| format!("plugin hook failed: {e:#}"))?;
            Ok(out)
        }
    }
}

fn wasm_core_call(
    engine: &Engine,
    bytes: &[u8],
    func: &str,
    input_text: &str,
) -> Result<String, String> {
    let module = Module::new(engine, bytes).map_err(|e| format!("invalid wasm module: {e}"))?;
    let mut store = wasm_store(engine)?;
    let instance = Linker::new(engine)
        .instantiate(&mut store, &module)
        .map_err(|e| format!("instantiate wasm module: {e}"))?;
    if instance.get_func(&mut store, func).is_none() {
        return Err(if func == "init" {
            NO_INIT.to_owned()
        } else {
            format!("plugin has no {func} export")
        });
    }
    let memory = instance
        .get_memory(&mut store, "memory")
        .ok_or("plugin has no memory export")?;
    let input = input_text.as_bytes();
    let len = i32::try_from(input.len()).map_err(|_| "plugin config exceeds 2 GiB")?;
    let ptr = match instance.get_typed_func::<i32, i32>(&mut store, "freedas_alloc") {
        Ok(alloc) => alloc
            .call(&mut store, len)
            .map_err(|e| format!("plugin alloc failed: {e:#}"))?,
        Err(_) => {
            grow_for(&memory, &mut store, input.len())?;
            0
        }
    };
    let offset = usize::try_from(ptr).map_err(|_| "plugin alloc returned a negative pointer")?;
    memory
        .write(&mut store, offset, input)
        .map_err(|e| format!("write plugin memory: {e}"))?;

    let call = instance
        .get_typed_func::<(i32, i32), i64>(&mut store, func)
        .map_err(|e| format!("plugin {func} has an unsupported signature: {e}"))?;
    let packed = call
        .call(&mut store, (ptr, len))
        .map_err(|e| format!("plugin {func} failed: {e:#}"))? as u64;
    let start =
        usize::try_from(packed >> 32).map_err(|_| "plugin init returned an invalid pointer")?;
    let out_len = usize::try_from(packed & 0xffff_ffff)
        .map_err(|_| "plugin init returned an invalid length")?;
    let end = start
        .checked_add(out_len)
        .ok_or("plugin init returned an invalid range")?;
    let data = memory.data(&store);
    let output = data
        .get(start..end)
        .ok_or("plugin init returned a range outside its memory")?;
    String::from_utf8(output.to_vec())
        .map_err(|e| format!("plugin init returned invalid UTF-8: {e}"))
}

fn grow_for(memory: &Memory, store: &mut Store<StoreLimits>, len: usize) -> Result<(), String> {
    let current = memory.data_size(&*store);
    if current < len {
        let pages = (len - current).div_ceil(0x1_0000) as u64;
        memory
            .grow(&mut *store, pages)
            .map_err(|e| format!("grow plugin memory: {e}"))?;
    }
    Ok(())
}

/// Minimal globals available to a JS plugin. Host-backed behaviour lands in a later
/// milestone; nothing here touches the filesystem or network.
const JS_GLOBALS: &str = r#"
globalThis.freedas = {
  log(message) {},
  config(key) { return null; },
  toast(message) {},
  prompt(text) { return null; },
};
"#;

const JS_INIT_CALL: &str = r#"
(function () {
  const init = globalThis.freedasInit;
  if (typeof init !== "function") return "{}";
  const result = init(globalThis.__freedasConfig);
  if (result === undefined || result === null) return "{}";
  return typeof result === "string" ? result : JSON.stringify(result);
})()
"#;

/// A QuickJS runtime capped at [`JS_MEMORY_LIMIT`] and interrupted once
/// [`JS_TIME_LIMIT`] has elapsed, so a runaway plugin cannot hang the host.
fn js_runtime() -> Result<rquickjs::Runtime, String> {
    let runtime = rquickjs::Runtime::new().map_err(|e| format!("quickjs runtime: {e}"))?;
    runtime.set_memory_limit(JS_MEMORY_LIMIT);
    let deadline = Instant::now() + JS_TIME_LIMIT;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    Ok(runtime)
}

const JS_HOOK_CALL: &str = r#"
(function () {
  const hook = globalThis.freedasHook;
  if (typeof hook !== "function") return null;
  const result = hook(globalThis.__freedasEvent, globalThis.__freedasPayload);
  if (result === undefined || result === null) return null;
  return typeof result === "string" ? result : JSON.stringify(result);
})()
"#;

fn js_call(path: &Path, bytes: Vec<u8>, call: ComponentCall<'_>) -> Result<String, String> {
    let source = String::from_utf8(bytes).map_err(|e| format!("read {}: {e}", path.display()))?;
    let runtime = js_runtime()?;
    let context = rquickjs::Context::full(&runtime).map_err(|e| format!("quickjs context: {e}"))?;
    context.with(|ctx| {
        let globals = ctx.globals();
        match call {
            ComponentCall::Init(config_json) => {
                globals
                    .set("__freedasConfig", config_json)
                    .map_err(|e| format!("set plugin config: {e}"))?;
            }
            ComponentCall::Hook { event, payload } => {
                globals
                    .set("__freedasEvent", event)
                    .map_err(|e| format!("set plugin event: {e}"))?;
                globals
                    .set("__freedasPayload", payload)
                    .map_err(|e| format!("set plugin payload: {e}"))?;
            }
        }
        ctx.eval::<(), _>(JS_GLOBALS)
            .map_err(|e| format!("install freedas global: {e}"))?;
        ctx.eval::<(), _>(source)
            .map_err(|e| format!("evaluate {}: {e}", path.display()))?;
        match call {
            ComponentCall::Init(_) => ctx
                .eval::<String, _>(JS_INIT_CALL)
                .map_err(|e| format!("plugin freedasInit failed: {e}")),
            ComponentCall::Hook { .. } => ctx
                .eval::<Option<String>, _>(JS_HOOK_CALL)
                .map(|v| v.unwrap_or_default())
                .map_err(|e| format!("plugin freedasHook failed: {e}")),
        }
    })
}

fn process_hook(path: &Path, event: &str, payload: &str) -> Result<String, String> {
    process_request(
        path,
        "hook",
        serde_json::json!({ "event": event, "payload": payload }),
    )
}

fn process_init(path: &Path, config_json: &str) -> Result<String, String> {
    let config =
        serde_json::from_str(config_json).unwrap_or_else(|_| Value::String(config_json.to_owned()));
    process_request(path, "initialize", serde_json::json!({ "config": config }))
}

/// Re-verify WASM/JS entry bytes against `trusted_plugins.json` using the exact
/// in-memory byte buffer that will be executed, closing TOCTOU swap windows between
/// hashing and execution while bounding memory usage. When `project_trusted` is set
/// from an explicitly approved sandboxed project config/dir, skip the trust-store check.
fn verify_and_read_entry(
    path: &Path,
    max_bytes: usize,
    project_trusted: bool,
) -> Result<Vec<u8>, String> {
    let canon =
        fs::canonicalize(path).map_err(|e| format!("read plugin {}: {e}", path.display()))?;
    let bytes = read_capped_bytes(&canon, max_bytes, false)?;
    if !project_trusted {
        let hash = sha256_hex(&bytes);
        check_or_record_hash_in(&trust_file(), &canon, &hash, "plugin")?;
    }
    Ok(bytes)
}

#[cfg(unix)]
unsafe extern "C" {
    fn killpg(pgrp: i32, sig: i32) -> i32;
}

/// Kill the spawned process group via `killpg` (no `/bin/kill` dependency) and
/// reap the immediate child boundedly on timeout, early error, or drop.
struct ChildGroupGuard(Option<std::process::Child>);

impl ChildGroupGuard {
    fn new(child: std::process::Child) -> Self {
        Self(Some(child))
    }

    fn take_stdin(&mut self) -> Option<std::process::ChildStdin> {
        self.0.as_mut().and_then(|child| child.stdin.take())
    }

    fn take_stdout(&mut self) -> Option<std::process::ChildStdout> {
        self.0.as_mut().and_then(|child| child.stdout.take())
    }

    fn kill_and_reap(&mut self) {
        let Some(mut child) = self.0.take() else {
            return;
        };
        drop(child.stdin.take());
        drop(child.stdout.take());
        drop(child.stderr.take());
        kill_process_group(child.id());
        let _ = child.kill();
        wait_bounded(&mut child, PROCESS_REAP_TIMEOUT);
    }
}

impl Drop for ChildGroupGuard {
    fn drop(&mut self) {
        self.kill_and_reap();
    }
}

fn kill_process_group(pid: u32) {
    #[cfg(unix)]
    if let Ok(pgid) = i32::try_from(pid)
        && pgid > 0
    {
        // Direct killpg syscall: no /bin/kill dependency, no extra process.
        // ESRCH (already reaped) is fine; the group is gone either way.
        unsafe { killpg(pgid, 9) };
    }
    #[cfg(not(unix))]
    let _ = pid;
}

fn wait_bounded(child: &mut std::process::Child, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok(None) => return,
        }
    }
}

fn wait_thread_bounded(handle: std::thread::JoinHandle<()>, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    while !handle.is_finished() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(2));
    }
    if handle.is_finished() {
        let _ = handle.join();
    }
}

/// Run one JSON-RPC request against a process plugin and parse the reply.
///
/// The entire process group is killed and reaped boundedly on every path,
/// including write/read errors, timeouts, and drops, so neither grandchildren nor
/// zombies survive. A reply that does not arrive within [`HANDSHAKE_TIMEOUT`]
/// fails the call.
fn process_request(path: &Path, method: &str, params: Value) -> Result<String, String> {
    process_request_with_timeout(path, method, params, HANDSHAKE_TIMEOUT)
}

fn process_request_with_timeout(
    path: &Path,
    method: &str,
    params: Value,
    timeout: Duration,
) -> Result<String, String> {
    // Spawn the same canonical file whose hash was approved.
    let (path, expected) = ensure_process_trusted(path)?;
    let request = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params,
    });
    let mut command = Command::new(&path);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env_clear();
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    for key in PROCESS_ENV_ALLOWLIST {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    // Best-effort TOCTOU narrowing: re-hash just before spawn and refuse when
    // the file changed after the trust check. A swap between this read and
    // exec is still possible; process plugins remain trusted code regardless.
    let actual = hash_file(&path)?;
    if actual != expected {
        return Err(format!(
            "process plugin {} changed after the trust check; refusing to spawn",
            path.display()
        ));
    }
    let mut guard = ChildGroupGuard::new(
        command
            .spawn()
            .map_err(|e| format!("spawn {}: {e}", path.display()))?,
    );

    let mut line = request.to_string().into_bytes();
    line.push(b'\n');
    let deadline = Instant::now() + timeout;

    let mut stdin = guard
        .take_stdin()
        .ok_or_else(|| "plugin stdin is unavailable".to_owned())?;
    let stdout = guard
        .take_stdout()
        .ok_or_else(|| "plugin stdout is unavailable".to_owned())?;

    let (write_tx, write_rx) = mpsc::channel();
    let writer = std::thread::spawn(move || {
        let res = stdin
            .write_all(&line)
            .and_then(|()| stdin.flush())
            .map_err(|e| format!("write to plugin: {e}"));
        drop(stdin);
        let _ = write_tx.send(res);
    });

    let (read_tx, read_rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let _ = read_tx.send(read_process_line(stdout, MAX_PROCESS_RESPONSE_BYTES));
    });

    let written = write_rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|_| "plugin handshake timed out".to_owned())
        .and_then(|res| res);
    let read = written.and_then(|()| {
        read_rx
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|_| "plugin handshake timed out".to_owned())?
    });

    // One request per process: kill the entire process group and reap
    // boundedly on every path before joining pipe I/O threads.
    guard.kill_and_reap();
    wait_thread_bounded(writer, PROCESS_REAP_TIMEOUT);
    wait_thread_bounded(reader, PROCESS_REAP_TIMEOUT);
    parse_process_response(&read?)
}

/// Process plugins run with the host's privileges, so each file hash must be approved
/// once. `FREEDAS_PLUGIN_TRUST=1` approves and records the current hash.
///
/// Returns the canonical path and its approved hash so the caller spawns the
/// file that was approved and can re-hash just before spawn.
fn ensure_process_trusted(path: &Path) -> Result<(PathBuf, String), String> {
    check_or_record_trust(path, "process plugin")
}

/// Path-based WASM/JS entries run repo-controlled code, so they need the same
/// hash approval as process plugins before they load. Fails closed (skipped
/// with instructions) until approved; a changed file needs re-approval.
/// `allow_project_code` mirrors `Config::trust_project_code` and bypasses the
/// per-file check without recording.
fn ensure_config_plugin_trusted(info: &PluginInfo, allow_project_code: bool) -> Result<(), String> {
    if allow_project_code || trust_project_code_opt_in() {
        return Ok(());
    }
    let entry = plugin_code_path(info)?;
    check_or_record_trust(&entry, "project plugin")?;
    Ok(())
}

/// Entry file whose bytes run for a configured plugin: the file itself, or
/// the manifest entry for a directory. Unresolvable entries fail closed.
fn plugin_code_path(info: &PluginInfo) -> Result<PathBuf, String> {
    if !info.path.is_dir() {
        return Ok(info.path.clone());
    }
    Plugin::from(info.clone()).resolve_entry()
}

fn check_or_record_trust(path: &Path, label: &str) -> Result<(PathBuf, String), String> {
    check_or_record_trust_in(&trust_file(), path, label)
}

fn check_or_record_trust_in(
    store: &Path,
    path: &Path,
    label: &str,
) -> Result<(PathBuf, String), String> {
    let canon = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let hash = hash_file(&canon)?;
    check_or_record_hash_in(store, &canon, &hash, label)?;
    Ok((canon, hash))
}

fn check_or_record_hash_in(
    store: &Path,
    canon: &Path,
    hash: &str,
    label: &str,
) -> Result<(), String> {
    let key = canon.to_string_lossy().into_owned();
    #[cfg(test)]
    let _guard = trust_serial();
    let mut trusted = read_trust(store);
    if trusted.get(&key).is_some_and(|known| known == hash) {
        return Ok(());
    }
    if !trust_opt_in() {
        return Err(format!(
            "{label} {} is not trusted (sha256 {hash}); re-run with {TRUST_ENV}=1 to approve it",
            canon.display()
        ));
    }
    trusted.insert(key, hash.to_owned());
    write_trust(store, &trusted)
}

fn read_capped_bytes(
    path: &Path,
    max_bytes: usize,
    reject_symlink: bool,
) -> Result<Vec<u8>, String> {
    if reject_symlink
        && fs::symlink_metadata(path)
            .map_err(|e| format!("read {}: {e}", path.display()))?
            .file_type()
            .is_symlink()
    {
        return Err(format!("refusing symlinked plugin file {}", path.display()));
    }
    let file = fs::File::open(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if let Ok(meta) = file.metadata()
        && meta.len() > max_bytes as u64
    {
        return Err(format!(
            "plugin file {} exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    let mut buf = Vec::new();
    file.take((max_bytes + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|e| format!("read {}: {e}", path.display()))?;
    if buf.len() > max_bytes {
        return Err(format!(
            "plugin file {} exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    Ok(buf)
}

fn read_capped_utf8(path: &Path, max_bytes: usize, reject_symlink: bool) -> Result<String, String> {
    let bytes = read_capped_bytes(path, max_bytes, reject_symlink)?;
    String::from_utf8(bytes).map_err(|e| format!("read {}: {e}", path.display()))
}

fn hex_digest(digest: &[u8]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    hex_digest(&sha2::Sha256::digest(bytes))
}

fn hash_file(path: &Path) -> Result<String, String> {
    use sha2::Digest;
    let mut file =
        fs::File::open(path).map_err(|e| format!("read plugin {}: {e}", path.display()))?;
    if let Ok(meta) = file.metadata()
        && meta.len() > MAX_PROCESS_BINARY_BYTES
    {
        return Err(format!(
            "plugin {} exceeds {MAX_PROCESS_BINARY_BYTES} byte limit",
            path.display()
        ));
    }
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total: u64 = 0;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read plugin {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > MAX_PROCESS_BINARY_BYTES {
            return Err(format!(
                "plugin {} exceeds {MAX_PROCESS_BINARY_BYTES} byte limit",
                path.display()
            ));
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex_digest(&hasher.finalize()))
}

fn trust_file() -> PathBuf {
    // `FREEDAS_PLUGIN_TRUST_FILE` relocates the approval store; operators and
    // CI can pin an isolated trust db without touching the default one.
    if let Ok(custom) = std::env::var("FREEDAS_PLUGIN_TRUST_FILE")
        && !custom.is_empty()
    {
        return PathBuf::from(custom);
    }
    freedas_core::Paths::resolve(PathBuf::new())
        .data_dir
        .join(TRUST_FILE)
}

fn trust_opt_in() -> bool {
    matches!(
        std::env::var(TRUST_ENV).ok().as_deref(),
        Some("1" | "true" | "yes")
    )
}

/// Explicit headless/CI opt-in mirroring `Config::trust_project_code`.
fn trust_project_code_opt_in() -> bool {
    matches!(
        std::env::var(TRUST_PROJECT_ENV).ok().as_deref(),
        Some("1" | "true" | "yes")
    )
}

fn read_trust(file: &Path) -> BTreeMap<String, String> {
    read_capped_utf8(file, MAX_TRUST_BYTES, false)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_trust(file: &Path, trusted: &BTreeMap<String, String>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(trusted).map_err(|e| e.to_string())?;
    freedas_core::write_atomic_0600(file, text.as_bytes()).map_err(|e| e.to_string())
}

fn read_process_line<R: Read>(reader: R, max_bytes: usize) -> Result<String, String> {
    let mut buf = Vec::new();
    let mut limited = BufReader::new(reader.take((max_bytes + 1) as u64));
    match limited.read_until(b'\n', &mut buf) {
        Ok(_) if buf.len() > max_bytes => {
            Err(format!("plugin response exceeds {max_bytes} byte limit"))
        }
        Ok(_) => String::from_utf8(buf).map_err(|e| format!("plugin response is not UTF-8: {e}")),
        Err(e) => Err(format!("read plugin response: {e}")),
    }
}

fn parse_process_response(line: &str) -> Result<String, String> {
    let line = line.trim();
    if line.is_empty() {
        return Err("plugin exited without a response".to_owned());
    }
    let response: Value =
        serde_json::from_str(line).map_err(|e| format!("plugin response is not JSON: {e}"))?;
    if let Some(error) = response.get("error") {
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| error.to_string());
        return Err(message);
    }
    match response.get("result") {
        Some(Value::String(result)) => Ok(result.clone()),
        Some(result) => Ok(result.to_string()),
        None => Err("plugin response has no result".to_owned()),
    }
}

/// Test-only trust store: `FREEDAS_PLUGIN_TRUST_FILE` points at a shared
/// temp file so direct `Plugin` construction can record approvals without
/// touching the real store. `trust()` serializes writers for parallel tests.
#[cfg(test)]
static TEST_TRUST_DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
#[cfg(test)]
static TEST_TRUST_LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();

/// Serializes every read-modify-write on the shared test store; without it
/// `trust()` and the install/prune writers lose each other's entries.
#[cfg(test)]
fn trust_serial() -> std::sync::MutexGuard<'static, ()> {
    TEST_TRUST_LOCK
        .get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap()
}

#[cfg(test)]
fn test_trust_store() -> PathBuf {
    TEST_TRUST_DIR
        .get_or_init(|| {
            let dir = tempfile::tempdir().unwrap();
            unsafe {
                std::env::set_var(
                    "FREEDAS_PLUGIN_TRUST_FILE",
                    dir.path().join("trusted_plugins.json"),
                );
            }
            dir
        })
        .path()
        .join("trusted_plugins.json")
}

/// Record `path`'s current hash as approved in the shared test trust store.
#[cfg(test)]
fn trust(path: &Path) {
    let _guard = trust_serial();
    let store = test_trust_store();
    let entry = fs::canonicalize(path).unwrap();
    let hash = hash_file(&entry).unwrap();
    let mut trusted = read_trust(&store);
    trusted.insert(entry.to_string_lossy().into_owned(), hash);
    write_trust(&store, &trusted).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hooks_match_the_contract() {
        let hooks = hooks_available();
        for expected in [
            "session.start",
            "session.end",
            "prompt",
            "tool.before",
            "tool.after",
            "model.request",
            "model.response",
            "permission.ask",
            "gate.result",
        ] {
            assert!(hooks.contains(&expected), "missing {expected}");
        }
    }

    #[test]
    fn js_plugin_runs_freedas_init() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("p.js");
        std::fs::write(
            &path,
            "globalThis.freedasInit = (cfg) => JSON.stringify({ ok: true, cfg });",
        )
        .unwrap();
        trust(&path);
        let plugin = Plugin::new("p", PluginKind::Js, path);
        let out = plugin.initialize("{}").unwrap();
        assert!(out.contains("\"ok\":true"), "{out}");
    }

    #[test]
    fn wasm_plugin_without_init_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("p.wasm");
        std::fs::write(&path, b"\0asm\x01\0\0\0").unwrap();
        let plugin = Plugin::new("p", PluginKind::Wasm, path);
        assert!(plugin.initialize("{}").is_err());
    }

    const JS_INIT: &str = "globalThis.freedasInit = (cfg) => JSON.stringify({ ok: true, cfg });";

    #[test]
    fn discover_from_config_resolves_paths_and_passes_options() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        let plugins = project.join(".freedas").join("plugins");
        std::fs::create_dir_all(&plugins).unwrap();
        std::fs::write(plugins.join("plain.js"), JS_INIT).unwrap();
        std::fs::write(plugins.join("opt.js"), JS_INIT).unwrap();
        let specs: Vec<freedas_core::config::PluginSpec> =
            serde_json::from_value(serde_json::json!([
                "./plugins/plain.js",
                ["./plugins/opt.js", { "issuer": "acme" }]
            ]))
            .unwrap();

        let found = discover_from_config_with_approval(
            &specs,
            &dir.path().join("data"),
            &project,
            &dir.path().join("config"),
            true,
        );
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0].plugin.id, "plain");
        assert_eq!(found[0].options, serde_json::json!({}));
        assert_eq!(found[1].options, serde_json::json!({"issuer": "acme"}));
        trust(&found[1].plugin.path);
        let out = found[1].initialize().unwrap();
        assert!(out.contains("acme"), "options must reach initialize: {out}");
    }

    #[test]
    fn project_path_entries_fail_closed_without_trust() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        let plugins = project.join(".freedas").join("plugins");
        std::fs::create_dir_all(&plugins).unwrap();
        std::fs::write(plugins.join("plain.js"), JS_INIT).unwrap();
        let specs: Vec<freedas_core::config::PluginSpec> =
            serde_json::from_value(serde_json::json!(["./plugins/plain.js"])).unwrap();
        // Default entry point: an unapproved project file must not load.
        let found = discover_from_config(
            &specs,
            &dir.path().join("data"),
            &project,
            &dir.path().join("config"),
        );
        assert!(found.is_empty(), "{found:?}");
        // Explicit flag bypass loads AND runs sandboxed project plugins without touching the trust store.
        let found = discover_from_config_with_approval(
            &specs,
            &dir.path().join("data"),
            &project,
            &dir.path().join("config"),
            true,
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].initialize().unwrap().contains("\"ok\":true"),
            "approved project sandbox plugin must execute without trusted_plugins.json entry"
        );
    }

    #[test]
    fn trust_pin_requires_reapproval_after_change() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("trusted_plugins.json");
        let file = dir.path().join("p.js");
        std::fs::write(&file, JS_INIT).unwrap();
        let canon = file.canonicalize().unwrap();
        let key = canon.to_string_lossy().into_owned();
        let hash = hash_file(&canon).unwrap();
        write_trust(&store, &BTreeMap::from([(key.clone(), hash)])).unwrap();
        assert!(check_or_record_trust_in(&store, &file, "project plugin").is_ok());
        std::fs::write(&file, "globalThis.freedasInit = () => \"changed\";").unwrap();
        let err = check_or_record_trust_in(&store, &file, "project plugin").unwrap_err();
        assert!(err.contains("is not trusted"), "{err}");
    }

    #[test]
    fn discover_finds_npm_installed_packages() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let package = data.join("plugins").join("@acme").join("reviewer@1.2.0");
        std::fs::create_dir_all(package.join("dist")).unwrap();
        std::fs::write(
            package.join("package.json"),
            serde_json::json!({"name": "@acme/reviewer", "freedas": "dist/plugin.js"}).to_string(),
        )
        .unwrap();
        std::fs::write(package.join("dist").join("plugin.js"), JS_INIT).unwrap();

        let scanned = scan_installed(&data.join("plugins"));
        assert_eq!(scanned.len(), 1, "{scanned:?}");
        assert_eq!(scanned[0].id, "@acme/reviewer");
        assert_eq!(scanned[0].kind, PluginKind::Js);

        let project = dir.path().join("proj");
        let found = discover_from_config(
            &[freedas_core::config::PluginSpec::Simple(
                "@acme/reviewer".into(),
            )],
            &data,
            &project,
            &dir.path().join("config"),
        );
        assert_eq!(found.len(), 1, "{found:?}");
        trust(&package.join("dist").join("plugin.js"));
        found[0].initialize().unwrap();
    }

    #[test]
    fn expand_tilde_expands_only_a_leading_home() {
        let home = freedas_core::Paths::resolve(PathBuf::new()).home;
        assert_eq!(
            expand_tilde("~/plugins/x.wasm", Path::new(".")),
            format!("{}/plugins/x.wasm", home.display())
        );
        assert_eq!(
            expand_tilde("~", Path::new(".")),
            home.display().to_string()
        );
        assert_eq!(expand_tilde("@acme/x", Path::new(".")), "@acme/x");
        assert_eq!(expand_tilde("~other/x", Path::new(".")), "~other/x");
    }

    #[test]
    fn versions_order_numerically_and_by_prerelease() {
        use std::cmp::Ordering;

        assert_eq!(version_cmp("1.10.0", "1.9.0"), Ordering::Greater);
        assert_eq!(version_cmp("1.0.0", "1.0.0-rc.1"), Ordering::Greater);
        assert_eq!(version_cmp("1.0.0-alpha", "1.0.0-alpha.1"), Ordering::Less);
        assert_eq!(version_cmp("1.0.0-alpha.1", "1.0.0-beta"), Ordering::Less);
        assert_eq!(version_cmp("1.0.0-1", "1.0.0-alpha"), Ordering::Less);
        assert_eq!(version_cmp("2.0", "2.0.0"), Ordering::Less);
        // Tags that are not semver fall back to a string comparison.
        assert_eq!(version_cmp("v2", "v1"), Ordering::Greater);
    }

    #[test]
    fn newest_version_prefers_semver_order() {
        let dir = tempfile::tempdir().unwrap();
        for version in ["1.2.0", "1.10.0", "1.9.0"] {
            std::fs::create_dir(dir.path().join(format!("pkg@{version}"))).unwrap();
        }
        let newest = newest_version(dir.path(), "pkg").unwrap();
        assert_eq!(newest.file_name().unwrap().to_string_lossy(), "pkg@1.10.0");
    }

    #[test]
    fn installed_packages_includes_scoped_directories() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        let plain = plugins.join("plain@1.0.0");
        let scoped = plugins.join("@acme").join("reviewer@1.2.0");
        for package in [&plain, &scoped] {
            std::fs::create_dir_all(package).unwrap();
            std::fs::write(package.join("freedas-install.json"), "{}").unwrap();
        }
        std::fs::create_dir_all(plugins.join(".unpack-1")).unwrap();

        assert_eq!(installed_packages(dir.path()), vec![scoped, plain]);
    }

    #[test]
    fn staging_dir_names_the_package_and_is_unique() {
        let root = Path::new("/tmp/plugins");
        let first = staging_dir(root, "@acme/reviewer");
        let second = staging_dir(root, "@acme/reviewer");
        assert_ne!(first, second);
        for dir in [&first, &second] {
            let name = dir.file_name().unwrap().to_string_lossy();
            assert!(name.starts_with(".unpack-_acme_reviewer-"), "{name}");
            assert!(!name.contains('/'), "{name}");
        }
    }

    #[test]
    fn installed_version_reads_the_install_record() {
        let dir = tempfile::tempdir().unwrap();
        let package = dir.path().join("plugins").join("pkg@2.0.0");
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(
            package.join("freedas-install.json"),
            serde_json::json!({"name": "pkg", "version": "2.0.0"}).to_string(),
        )
        .unwrap();
        assert_eq!(
            installed_version("pkg", dir.path()).as_deref(),
            Some("2.0.0")
        );
        // A registry answer older than the installed build is a downgrade.
        assert!(version_cmp("1.9.0", "2.0.0").is_lt());
    }

    #[test]
    fn manifest_entry_cannot_escape_the_plugin_directory() {
        let dir = tempfile::tempdir().unwrap();
        let plugin_dir = dir.path().join("evil");
        std::fs::create_dir_all(&plugin_dir).unwrap();
        std::fs::write(dir.path().join("outside.js"), JS_INIT).unwrap();
        std::fs::write(
            plugin_dir.join(MANIFEST_FILE),
            serde_json::json!({"id": "evil", "kind": "js", "entry": "../outside.js"}).to_string(),
        )
        .unwrap();

        let plugin = Plugin::new("evil", PluginKind::Js, plugin_dir);
        let error = plugin.initialize("{}").unwrap_err();
        assert!(error.contains("escapes"), "{error}");
    }

    #[test]
    fn manifest_entry_inside_the_plugin_directory_loads() {
        let dir = tempfile::tempdir().unwrap();
        let plugin_dir = dir.path().join("good");
        std::fs::create_dir_all(&plugin_dir).unwrap();
        std::fs::write(plugin_dir.join("index.js"), JS_INIT).unwrap();
        std::fs::write(
            plugin_dir.join(MANIFEST_FILE),
            serde_json::json!({"id": "acme.reviewer", "kind": "js", "entry": "index.js"})
                .to_string(),
        )
        .unwrap();

        assert_eq!(plugin_in_dir(&plugin_dir).unwrap().id, "acme.reviewer");
        trust(&plugin_dir.join("index.js"));
        let plugin = Plugin::new("acme.reviewer", PluginKind::Js, plugin_dir);
        assert!(plugin.initialize("{}").unwrap().contains("\"ok\":true"));
    }

    #[test]
    fn json_files_are_not_process_plugins() {
        assert_eq!(PluginKind::from_extension("json"), None);
        assert_eq!(PluginKind::from_extension("package.json"), None);

        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("package.json"), "{}").unwrap();
        assert!(plugin_in_dir(dir.path()).is_none());
        assert!(scan_plugins(dir.path()).is_empty());
    }

    #[test]
    fn host_hook_disables_a_plugin_after_three_failures() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("boom.js");
        std::fs::write(
            &path,
            "globalThis.freedasHook = () => { throw new Error('boom'); };",
        )
        .unwrap();
        trust(&path);
        let plugin = Plugin::new("failing-hook-plugin", PluginKind::Js, path);
        for _ in 0..MAX_HOOK_FAILURES {
            assert!(plugin.try_hook("prompt", "{}").is_err());
        }
        let error = plugin.try_hook("prompt", "{}").unwrap_err();
        assert!(error.contains("disabled"), "{error}");
        assert!(plugin.hook("prompt", "{}").unwrap().is_none());
    }

    #[test]
    fn js_hook_is_interrupted_after_the_time_limit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("spin.js");
        std::fs::write(&path, "globalThis.freedasHook = () => { for (;;) {} };").unwrap();
        trust(&path);
        let plugin = Plugin::new("spinning-js-plugin", PluginKind::Js, path);
        let started = std::time::Instant::now();
        assert!(plugin.try_hook("prompt", "{}").is_err());
        assert!(started.elapsed() < JS_TIME_LIMIT + Duration::from_secs(2));
    }

    #[test]
    fn wasm_hook_traps_on_exhausted_fuel() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("spin.wasm");
        std::fs::write(
            &path,
            r#"(module
  (memory (export "memory") 1)
  (func (export "hook") (param i32 i32) (result i64)
    (loop $spin (br $spin))
    (i64.const 0)))"#,
        )
        .unwrap();
        trust(&path);
        let plugin = Plugin::new("spinning-wasm-plugin", PluginKind::Wasm, path);
        let error = plugin.try_hook("prompt", "{}").unwrap_err();
        assert!(error.contains("fuel"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn process_plugins_require_trust() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sidecar");
        std::fs::write(
            &path,
            "#!/bin/sh\necho '{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":\"{}\"}'\n",
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let plugin = Plugin::new("untrusted-sidecar", PluginKind::Process, path);
        let error = plugin.initialize("{}").unwrap_err();
        assert!(error.contains("not trusted"), "{error}");
    }

    #[cfg(unix)]
    fn sh_quote(path: &Path) -> String {
        format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
    }

    #[cfg(unix)]
    fn write_trusted_shell_plugin(dir: &Path, name: &str, script: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let path = dir.join(name);
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        trust(&path);
        path
    }

    #[cfg(unix)]
    fn wait_for_pid_file(pid_file: &Path) -> i32 {
        for _ in 0..100 {
            if let Ok(text) = std::fs::read_to_string(pid_file)
                && let Ok(pid) = text.trim().parse::<i32>()
            {
                return pid;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!(
            "grandchild pid file {} was never written",
            pid_file.display()
        );
    }

    #[cfg(unix)]
    fn process_alive(pid: i32) -> bool {
        unsafe extern "C" {
            fn kill(pid: i32, sig: i32) -> i32;
        }
        unsafe { kill(pid, 0) == 0 }
    }

    #[cfg(unix)]
    fn wait_until_dead(pid: i32) -> bool {
        for _ in 0..50 {
            if !process_alive(pid) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[cfg(unix)]
    #[test]
    fn process_request_timeout_kills_grandchild_process_group() {
        let dir = tempfile::tempdir().unwrap();
        let pid_file = dir.path().join("grandchild.pid");
        let tmp_pid_file = dir.path().join("grandchild.pid.tmp");
        let script = format!(
            "#!/bin/sh\nsleep 30 &\necho $! > {}\nmv {} {}\nIFS= read -r _req\nwait\n",
            sh_quote(&tmp_pid_file),
            sh_quote(&tmp_pid_file),
            sh_quote(&pid_file),
        );
        let path = write_trusted_shell_plugin(dir.path(), "hanging-sidecar", &script);

        let started = Instant::now();
        let err = process_request_with_timeout(
            &path,
            "initialize",
            serde_json::json!({}),
            Duration::from_millis(800),
        )
        .unwrap_err();
        assert!(err.contains("timed out"), "{err}");
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "process_request blocked waiting on grandchild stdout: {:?}",
            started.elapsed()
        );

        let grandchild_pid = wait_for_pid_file(&pid_file);
        assert!(
            wait_until_dead(grandchild_pid),
            "grandchild pid {grandchild_pid} survived timeout"
        );
    }

    #[cfg(unix)]
    #[test]
    fn process_request_reply_kills_background_grandchild_process_group() {
        let dir = tempfile::tempdir().unwrap();
        let pid_file = dir.path().join("grandchild.pid");
        let tmp_pid_file = dir.path().join("grandchild.pid.tmp");
        let script = format!(
            "#!/bin/sh\nsleep 30 &\necho $! > {}\nmv {} {}\nIFS= read -r _req\nprintf '{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":\"ok\"}}\\n'\n",
            sh_quote(&tmp_pid_file),
            sh_quote(&tmp_pid_file),
            sh_quote(&pid_file),
        );
        let path = write_trusted_shell_plugin(dir.path(), "forking-sidecar", &script);

        let started = Instant::now();
        let result = process_request(&path, "initialize", serde_json::json!({})).unwrap();
        assert_eq!(result, "ok");
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "process_request took {:?}",
            started.elapsed()
        );

        let grandchild_pid = wait_for_pid_file(&pid_file);
        assert!(
            wait_until_dead(grandchild_pid),
            "grandchild pid {grandchild_pid} survived process_request completion"
        );
    }

    #[cfg(unix)]
    #[test]
    fn child_group_guard_drop_kills_grandchild_process_group() {
        use std::os::unix::process::CommandExt;

        let dir = tempfile::tempdir().unwrap();
        let pid_file = dir.path().join("grandchild.pid");
        let tmp_pid_file = dir.path().join("grandchild.pid.tmp");
        let mut command = Command::new("/bin/sh");
        command
            .arg("-c")
            .arg("sleep 30 & echo $! > \"$1\"; mv \"$1\" \"$2\"; wait")
            .arg("--")
            .arg(&tmp_pid_file)
            .arg(&pid_file)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0);
        let guard = ChildGroupGuard::new(command.spawn().unwrap());

        let grandchild_pid = wait_for_pid_file(&pid_file);
        assert!(
            process_alive(grandchild_pid),
            "grandchild pid {grandchild_pid} should be alive before guard drop"
        );

        drop(guard);
        assert!(
            wait_until_dead(grandchild_pid),
            "grandchild pid {grandchild_pid} survived ChildGroupGuard drop"
        );
    }

    #[test]
    fn relative_config_paths_cannot_escape_base_root() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.js");
        std::fs::write(&outside, JS_INIT).unwrap();
        let project = dir.path().join("proj");
        std::fs::create_dir_all(project.join(".freedas").join("plugins")).unwrap();

        let specs: Vec<freedas_core::config::PluginSpec> =
            serde_json::from_value(serde_json::json!(["../../outside.js"])).unwrap();
        let found = discover_from_config_with_approval(
            &specs,
            &dir.path().join("data"),
            &project,
            &dir.path().join("config"),
            true,
        );
        assert!(found.is_empty(), "traversal path must not load: {found:?}");

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(
                &outside,
                project.join(".freedas").join("plugins").join("sym.js"),
            )
            .unwrap();
            let sym_specs: Vec<freedas_core::config::PluginSpec> =
                serde_json::from_value(serde_json::json!(["./plugins/sym.js"])).unwrap();
            let sym_found = discover_from_config_with_approval(
                &sym_specs,
                &dir.path().join("data"),
                &project,
                &dir.path().join("config"),
                true,
            );
            assert!(
                sym_found.is_empty(),
                "escaping symlink must not load: {sym_found:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn discover_configured_honors_trust_project_code_for_sandbox_only() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("proj");
        let plugins_dir = project.join(".freedas").join("plugins");
        std::fs::create_dir_all(&plugins_dir).unwrap();
        std::fs::write(plugins_dir.join("local.js"), JS_INIT).unwrap();

        let sidecar_dir = plugins_dir.join("sidecar");
        std::fs::create_dir_all(&sidecar_dir).unwrap();
        let bin = sidecar_dir.join("run");
        std::fs::write(
            &bin,
            "#!/bin/sh\necho '{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":\"{}\"}'\n",
        )
        .unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(
            sidecar_dir.join(MANIFEST_FILE),
            serde_json::json!({"id": "sidecar", "kind": "process", "entry": "run"}).to_string(),
        )
        .unwrap();

        // Untrusted project sandbox plugin is skipped, whereas process plugin still requires per-hash trust.
        let untrusted = discover_configured(&project, false);
        assert!(!untrusted.iter().any(|p| p.plugin.id == "local"));

        // Approved project sandbox plugin discovers and executes without trusted_plugins.json;
        // process plugin STILL fails closed when not hash-approved.
        let trusted = discover_configured(&project, true);
        let js = trusted
            .iter()
            .find(|p| p.plugin.id == "local")
            .expect("approved project js plugin");
        assert!(js.initialize().unwrap().contains("\"ok\":true"));

        let sidecar = trusted
            .iter()
            .find(|p| p.plugin.id == "sidecar")
            .expect("process plugin discovered");
        let err = sidecar.initialize().unwrap_err();
        assert!(err.contains("not trusted"), "{err}");
    }

    #[test]
    fn installed_package_dir_rejects_traversal_names() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path();
        let valid = data.join("plugins").join("@acme").join("reviewer@1.0.0");
        let escaped = data.join("outside@1.0.0");
        std::fs::create_dir_all(&valid).unwrap();
        std::fs::create_dir_all(&escaped).unwrap();
        std::fs::create_dir_all(data.join("plugins").join("@..")).unwrap();

        assert_eq!(installed_package_dir("@acme/reviewer", data), Some(valid));
        for bad in [
            "../outside",
            "@../outside",
            "@acme/../../outside",
            "@acme/sub/pkg",
            "plain/pkg",
            ".",
            "@./pkg",
            "@acme/.",
            "",
        ] {
            assert_eq!(installed_package_dir(bad, data), None, "accepted {bad}");
        }
    }

    #[test]
    fn prune_trust_handles_deleted_dirs_and_component_boundaries() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("trusted_plugins.json");
        let foo = dir.path().join("plugins").join("foo@1.0.0");
        let foobar = dir.path().join("plugins").join("foobar@1.0.0");
        std::fs::create_dir_all(&foo).unwrap();
        std::fs::create_dir_all(&foobar).unwrap();
        let foo_entry = foo.join("index.js");
        let foobar_entry = foobar.join("index.js");
        std::fs::write(&foo_entry, JS_INIT).unwrap();
        std::fs::write(&foobar_entry, JS_INIT).unwrap();

        let foo_key = fs::canonicalize(&foo_entry)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let foobar_key = fs::canonicalize(&foobar_entry)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        write_trust(
            &store,
            &BTreeMap::from([
                (foo_key.clone(), "h1".into()),
                (foobar_key.clone(), "h2".into()),
            ]),
        )
        .unwrap();

        // Simulate `plugin remove` deleting the directory before pruning trust.
        std::fs::remove_dir_all(&foo).unwrap();
        prune_trust_in(&store, &foo);
        let remaining = read_trust(&store);
        assert!(!remaining.contains_key(&foo_key), "{remaining:?}");
        assert!(remaining.contains_key(&foobar_key), "{remaining:?}");
    }

    #[test]
    fn load_manifest_and_read_process_line_enforce_size_caps() {
        let dir = tempfile::tempdir().unwrap();
        let big = dir.path().join("freedas-plugin.json");
        let pad = "a".repeat(MAX_MANIFEST_BYTES + 128);
        std::fs::write(
            &big,
            format!(r#"{{"id":"big","kind":"js","entry":"index.js","pad":"{pad}"}}"#),
        )
        .unwrap();
        assert!(load_manifest(&big).is_none());

        let js = dir.path().join("big.js");
        std::fs::write(&js, vec![b' '; MAX_JS_BYTES + 16]).unwrap();
        let err = Plugin::new("big-js", PluginKind::Js, js)
            .initialize("{}")
            .unwrap_err();
        assert!(err.contains("byte limit"), "{err}");

        let err = read_process_line(std::io::Cursor::new(b"abcdef\n".to_vec()), 4).unwrap_err();
        assert!(err.contains("byte limit"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn discovery_and_manifest_ignore_escaping_symlinks() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        let plugins = dir.path().join("plugins");
        let pkg_dir = plugins.join("sympkg");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::create_dir_all(&pkg_dir).unwrap();
        std::fs::write(outside.join("secret.js"), JS_INIT).unwrap();
        std::fs::write(
            outside.join("manifest.json"),
            r#"{"id":"evil","kind":"js","entry":"secret.js"}"#,
        )
        .unwrap();

        symlink(
            outside.join("manifest.json"),
            pkg_dir.join("freedas-plugin.json"),
        )
        .unwrap();
        assert!(load_manifest(&pkg_dir).is_none());

        symlink(outside.join("secret.js"), pkg_dir.join("index.js")).unwrap();
        symlink(outside.join("secret.js"), plugins.join("linked.js")).unwrap();
        assert!(scan_plugins(&plugins).is_empty());
    }
}

#[cfg(test)]
mod hook_tests {
    use super::*;

    #[test]
    fn js_hook_rewrites_the_prompt() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("p.js");
        std::fs::write(
            &path,
            r#"globalThis.freedasHook = (event, payload) => {
  if (event !== "prompt") return null;
  return JSON.stringify({ text: JSON.parse(payload).text.toUpperCase() });
};"#,
        )
        .unwrap();
        trust(&path);
        let plugin = Plugin::new("hook-prompt-rewrite", PluginKind::Js, path);
        let out = plugin.hook("prompt", r#"{"text":"hi"}"#).unwrap().unwrap();
        assert_eq!(out, r#"{"text":"HI"}"#);
        assert!(plugin.hook("tool.after", "{}").unwrap().is_none());
    }

    #[test]
    fn js_hook_accepts_any_event_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("p.js");
        std::fs::write(
            &path,
            "globalThis.freedasHook = (event) => JSON.stringify({ event });",
        )
        .unwrap();
        trust(&path);
        let plugin = Plugin::new("hook-any-event", PluginKind::Js, path);
        assert_eq!(
            plugin.hook("gate.result", "{}").unwrap().unwrap(),
            r#"{"event":"gate.result"}"#
        );
        assert_eq!(
            plugin.hook("permission.ask", "{}").unwrap().unwrap(),
            r#"{"event":"permission.ask"}"#
        );
    }

    #[test]
    fn required_hook_failures_are_errors_not_silent_skips() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("boom.js"),
            "globalThis.freedasHook = () => { throw new Error('boom'); };",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("freedas-plugin.json"),
            serde_json::json!({"id": "req", "kind": "js", "entry": "boom.js", "required": true})
                .to_string(),
        )
        .unwrap();
        trust(&dir.path().join("boom.js"));
        let plugin = Plugin::new(
            "required-hook-fails-closed",
            PluginKind::Js,
            dir.path().to_path_buf(),
        );
        let error = plugin.hook("prompt", "{}").unwrap_err();
        assert!(error.contains("failed"), "{error}");
        // A disabled required plugin stays an error instead of degrading to None.
        for _ in 0..MAX_HOOK_FAILURES {
            let _ = plugin.try_hook("prompt", "{}");
        }
        let error = plugin.hook("prompt", "{}").unwrap_err();
        assert!(error.contains("disabled"), "{error}");
    }
}

/// Install a plugin: an npm package, or a local `.ts`/`.js`/`.wasm` file or
/// directory. Returns the value to add to the `plugin` config array.
pub async fn install(spec: &str, data_dir: &Path) -> Result<serde_json::Value, String> {
    let looks_like_path = spec.starts_with('.')
        || spec.starts_with('/')
        || spec.starts_with('~')
        || spec.ends_with(".ts")
        || spec.ends_with(".js")
        || spec.ends_with(".wasm");
    if looks_like_path {
        let cwd = std::env::current_dir().unwrap_or_default();
        if !Path::new(&expand_tilde(spec, &cwd)).exists() {
            return Err(format!("{spec} does not exist"));
        }
        return Ok(serde_json::json!(spec));
    }
    install_npm(spec, data_dir).await
}

/// Registry override from `FREEDAS_NPM_REGISTRY`, trimmed of trailing slashes.
fn npm_registry() -> Option<String> {
    std::env::var("FREEDAS_NPM_REGISTRY")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
}

static NPM_CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();

fn npm_client() -> Result<&'static reqwest::Client, String> {
    NPM_CLIENT
        .get_or_init(|| {
            let policy = reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() >= 5 {
                    return attempt.stop();
                }
                let url = attempt.url();
                if !matches!(url.scheme(), "http" | "https") {
                    return attempt.stop();
                }
                let first = attempt.previous().first();
                if first.is_some_and(|u| u.scheme() == "https") && url.scheme() != "https" {
                    return attempt.stop();
                }
                if url.host_str() != first.and_then(|u| u.host_str()) {
                    return attempt.stop();
                }
                attempt.follow()
            });
            reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(30))
                .redirect(policy)
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

async fn read_limited_response(
    response: reqwest::Response,
    max_bytes: usize,
    what: &str,
) -> Result<Vec<u8>, String> {
    let mut response = response
        .error_for_status()
        .map_err(|e| format!("{what}: {e}"))?;
    if let Some(len) = response.content_length()
        && len > max_bytes as u64
    {
        return Err(format!("{what} exceeds {max_bytes} byte limit"));
    }
    let mut out = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| format!("{what}: {e}"))? {
        if out.len().saturating_add(chunk.len()) > max_bytes {
            return Err(format!("{what} exceeds {max_bytes} byte limit"));
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

async fn fetch_registry_latest(
    client: &reqwest::Client,
    base: &str,
    name: &str,
) -> Result<Value, String> {
    if split_npm_package(name).is_none() {
        return Err(format!("unsafe package name: {name}"));
    }
    let resp = client
        .get(format!("{base}/{name}/latest"))
        .send()
        .await
        .map_err(|e| format!("registry: {e}"))?;
    let bytes = read_limited_response(resp, MAX_REGISTRY_JSON_BYTES, "registry response").await?;
    serde_json::from_slice(&bytes).map_err(|e| format!("registry response: {e}"))
}

fn ensure_not_symlink(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err(format!("refusing symlinked plugin path {}", path.display()))
        }
        _ => Ok(()),
    }
}

async fn install_npm(name: &str, data_dir: &Path) -> Result<serde_json::Value, String> {
    if split_npm_package(name).is_none() {
        return Err(format!("unsafe package name: {name}"));
    }
    let client = npm_client()?;
    let registry = npm_registry();
    let base = registry.as_deref().unwrap_or("https://registry.npmjs.org");
    let meta = fetch_registry_latest(client, base, name).await?;
    install_npm_from_meta(client, base, registry.is_some(), name, &meta, data_dir).await
}

async fn install_npm_from_meta(
    client: &reqwest::Client,
    base: &str,
    has_override: bool,
    name: &str,
    meta: &Value,
    data_dir: &Path,
) -> Result<serde_json::Value, String> {
    if split_npm_package(name).is_none() {
        return Err(format!("unsafe package name: {name}"));
    }
    let version = meta["version"]
        .as_str()
        .ok_or("no version in registry response")?;
    let tarball = meta["dist"]["tarball"]
        .as_str()
        .ok_or("no tarball in registry response")?;
    let integrity = meta["dist"]["integrity"]
        .as_str()
        .filter(|integrity| !integrity.is_empty())
        .ok_or("registry response has no integrity; refusing an unverified plugin")?;
    // Both values become path components under `<data>/plugins/`.
    if !safe_path_part(version) || version == "." || version.contains(['/', '@']) {
        return Err(format!(
            "registry returned an unsafe name/version: {name}@{version}"
        ));
    }
    // A registry that answers `latest` with an older build than the installed
    // one never silently downgrades: refuse unless explicitly allowed.
    if let Some(installed) = installed_version(name, data_dir)
        && version_cmp(version, &installed).is_lt()
        && !downgrade_allowed()
    {
        return Err(format!(
            "refusing to downgrade {name} from {installed} to {version}; set FREEDAS_PLUGIN_ALLOW_DOWNGRADE=1 to allow it"
        ));
    }
    let url = if tarball.starts_with("http://") || tarball.starts_with("https://") {
        tarball.to_string()
    } else {
        format!("{base}/{}", tarball.trim_start_matches('/'))
    };
    let parsed = reqwest::Url::parse(&url).map_err(|e| format!("tarball url: {e}"))?;
    if !matches!(parsed.scheme(), "http" | "https")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(format!("unsafe tarball url: {url}"));
    }
    // Without an explicit mirror, only https from the npm registry itself is allowed, so
    // registry metadata cannot redirect the download to an arbitrary host.
    if !has_override
        && (parsed.scheme() != "https" || parsed.host_str() != Some("registry.npmjs.org"))
    {
        return Err(format!(
            "registry returned tarball {url}; set FREEDAS_NPM_REGISTRY for a local mirror"
        ));
    }
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("download: {e}"))?;
    let bytes = read_limited_response(resp, MAX_TARBALL_BYTES, "download").await?;
    let expected = integrity
        .split_whitespace()
        .find_map(|token| token.strip_prefix("sha512-"))
        .ok_or("registry integrity is not sha512")?;
    use sha2::Digest;
    let digest = sha2::Sha512::digest(&bytes);
    let b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        digest.as_slice(),
    );
    if b64 != expected {
        return Err("integrity check failed".into());
    }

    let plugins_root = data_dir.join("plugins");
    std::fs::create_dir_all(&plugins_root).map_err(|e| e.to_string())?;
    ensure_not_symlink(&plugins_root)?;
    let dir = plugins_root.join(format!("{name}@{version}"));
    // Unpack into a staging directory so a rejected archive never lands in the install
    // location, write install metadata there, then move `package/` atomically into place.
    let staging = staging_dir(&plugins_root, name);
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let package = match unpack_package(&bytes, &staging) {
        Ok(package) => package,
        Err(error) => {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(error);
        }
    };
    if let Err(error) = std::fs::write(
        package.join("freedas-install.json"),
        serde_json::json!({"name": name, "version": version, "integrity": integrity}).to_string(),
    ) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(error.to_string());
    }
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        ensure_not_symlink(parent)?;
    }
    ensure_not_symlink(&dir)?;
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&package, &dir).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&staging);
    // Record the entry hash so load-time re-verification passes: the install
    // is itself the approval event, anchored by the registry integrity pin.
    record_installed_trust(&dir);
    Ok(serde_json::json!(dir.to_string_lossy()))
}

/// Pin an installed package's entry hash into `trusted_plugins.json` so the
/// load-time re-verification has a recorded anchor for registry plugins.
fn record_installed_trust(dir: &Path) {
    let Some(info) = installed_plugin(dir) else {
        return;
    };
    let plugin = Plugin::from(info);
    let Ok(entry) = plugin.resolve_entry() else {
        return;
    };
    let Ok(hash) = hash_file(&entry) else {
        return;
    };
    let key = fs::canonicalize(&entry)
        .unwrap_or(entry)
        .to_string_lossy()
        .into_owned();
    let store = trust_file();
    #[cfg(test)]
    let _guard = trust_serial();
    let mut trusted = read_trust(&store);
    trusted.insert(key, hash);
    let _ = write_trust(&store, &trusted);
}

fn canonicalize_or_ancestor(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return canon;
    }
    let mut tail = Vec::new();
    let mut cursor = path;
    while let Some(name) = cursor.file_name() {
        tail.push(name.to_os_string());
        let Some(parent) = cursor.parent() else {
            break;
        };
        if parent.as_os_str().is_empty() {
            break;
        }
        if let Ok(mut canon) = fs::canonicalize(parent) {
            for part in tail.into_iter().rev() {
                canon.push(part);
            }
            return canon;
        }
        cursor = parent;
    }
    path.to_path_buf()
}

/// Drop trust-store entries under a removed directory so `plugin remove`
/// does not leave approvable path/hash pairs behind for a later squatter.
pub fn prune_trust(dir: &Path) {
    prune_trust_in(&trust_file(), dir);
}

fn prune_trust_in(store: &Path, dir: &Path) {
    let canon = canonicalize_or_ancestor(dir);
    #[cfg(test)]
    let _guard = trust_serial();
    let mut trusted = read_trust(store);
    let before = trusted.len();
    trusted.retain(|key, _| !Path::new(key).starts_with(&canon));
    if trusted.len() != before {
        let _ = write_trust(store, &trusted);
    }
}

/// Unpack staging directory for one install: the package name keeps concurrent
/// installs of different packages apart, and the pid/time/counter suffix keeps
/// the name unpredictable so a pre-created path cannot divert the unpack.
/// The leading dot keeps scanners on `installed_packages` ignoring it.
static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

fn staging_dir(plugins_root: &Path, name: &str) -> PathBuf {
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let unique = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    plugins_root.join(format!(
        ".unpack-{safe}-{}-{nanos:x}-{unique:x}",
        std::process::id()
    ))
}

/// Newest installed version recorded for `name`, if any.
fn installed_version(name: &str, data_dir: &Path) -> Option<String> {
    let dir = installed_package_dir(name, data_dir)?;
    if let Ok(text) = read_capped_utf8(&dir.join("freedas-install.json"), MAX_MANIFEST_BYTES, true)
        && let Ok(record) = serde_json::from_str::<Value>(&text)
        && let Some(version) = record["version"].as_str()
    {
        return Some(version.to_owned());
    }
    dir.file_name()?
        .to_str()?
        .rsplit('@')
        .next()
        .map(str::to_owned)
}

/// Explicit opt-in to install an older build over a newer one.
fn downgrade_allowed() -> bool {
    matches!(
        std::env::var("FREEDAS_PLUGIN_ALLOW_DOWNGRADE")
            .ok()
            .as_deref(),
        Some("1" | "true" | "yes")
    )
}

/// Registry-supplied version becomes a path suffix: no separators, `@`, or `..`.
fn safe_path_part(value: &str) -> bool {
    !value.is_empty()
        && !value.contains("..")
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
}

struct BoundedReader<R> {
    inner: R,
    remaining: u64,
    limit: u64,
}

impl<R: Read> Read for BoundedReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let max = buf.len().min(self.remaining.saturating_add(1) as usize);
        let n = self.inner.read(&mut buf[..max])?;
        if n as u64 > self.remaining {
            return Err(std::io::Error::other(format!(
                "unpacked tarball exceeds {} byte limit",
                self.limit
            )));
        }
        self.remaining -= n as u64;
        Ok(n)
    }
}

/// Unpack an npm tarball into `staging` and return its `package/` directory.
///
/// Link and special entries are rejected, every entry must stay under `package/` with
/// normal path components only, total unpacked size and entry count are capped, and
/// `unpack_in` enforces containment a second time.
fn unpack_package(tarball: &[u8], staging: &Path) -> Result<PathBuf, String> {
    unpack_package_with_limits(tarball, staging, MAX_UNPACKED_BYTES, MAX_TAR_ENTRIES)
}

fn unpack_package_with_limits(
    tarball: &[u8],
    staging: &Path,
    max_unpacked_bytes: u64,
    max_entries: usize,
) -> Result<PathBuf, String> {
    let decoder = flate2::read::GzDecoder::new(std::io::Cursor::new(tarball));
    let bounded = BoundedReader {
        inner: decoder,
        remaining: max_unpacked_bytes,
        limit: max_unpacked_bytes,
    };
    let mut archive = tar::Archive::new(bounded);
    let mut entry_count = 0usize;
    for entry in archive.entries().map_err(|e| e.to_string())? {
        entry_count += 1;
        if entry_count > max_entries {
            return Err(format!("tarball exceeds {max_entries} entry limit"));
        }
        let mut entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.header().entry_type();
        if !(kind.is_file() || kind.is_dir()) {
            return Err(format!(
                "tarball entry {} is a link or special file",
                entry
                    .path()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default()
            ));
        }
        let path = entry
            .path()
            .map_err(|e| format!("tarball entry path: {e}"))?
            .into_owned();
        if !path.starts_with("package")
            || path
                .components()
                .any(|part| !matches!(part, PathComponent::Normal(_)))
        {
            return Err(format!(
                "tarball entry escapes the package: {}",
                path.display()
            ));
        }
        entry
            .unpack_in(staging)
            .map_err(|e| format!("unpack {}: {e}", path.display()))?;
    }
    let package = staging.join("package");
    if !package.is_dir() {
        return Err("tarball has no package/ directory".into());
    }
    Ok(package)
}

/// Installed package directories recorded by [`install`], scoped packages included.
fn installed_packages(data_dir: &Path) -> Vec<PathBuf> {
    let root = data_dir.join("plugins");
    let Ok(entries) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut packages = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        // Scoped packages live one level deeper: `<root>/@scope/<name>@<version>`.
        if name.starts_with('@') {
            if let Ok(scoped) = std::fs::read_dir(&path) {
                packages.extend(
                    scoped
                        .flatten()
                        .filter(|entry| entry.file_type().is_ok_and(|ft| ft.is_dir()))
                        .map(|entry| entry.path()),
                );
            }
        } else {
            packages.push(path);
        }
    }
    packages.sort();
    packages
}

/// Return `true` when `name` is an installed npm plugin under `data_dir`.
pub fn is_installed_npm(name: &str, data_dir: &Path) -> bool {
    installed_package_dir(name, data_dir)
        .is_some_and(|dir| dir.join("freedas-install.json").is_file())
}

/// Remove an installed npm (or scoped) plugin package under `<data>/plugins` and
/// prune its entries from the trust store.
pub fn remove_installed_package(name: &str, data_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let (scope, package) =
        split_npm_package(name).ok_or_else(|| format!("unsafe package name: {name}"))?;
    let root = data_dir.join("plugins");
    let scan_dir = match scope {
        Some(s) => root.join(format!("@{s}")),
        None => root,
    };
    let Ok(rd) = std::fs::read_dir(&scan_dir) else {
        return Ok(Vec::new());
    };
    let mut removed = Vec::new();
    for entry in rd.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if !ft.is_dir() || ft.is_symlink() {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().into_owned();
        let exact = fname
            .strip_prefix(package)
            .is_some_and(|rest| (rest.is_empty() && scope.is_none()) || rest.starts_with('@'));
        if exact {
            let path = entry.path();
            std::fs::remove_dir_all(&path).map_err(|e| e.to_string())?;
            prune_trust(&path);
            removed.push(path);
        }
    }
    if scope.is_some() && std::fs::read_dir(&scan_dir).is_ok_and(|mut it| it.next().is_none()) {
        let _ = std::fs::remove_dir(&scan_dir);
    }
    Ok(removed)
}

fn read_install_record(dir: &Path) -> Option<(String, String, Option<String>)> {
    let text =
        read_capped_utf8(&dir.join("freedas-install.json"), MAX_MANIFEST_BYTES, true).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let name = v["name"].as_str()?.to_owned();
    split_npm_package(&name)?;
    let pinned_version = v["version"].as_str().unwrap_or("").to_owned();
    let pinned_integrity = v["integrity"].as_str().map(str::to_owned);
    Some((name, pinned_version, pinned_integrity))
}

async fn update_one_from_dir(
    client: &reqwest::Client,
    base: &str,
    has_override: bool,
    name: &str,
    dir: &Path,
    data_dir: &Path,
    fail_on_unapproved: bool,
) -> Result<bool, String> {
    let Some((_, pinned_version, pinned_integrity)) = read_install_record(dir) else {
        return Ok(false);
    };
    let meta = fetch_registry_latest(client, base, name).await?;
    let latest = meta["version"]
        .as_str()
        .ok_or_else(|| "no version in registry response".to_string())?;
    let upstream_integrity = meta["dist"]["integrity"].as_str();
    let version_changed = latest != pinned_version;
    let integrity_changed = match (pinned_integrity.as_deref(), upstream_integrity) {
        (Some(old), Some(new)) => old != new,
        _ => false,
    };
    // A version or tarball integrity change is new upstream code: require
    // explicit `FREEDAS_PLUGIN_TRUST=1` so silent re-trust cannot happen.
    if (version_changed || integrity_changed) && !trust_opt_in() {
        let msg = format!(
            "plugin {name}: upstream changed {pinned_version} -> {latest}; re-run with {TRUST_ENV}=1 to approve the new code"
        );
        if fail_on_unapproved {
            return Err(msg);
        }
        eprintln!("{msg}");
        return Ok(false);
    }
    install_npm_from_meta(client, base, has_override, name, &meta, data_dir).await?;
    Ok(true)
}

/// Update one installed npm plugin by package name.
pub async fn update_package(name: &str, data_dir: &Path) -> Result<bool, String> {
    let Some(dir) = installed_package_dir(name, data_dir) else {
        return Ok(false);
    };
    if !dir.join("freedas-install.json").is_file() {
        return Ok(false);
    }
    let client = npm_client()?;
    let registry = npm_registry();
    let base = registry.as_deref().unwrap_or("https://registry.npmjs.org");
    update_one_from_dir(client, base, registry.is_some(), name, &dir, data_dir, true).await
}

/// Re-install npm plugins recorded by [`install`].
pub async fn update(data_dir: &Path) -> Result<Vec<String>, String> {
    let client = npm_client()?;
    let registry = npm_registry();
    let base = registry.as_deref().unwrap_or("https://registry.npmjs.org");
    let mut seen = HashSet::new();
    let mut updated = Vec::new();
    for dir in installed_packages(data_dir) {
        let Some((name, _, _)) = read_install_record(&dir) else {
            continue;
        };
        if !seen.insert(name.clone()) {
            continue;
        }
        let active_dir = installed_package_dir(&name, data_dir).unwrap_or(dir);
        if update_one_from_dir(
            client,
            base,
            registry.is_some(),
            &name,
            &active_dir,
            data_dir,
            false,
        )
        .await?
        {
            updated.push(name);
        }
    }
    Ok(updated)
}

#[cfg(test)]
mod npm_tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn package_tgz() -> Vec<u8> {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        {
            let mut tar = tar::Builder::new(&mut gz);
            for (name, data) in [
                (
                    "package/freedas-plugin.json",
                    &br#"{"id":"acme.test","kind":"wasm","entry":"index.wasm"}"#[..],
                ),
                ("package/index.wasm", &b"\0asm"[..]),
            ] {
                let mut header = tar::Header::new_gnu();
                header.set_size(data.len() as u64);
                header.set_mode(0o644);
                tar.append_data(&mut header, name, data).unwrap();
            }
            tar.finish().unwrap();
        }
        gz.finish().unwrap()
    }

    /// `dist.integrity` for a tarball, in the registry's `sha512-<base64>` form.
    fn integrity(tarball: &[u8]) -> String {
        use sha2::Digest;
        let digest = sha2::Sha512::digest(tarball);
        format!(
            "sha512-{}",
            base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                digest.as_slice()
            )
        )
    }

    fn tarball_with(name: &str, data: &[u8], kind: tar::EntryType, link: Option<&str>) -> Vec<u8> {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        {
            let mut tar = tar::Builder::new(&mut gz);
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            header.set_entry_type(kind);
            if let Some(link) = link {
                header.set_link_name(link).unwrap();
            }
            // `Header::set_path` refuses `..` and absolute paths, so write the raw name:
            // the point of the test is that the reader rejects them.
            assert!(name.len() <= 100);
            header.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
            header.set_cksum();
            tar.append(&header, data).unwrap();
            tar.finish().unwrap();
        }
        gz.finish().unwrap()
    }

    #[test]
    fn unpack_rejects_entries_outside_the_package() {
        for entry in ["../x.wasm", "/etc/x.wasm", "package/../../x.wasm"] {
            let tarball = tarball_with(entry, b"\0asm", tar::EntryType::Regular, None);
            let dir = tempfile::tempdir().unwrap();
            let staging = dir.path().join("staging");
            std::fs::create_dir_all(&staging).unwrap();

            let error = unpack_package(&tarball, &staging).unwrap_err();
            assert!(error.contains("escapes"), "{entry}: {error}");
            assert!(!dir.path().join("x.wasm").exists(), "{entry}");
            assert!(!dir.path().join("etc").exists(), "{entry}");
        }
    }

    #[test]
    fn unpack_rejects_link_entries() {
        let tarball = tarball_with(
            "package/x.wasm",
            b"",
            tar::EntryType::Symlink,
            Some("/etc/passwd"),
        );
        let dir = tempfile::tempdir().unwrap();
        let staging = dir.path().join("staging");
        std::fs::create_dir_all(&staging).unwrap();

        let error = unpack_package(&tarball, &staging).unwrap_err();
        assert!(error.contains("link"), "{error}");
        assert!(!staging.join("package").join("x.wasm").exists());
    }

    #[test]
    fn unpack_accepts_a_package_root() {
        let tarball = tarball_with(
            "package/index.wasm",
            b"\0asm",
            tar::EntryType::Regular,
            None,
        );
        let dir = tempfile::tempdir().unwrap();
        let staging = dir.path().join("staging");
        std::fs::create_dir_all(&staging).unwrap();

        let package = unpack_package(&tarball, &staging).unwrap();
        assert!(package.join("index.wasm").is_file());
    }

    #[test]
    fn unpack_rejects_excess_entries_or_decompressed_bytes() {
        let tgz = tarball_with(
            "package/index.wasm",
            &[b'a'; 64],
            tar::EntryType::Regular,
            None,
        );
        let dir = tempfile::tempdir().unwrap();
        let staging = dir.path().join("staging");
        std::fs::create_dir_all(&staging).unwrap();
        let err = unpack_package_with_limits(&tgz, &staging, 100, 10).unwrap_err();
        assert!(err.contains("byte limit"), "{err}");

        let pkg_tgz = package_tgz();
        let err =
            unpack_package_with_limits(&pkg_tgz, &staging, MAX_UNPACKED_BYTES, 1).unwrap_err();
        assert!(err.contains("entry limit"), "{err}");
    }

    static NPM_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    struct RegistryEnvGuard;

    impl Drop for RegistryEnvGuard {
        fn drop(&mut self) {
            unsafe { std::env::remove_var("FREEDAS_NPM_REGISTRY") };
        }
    }

    fn set_registry_env(url: &str) -> RegistryEnvGuard {
        unsafe { std::env::set_var("FREEDAS_NPM_REGISTRY", url) };
        RegistryEnvGuard
    }

    #[tokio::test]
    async fn npm_install_honours_registry_override() {
        let _env_lock = NPM_ENV_LOCK.lock().await;
        let tgz = package_tgz();
        let sum = integrity(&tgz);
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/acme-plugin/latest"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "name": "acme-plugin",
                "version": "1.0.0",
                "dist": {
                    "tarball": format!("{}/acme-plugin/-/acme-plugin-1.0.0.tgz", server.uri()),
                    "integrity": sum.clone(),
                },
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/acme-plugin/-/acme-plugin-1.0.0.tgz"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(tgz.clone()))
            .mount(&server)
            .await;
        // A relative tarball resolves against the configured registry base.
        Mock::given(method("GET"))
            .and(path("/acme-rel/latest"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "name": "acme-rel",
                "version": "1.0.0",
                "dist": { "tarball": "acme-rel/-/acme-rel-1.0.0.tgz", "integrity": sum },
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/acme-rel/-/acme-rel-1.0.0.tgz"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(tgz))
            .mount(&server)
            .await;

        let data = tempfile::tempdir().unwrap();
        let _guard = set_registry_env(&server.uri());

        let dir = data.path().join("plugins").join("acme-plugin@1.0.0");
        let installed = install("acme-plugin", data.path()).await.unwrap();
        assert_eq!(installed, serde_json::json!(dir.to_string_lossy()));
        assert!(dir.join("freedas-plugin.json").is_file());
        assert!(dir.join("index.wasm").is_file());

        // Second install is idempotent: same path, no duplicate version directory.
        assert_eq!(
            install("acme-plugin", data.path()).await.unwrap(),
            installed
        );
        assert_eq!(
            std::fs::read_dir(data.path().join("plugins"))
                .unwrap()
                .count(),
            1
        );

        let rel = data.path().join("plugins").join("acme-rel@1.0.0");
        assert_eq!(
            install("acme-rel", data.path()).await.unwrap(),
            serde_json::json!(rel.to_string_lossy())
        );
        assert!(rel.join("freedas-plugin.json").is_file());
    }

    fn package_json_tgz() -> Vec<u8> {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        {
            let mut tar = tar::Builder::new(&mut gz);
            for (name, data) in [
                (
                    "package/package.json",
                    &br#"{"name":"@acme/pkg","version":"1.0.0","freedas":"dist/plugin.js"}"#[..],
                ),
                (
                    "package/dist/plugin.js",
                    &b"globalThis.freedasInit = (cfg) => JSON.stringify({ ok: true, cfg });"[..],
                ),
            ] {
                let mut header = tar::Header::new_gnu();
                header.set_size(data.len() as u64);
                header.set_mode(0o644);
                tar.append_data(&mut header, name, data).unwrap();
            }
            tar.finish().unwrap();
        }
        gz.finish().unwrap()
    }

    #[tokio::test]
    async fn npm_package_json_trust_update_single_fetch_and_uninstall() {
        let _env_lock = NPM_ENV_LOCK.lock().await;
        let tgz = package_json_tgz();
        let sum = integrity(&tgz);
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/@acme/pkg/latest"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "name": "@acme/pkg",
                "version": "1.0.0",
                "dist": {
                    "tarball": format!("{}/@acme/pkg/-/pkg-1.0.0.tgz", server.uri()),
                    "integrity": sum.clone(),
                },
            })))
            .expect(2) // Once for install(), once for update_package() (no double fetch)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/@acme/pkg/-/pkg-1.0.0.tgz"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(tgz.clone()))
            .expect(2)
            .mount(&server)
            .await;

        let data = tempfile::tempdir().unwrap();
        let _guard = set_registry_env(&server.uri());
        let dir = data.path().join("plugins").join("@acme").join("pkg@1.0.0");
        assert!(!is_installed_npm("@acme/pkg", data.path()));
        install("@acme/pkg", data.path()).await.unwrap();
        assert!(is_installed_npm("@acme/pkg", data.path()));
        assert!(!is_installed_npm("@acme/pkg-other", data.path()));

        // Package using package.json `"freedas"` gets trust recorded on install and runs immediately.
        let found = discover_from_config(
            &[freedas_core::config::PluginSpec::Simple("@acme/pkg".into())],
            data.path(),
            data.path(),
            data.path(),
        );
        assert_eq!(found.len(), 1);
        assert!(found[0].initialize().unwrap().contains("\"ok\":true"));

        // Single-package update uses one registry metadata request on matching version.
        assert!(update_package("@acme/pkg", data.path()).await.unwrap());

        // Upstream bump without FREEDAS_PLUGIN_TRUST=1 must fail closed without downloading 2.0.0.
        let bumped = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/@acme/pkg/latest"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "name": "@acme/pkg",
                "version": "2.0.0",
                "dist": {
                    "tarball": format!("{}/@acme/pkg/-/pkg-2.0.0.tgz", bumped.uri()),
                    "integrity": sum.clone(),
                },
            })))
            .mount(&bumped)
            .await;
        let _guard2 = set_registry_env(&bumped.uri());
        let err = update_package("@acme/pkg", data.path()).await.unwrap_err();
        assert!(err.contains("upstream changed"), "{err}");
        let bulk = update(data.path()).await.unwrap();
        assert!(
            bulk.is_empty(),
            "bumped package must not auto-update: {bulk:?}"
        );
        assert!(
            !data
                .path()
                .join("plugins")
                .join("@acme")
                .join("pkg@2.0.0")
                .exists()
        );

        // Removing `@acme/pkg` removes scoped install dir without prefix-colliding with `@acme/pkg-other`.
        let other = data
            .path()
            .join("plugins")
            .join("@acme")
            .join("pkg-other@1.0.0");
        std::fs::create_dir_all(&other).unwrap();
        let removed = remove_installed_package("@acme/pkg", data.path()).unwrap();
        assert_eq!(removed, vec![dir.clone()]);
        assert!(!dir.exists());
        assert!(other.exists());
    }

    #[tokio::test]
    async fn npm_install_rejects_userinfo_tarball_urls() {
        let _env_lock = NPM_ENV_LOCK.lock().await;
        let tgz = package_tgz();
        let sum = integrity(&tgz);
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/bad-url/latest"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "name": "bad-url",
                "version": "1.0.0",
                "dist": {
                    "tarball": format!("http://user:pass@127.0.0.1:{}/bad.tgz", server.address().port()),
                    "integrity": sum,
                },
            })))
            .mount(&server)
            .await;

        let data = tempfile::tempdir().unwrap();
        let _guard = set_registry_env(&server.uri());
        let err = install("bad-url", data.path()).await.unwrap_err();
        assert!(err.contains("unsafe tarball url"), "{err}");
    }
}
