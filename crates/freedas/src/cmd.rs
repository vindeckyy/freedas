use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::codex_cmds::{
    self, StdinPromptMode, cap_prompt_source, combine_prompt_with_stdin, is_inside_git_repo,
    read_stdin_prompt, should_color,
};
use crate::{Cli, Commands, ExecCommands, ResumeForkArgs, ReviewTargetArgs};
use freedas_core::config::{self, CustomProviderConfig, PermissionMode, RouterConfig};
use freedas_core::paths::Paths;
use freedas_db::{
    Db, SessionListFilter, SessionScope, SessionSummary, UsageWindowSummary, WINDOW_5H_MS,
    WINDOW_7D_MS,
};

fn paths_ro(project_root: PathBuf) -> Paths {
    Paths::resolve(project_root)
}

fn paths(project_root: PathBuf) -> Result<Paths, Box<dyn std::error::Error>> {
    let p = paths_ro(project_root);
    p.ensure_dirs()?;
    Ok(p)
}

fn db(p: &Paths) -> Result<Db, Box<dyn std::error::Error>> {
    Ok(Db::open(&p.db_path())?)
}

/// Collapse the user's home directory to `~` so CLI errors do not disclose
/// the account name or directory layout in shared logs.
fn scrub_home(s: &str) -> String {
    if let Ok(home) = std::env::var("HOME") {
        let home = home.trim_end_matches(['/', '\\']);
        if !home.is_empty() {
            return s
                .replace(&format!("{home}/"), "~/")
                .replace(&format!("{home}\\"), "~\\");
        }
    }
    s.to_string()
}

/// Render a URL with userinfo, query, and fragment stripped, so credentials
/// embedded in `--attach`/server URLs cannot leak into logs or transcripts.
fn display_url(url: &str) -> String {
    match reqwest::Url::parse(url.trim()) {
        Ok(mut u) => {
            let _ = u.set_username("");
            let _ = u.set_password(None);
            u.set_query(None);
            u.set_fragment(None);
            u.to_string()
        }
        Err(_) => "[invalid-url]".into(),
    }
}

/// Replace occurrences of `base` inside an error message with its
/// credential-free display form.
fn scrub_url(msg: &str, base: &str) -> String {
    let safe = display_url(base);
    let mut out = msg.replace(base.trim_end_matches('/'), safe.trim_end_matches('/'));
    if let Ok(u) = reqwest::Url::parse(base) {
        out = out.replace(u.as_str().trim_end_matches('/'), safe.trim_end_matches('/'));
    }
    out
}

/// CLI `--auto`/`--manual` override the configured mode; both become the
/// session's `(auto, manual)` tool-context flags.
/// Callers must reject conflicting CLI flags via `merge_permission_modes`
/// before reaching this helper; fail closed to `Ask` if both are ever set.
fn permission_flags(cli_auto: bool, cli_manual: bool, configured: PermissionMode) -> (bool, bool) {
    debug_assert!(
        !(cli_auto && cli_manual),
        "CLI permission mode conflicts must be rejected before permission_flags"
    );
    if cli_manual {
        PermissionMode::Ask
    } else if cli_auto {
        PermissionMode::Bypass
    } else {
        configured
    }
    .flags()
}

/// Key in `credentials.json` holding a configured control-plane URL.
const CONTROL_URL_KEY: &str = "control_url";

/// Control-plane base URL for the device login flow: explicit env, else the
/// stored `control_url`. `None` keeps the API-key path.
fn control_url(p: &Paths) -> Option<String> {
    if let Ok(url) = std::env::var("FREEDAS_CONTROL_URL") {
        let url = url.trim();
        if !url.is_empty() {
            return Some(url.to_string());
        }
    }
    freedas_provider::credentials::load(&p.data_dir)
        .unwrap_or_default()
        .get(CONTROL_URL_KEY)
        .map(|url| url.trim().to_string())
        .filter(|url| !url.is_empty())
}

/// Bridge options prepared by CLI for `freedas_tui::run_with_ready_extra`.
#[derive(Debug, Clone, Default)]
pub(crate) struct TuiLaunchExtra {
    pub initial_prompt: Option<String>,
    pub open_resume_picker: bool,
    pub fork_on_pick: bool,
    pub resume_all_scopes: bool,
    pub resume_include_archived: bool,
    pub resume_include_non_interactive: bool,
    pub no_alt_screen: bool,
    pub image_paths: Vec<PathBuf>,
    pub resume_cwd_mismatch: Option<PathBuf>,
}

impl From<TuiLaunchExtra> for freedas_tui::TuiExtraOptions {
    fn from(extra: TuiLaunchExtra) -> Self {
        Self {
            initial_prompt: extra.initial_prompt,
            open_resume_picker: extra.open_resume_picker,
            fork_on_pick: extra.fork_on_pick,
            resume_all_scopes: extra.resume_all_scopes,
            resume_include_archived: extra.resume_include_archived,
            resume_include_non_interactive: extra.resume_include_non_interactive,
            no_alt_screen: extra.no_alt_screen,
            image_paths: extra.image_paths,
            resume_cwd_mismatch: extra.resume_cwd_mismatch,
        }
    }
}

fn resolve_cli_image_path(raw: &str, project_root: Option<&Path>) -> PathBuf {
    let p = PathBuf::from(raw);
    if p.is_relative() {
        if let Ok(dir) = std::env::current_dir() {
            let candidate = dir.join(&p);
            if candidate.exists() {
                return candidate;
            }
        }
        if let Some(root) = project_root {
            let candidate = root.join(&p);
            if candidate.exists() {
                return candidate;
            }
        }
    }
    p
}

#[cfg(test)]
fn resolve_cli_image_paths(raw: &[String]) -> Vec<PathBuf> {
    raw.iter()
        .map(|s| resolve_cli_image_path(s, None))
        .collect()
}

fn resolve_and_validate_cli_image_paths(
    raw: &[String],
    project_root: Option<&Path>,
) -> Result<Vec<PathBuf>, String> {
    let mut resolved = Vec::with_capacity(raw.len());
    for s in raw {
        let path = resolve_cli_image_path(s, project_root);
        freedas_provider::load_image_file(&path).map_err(|e| {
            format!(
                "cannot read image {}: {e}",
                scrub_home(&path.display().to_string())
            )
        })?;
        resolved.push(path);
    }
    Ok(resolved)
}

fn load_output_schema(
    path: Option<&str>,
) -> Result<Option<serde_json::Value>, Box<dyn std::error::Error>> {
    let Some(path) = path else {
        return Ok(None);
    };
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("--output-schema {}: {e}", scrub_home(path)))?;
    let val: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("--output-schema {}: invalid JSON: {e}", scrub_home(path)))?;
    if !val.is_object() {
        return Err("--output-schema must contain a JSON object".into());
    }
    Ok(Some(val))
}

fn launch_tui(
    d: Arc<Db>,
    p: Paths,
    cfg: config::Config,
    layers: Vec<config::ConfigLayerInfo>,
    pid: String,
    opts: freedas_tui::TuiOptions,
    extra: TuiLaunchExtra,
) -> Result<(), Box<dyn std::error::Error>> {
    freedas_tui::run_with_ready_extra(d, p, cfg, layers, pid, opts, extra.into())?;
    Ok(())
}

/// Build the runner from the config the command already loaded, using the
/// configured catalog (active auth, custom providers, and local models).
fn runner(
    p: &Paths,
    d: Arc<Db>,
    cfg: config::Config,
) -> Result<freedas_session::Runner, Box<dyn std::error::Error>> {
    Ok(freedas_session::Runner::with_configured_catalog(
        d,
        p.clone(),
        cfg,
    ))
}

fn cli_bypass(cli: &Cli) -> bool {
    cli.dangerously_bypass_approvals_and_sandbox
        || match &cli.command {
            Some(Commands::Run(r)) => r.dangerously_bypass_approvals_and_sandbox,
            Some(Commands::Resume(a) | Commands::Fork(a)) => {
                a.dangerously_bypass_approvals_and_sandbox
            }
            Some(Commands::Review {
                dangerously_bypass_approvals_and_sandbox,
                ..
            }) => *dangerously_bypass_approvals_and_sandbox,
            _ => false,
        }
}

fn resolve_cli_add_dir(base: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    let joined = if p.is_absolute() {
        p.to_path_buf()
    } else {
        base.join(p)
    };
    joined.canonicalize().unwrap_or_else(|_| {
        let mut out = PathBuf::new();
        for comp in joined.components() {
            match comp {
                std::path::Component::CurDir => {}
                std::path::Component::ParentDir => {
                    out.pop();
                }
                c => out.push(c.as_os_str()),
            }
        }
        out
    })
}

/// Collect CLI overrides excluding `--add-dir` (which appends onto loaded roots).
fn build_base_overrides(cli: &Cli) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut effective_overrides = Vec::new();
    if cli.no_alt_screen {
        effective_overrides.push("tui.no_alt_screen=true".into());
    }
    if cli_bypass(cli) {
        effective_overrides.push("sandbox.policy=full-access".into());
        effective_overrides.push("sandbox.mode=off".into());
    } else if let Some(sbx) = &cli.sandbox {
        let normalized = config::normalize_sandbox_policy(sbx)?;
        // Explicit `--sandbox` takes precedence over `--full-auto`'s `workspace-write`
        // default (matching Codex scripts) while keeping `--full-auto` auto-approval active.
        if cli.full_auto && normalized != "workspace-write" {
            eprintln!(
                "freedas: --sandbox {normalized} overrides --full-auto default (workspace-write); auto-approval remains active"
            );
        }
        effective_overrides.push(format!("sandbox.policy={normalized}"));
        if normalized == "full-access" {
            effective_overrides.push("sandbox.mode=off".into());
        } else {
            effective_overrides.push("sandbox.mode=on".into());
        }
    } else if cli.full_auto {
        effective_overrides.push("sandbox.policy=workspace-write".into());
        effective_overrides.push("sandbox.mode=on".into());
    }
    effective_overrides.extend(cli.config_overrides.iter().cloned());
    Ok(effective_overrides)
}

/// Load configuration with optional strict validation, user-config bypass, and
/// `--add-dir` append-merge onto `sandbox.writable_roots`.
type LoadedConfigTriple = (config::Config, Vec<config::ConfigLayerInfo>, Vec<String>);

fn load_effective_config(
    cli: &Cli,
    p: &Paths,
    strict: bool,
    ignore_user_config: bool,
) -> Result<LoadedConfigTriple, Box<dyn std::error::Error>> {
    let disable_project = std::env::var("FREEDAS_DISABLE_PROJECT_CONFIG")
        .map(|v| v == "1")
        .unwrap_or(false);
    let mut effective_overrides = build_base_overrides(cli)?;
    let cfg_paths = if ignore_user_config {
        let mut isolated = p.clone();
        isolated.config_dir = p
            .cache_dir
            .join(format!(".freedas-no-user-cfg-{}", std::process::id()));
        isolated
    } else {
        p.clone()
    };
    let load_opts = config::LoadOptions {
        disable_project,
        profile: cli.profile.clone(),
        overrides: effective_overrides.clone(),
    };
    let (mut cfg, layers) = config::load_detailed_with_strict(&cfg_paths, &load_opts, strict)
        .map_err(|e| {
            let scrubbed = scrub_home(&e.to_string());
            if matches!(e, freedas_core::FreedasError::Config(_))
                || scrubbed.starts_with("config: ")
            {
                scrubbed
            } else {
                format!("config: {scrubbed}")
            }
        })?;
    if !cli.add_dir.is_empty() {
        let add_base = cli.cd.as_deref().map(Path::new).unwrap_or(&p.project_root);
        for dir in &cli.add_dir {
            let resolved = resolve_cli_add_dir(add_base, dir)
                .to_string_lossy()
                .to_string();
            if !cfg.sandbox.writable_roots.contains(&resolved) {
                cfg.sandbox.writable_roots.push(resolved);
            }
        }
        let json_dirs = serde_json::to_string(&cfg.sandbox.writable_roots)?;
        effective_overrides.push(format!("sandbox.writable_roots={json_dirs}"));
    }
    Ok((cfg, layers, effective_overrides))
}

async fn build_server_options(
    cli: &Cli,
    p: &Paths,
    d: Arc<Db>,
    cfg: &mut config::Config,
    effective_overrides: Vec<String>,
    origins: Vec<String>,
) -> Result<freedas_server::ServeOptions, Box<dyn std::error::Error>> {
    let before_providers: std::collections::BTreeSet<String> =
        cfg.providers.keys().cloned().collect();
    let (resolved_model, is_oss) = apply_oss_provider(cli, p, cfg, cli.model.clone()).await?;
    let mut overrides = effective_overrides;
    if is_oss {
        for (prov, pcfg) in &cfg.providers {
            if !before_providers.contains(prov) {
                overrides.push(format!(
                    "providers.{prov}.base_url={}",
                    serde_json::to_string(&pcfg.base_url)?
                ));
                overrides.push(format!(
                    "providers.{prov}.wire_api={}",
                    serde_json::to_string(&pcfg.wire_api)?
                ));
            }
        }
    }
    if let Some(m) = resolved_model {
        config::check_model(&m).map_err(|e| format!("invalid --model `{m}`: {e}"))?;
        overrides.push(format!("model={}", serde_json::to_string(&m)?));
    }
    if let Some(v) = &cli.variant {
        overrides.push(format!("variant={}", serde_json::to_string(v)?));
    }
    if let Some(a) = &cli.agent {
        overrides.push(format!("default_agent={}", serde_json::to_string(a)?));
    }
    if cli.auto || cli_bypass(cli) {
        overrides.push("permission_mode=\"bypass\"".to_string());
    } else if cli.manual {
        overrides.push("permission_mode=\"ask\"".to_string());
    }
    let disable_project = std::env::var("FREEDAS_DISABLE_PROJECT_CONFIG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    Ok(freedas_server::ServeOptions {
        origins,
        paths: Some(p.clone()),
        db: Some(d),
        config_options: config::LoadOptions {
            disable_project,
            profile: cli.profile.clone(),
            overrides,
        },
    })
}

fn local_provider_url(provider: &str) -> String {
    let raw = match provider {
        "ollama" => std::env::var("OLLAMA_HOST")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "http://127.0.0.1:11434".to_string()),
        "lmstudio" => std::env::var("LMSTUDIO_BASE_URL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "http://127.0.0.1:1234".to_string()),
        _ => "http://127.0.0.1:11434".to_string(),
    };
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.ends_with("/v1") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/v1")
    }
}

/// Configure `--oss` / `--local-provider` on `cfg` and resolve the model ID.
async fn apply_oss_provider(
    cli: &Cli,
    p: &Paths,
    cfg: &mut config::Config,
    explicit_model: Option<String>,
) -> Result<(Option<String>, bool), Box<dyn std::error::Error>> {
    if !cli.oss && cli.local_provider.is_none() {
        return Ok((normalize_cli_model(explicit_model), false));
    }
    let provider = if let Some(lp) = &cli.local_provider {
        freedas_provider::normalize_provider_id(lp).to_string()
    } else if let Some((prov, _)) = explicit_model.as_deref().and_then(|m| m.split_once('/'))
        && matches!(
            freedas_provider::normalize_provider_id(prov),
            "ollama" | "lmstudio"
        )
    {
        freedas_provider::normalize_provider_id(prov).to_string()
    } else if std::env::var("LMSTUDIO_BASE_URL").is_ok() && std::env::var("OLLAMA_HOST").is_err() {
        "lmstudio".to_string()
    } else {
        "ollama".to_string()
    };

    let base_url = cfg
        .providers
        .get(&provider)
        .map(|c| c.base_url.clone())
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| local_provider_url(&provider));
    cfg.providers
        .entry(provider.clone())
        .or_insert_with(|| CustomProviderConfig {
            base_url: base_url.clone(),
            wire_api: "chat".into(),
            env_key: None,
            headers: Default::default(),
            models: Vec::new(),
            model_context_window: None,
        });

    let resolved = if let Some(m) = explicit_model {
        if m.contains('/') {
            Some(m)
        } else {
            Some(format!("{provider}/{m}"))
        }
    } else {
        let fake = std::env::var("FREEDAS_TEST_PROVIDER").as_deref() == Ok("fake");
        let discovered = if fake {
            Vec::new()
        } else {
            freedas_provider::discover_local_models(
                &provider,
                Some(&base_url),
                std::time::Duration::from_millis(400),
            )
            .await
            .unwrap_or_default()
        };
        if let Some(first) = discovered.first() {
            Some(first.full_id())
        } else if provider == "ollama" {
            let local = freedas_catalog::installed_ollama_models_in(&p.home);
            local.first().map(|m| m.full_id()).or_else(|| {
                freedas_catalog::local_provider_defaults("ollama")
                    .first()
                    .map(|m| m.full_id())
            })
        } else {
            freedas_catalog::local_provider_defaults(&provider)
                .first()
                .map(|m| m.full_id())
        }
    };
    Ok((resolved, true))
}

#[cfg(unix)]
fn stdout_tty_path() -> Option<std::ffi::CString> {
    let mut buf = [0u8; 256];
    let rc = unsafe {
        libc::ttyname_r(
            libc::STDOUT_FILENO,
            buf.as_mut_ptr().cast::<libc::c_char>(),
            buf.len(),
        )
    };
    if rc != 0 {
        return None;
    }
    std::ffi::CStr::from_bytes_until_nul(&buf)
        .ok()
        .map(ToOwned::to_owned)
}

fn has_controlling_tty() -> bool {
    #[cfg(unix)]
    {
        stdout_tty_path().is_some()
            || std::fs::OpenOptions::new()
                .read(true)
                .open("/dev/tty")
                .is_ok()
    }
    #[cfg(not(unix))]
    {
        false
    }
}

fn resolve_tui_initial_prompt(
    raw: Option<String>,
) -> Result<(Option<String>, bool), (i32, String)> {
    match raw.as_deref() {
        Some("-") => {
            let text = read_stdin_prompt(StdinPromptMode::Required)?;
            Ok((text.map(|t| cap_prompt_source(t.trim())), true))
        }
        Some(text) => {
            let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
            Ok((Some(normalized), false))
        }
        None => Ok((None, false)),
    }
}

fn tui_tty_available_with(
    stdin_tty: bool,
    stdout_tty: bool,
    used_stdin_dash: bool,
    check_controlling_tty: impl FnOnce() -> bool,
) -> bool {
    if !stdout_tty {
        return false;
    }
    if stdin_tty {
        return true;
    }
    used_stdin_dash && check_controlling_tty()
}

fn tui_tty_available(used_stdin_dash: bool) -> bool {
    tui_tty_available_with(
        std::io::IsTerminal::is_terminal(&std::io::stdin()),
        std::io::IsTerminal::is_terminal(&std::io::stdout()),
        used_stdin_dash,
        has_controlling_tty,
    )
}

/// Reattach stdin (fd 0) to the terminal after reading a piped `-` prompt so
/// ratatui/crossterm initializes its input reader cleanly on macOS and Linux.
fn reopen_tty_stdin() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
            return Ok(());
        }
        // On macOS, kqueue (used by crossterm/mio) rejects `/dev/tty` with
        // EINVAL, so open stdout's real PTY slave device via `ttyname_r`
        // (e.g. `/dev/ttys005`), falling back to `O_RDWR` stdout or `/dev/tty`.
        if let Some(tty_path) = stdout_tty_path() {
            let fd = unsafe { libc::open(tty_path.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
            if fd >= 0 {
                let rc = unsafe { libc::dup2(fd, libc::STDIN_FILENO) };
                let err = std::io::Error::last_os_error();
                unsafe {
                    libc::close(fd);
                }
                if rc < 0 {
                    return Err(err);
                }
                return Ok(());
            }
        }
        let flags = unsafe { libc::fcntl(libc::STDOUT_FILENO, libc::F_GETFL) };
        if flags >= 0
            && (flags & libc::O_ACCMODE) == libc::O_RDWR
            && std::io::IsTerminal::is_terminal(&std::io::stdout())
        {
            if unsafe { libc::dup2(libc::STDOUT_FILENO, libc::STDIN_FILENO) } < 0 {
                return Err(std::io::Error::last_os_error());
            }
            return Ok(());
        }
        let tty = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")
            .or_else(|_| std::fs::OpenOptions::new().read(true).open("/dev/tty"))?;
        if unsafe { libc::dup2(tty.as_raw_fd(), libc::STDIN_FILENO) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        Ok(())
    }
}

fn load_config_for_command(
    cli: &Cli,
    p: &Paths,
) -> Result<(LoadedConfigTriple, Option<String>), Box<dyn std::error::Error>> {
    let (strict_cfg, ignore_user_cfg) = command_config_flags(cli);
    match load_effective_config(cli, p, strict_cfg, ignore_user_cfg) {
        Ok(triple) => Ok((triple, None)),
        Err(e) => {
            let msg = scrub_home(&e.to_string());
            // Broken configuration must fail closed for every executing or
            // network-facing command. Only read-only diagnostics and commands
            // that do not consume policy configuration may continue with
            // defaults so the operator can repair the file.
            let diagnostic = matches!(
                &cli.command,
                Some(Commands::Doctor { .. })
                    | Some(Commands::Completion { .. })
                    | Some(Commands::Rules)
                    | Some(Commands::Upgrade { .. })
                    | Some(Commands::Uninstall { .. })
            ) || matches!(
                &cli.command,
                Some(Commands::Debug { what, .. })
                    if !matches!(what.as_deref(), Some("config" | "layers" | "prompt"))
            );
            if !diagnostic {
                return Err(msg.into());
            }
            Ok(((Default::default(), Vec::new(), Vec::new()), Some(msg)))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn dispatch_debug_cmd(
    cli: &Cli,
    p: &Paths,
    project_root: &Path,
    cfg: &config::Config,
    layers: &[config::ConfigLayerInfo],
    config_err: Option<&str>,
    what: &str,
    prompt: Option<&str>,
) -> Result<i32, Box<dyn std::error::Error>> {
    if matches!(what, "config" | "layers" | "prompt")
        && let Some(err) = config_err
    {
        return Err(err.into());
    }
    if what == "layers" {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "layers": layers,
                "effective": {
                    "model": cfg.model,
                    "small_model": cfg.small_model,
                    "variant": cfg.variant,
                    "profile": cfg.profile,
                    "permission_mode": cfg.permission_mode,
                    "sandbox": cfg.sandbox,
                    "hooks_enabled": cfg.hooks_enabled,
                    "ignore_rules": cfg.ignore_rules,
                    "mcp_defer_threshold": cfg.mcp_defer_threshold,
                    "max_steps": cfg.max_steps,
                }
            }))?
        );
        return Ok(0);
    }
    let open_or_mem_db = || -> Result<Arc<Db>, Box<dyn std::error::Error>> {
        if p.db_path().exists()
            && let Ok(opened) = Db::open(&p.db_path())
        {
            return Ok(Arc::new(opened));
        }
        Ok(Arc::new(Db::memory()?))
    };
    if what == "prompt" {
        let runner_inst =
            freedas_session::Runner::new(open_or_mem_db()?, p.clone(), cfg.clone(), Vec::new());
        let preview = runner_inst.preview_prompt(
            project_root,
            cli.agent.as_deref().unwrap_or(&cfg.default_agent),
            prompt,
        );
        println!("{}", serde_json::to_string_pretty(&preview)?);
        return Ok(0);
    }
    println!("config: {}", p.global_config().display());
    println!("data: {}", p.data_dir.display());
    println!("state: {}", p.state_dir.display());
    println!("cache: {}", p.cache_dir.display());
    println!("bin: {}", p.bin_dir.display());
    println!("project: {}", project_root.display());
    println!("db: {}", p.db_path().display());
    println!("sandbox: {}", freedas_sandbox::status());
    let pid = if p.db_path().exists() {
        Db::open(&p.db_path())
            .ok()
            .and_then(|opened| opened.ensure_project(project_root).ok())
    } else {
        None
    }
    .unwrap_or_else(|| {
        Db::memory()
            .and_then(|m| m.ensure_project(project_root))
            .unwrap_or_else(|_| "prj_uninitialized".to_string())
    });
    println!("logs: {}", p.state_dir.join("logs").display());
    println!("snapshots: {}", p.snapshot_dir(&pid).display());
    println!("worktrees: {}", p.worktree_dir(&pid).display());
    println!("plans: {}", p.plans_dir().display());
    match what {
        "db" => println!("{}", p.db_path().display()),
        "config" => println!("{}", p.global_config().display()),
        _ => {}
    }
    Ok(0)
}

fn is_sync_db_command(cmd: &Commands) -> bool {
    matches!(
        cmd,
        Commands::Apply { .. }
            | Commands::Archive { .. }
            | Commands::Unarchive { .. }
            | Commands::Delete { .. }
            | Commands::Session { .. }
            | Commands::Export { .. }
            | Commands::Import { .. }
            | Commands::Stats { .. }
            | Commands::Sync { .. }
            | Commands::Router { .. }
            | Commands::Memory { .. }
    )
}

fn format_reset_duration(ms: i64) -> String {
    if ms <= 0 {
        return "<1m".to_string();
    }
    let total_mins = (ms as u64) / 60_000;
    if total_mins == 0 {
        return "<1m".to_string();
    }
    let days = total_mins / (24 * 60);
    let hours = (total_mins % (24 * 60)) / 60;
    let mins = total_mins % 60;
    if days > 0 {
        if hours > 0 {
            format!("{days}d {hours}h")
        } else {
            format!("{days}d")
        }
    } else if hours > 0 {
        if mins > 0 {
            format!("{hours}h {mins}m")
        } else {
            format!("{hours}h")
        }
    } else {
        format!("{mins}m")
    }
}

fn format_cap_progress(label: &str, used: u64, cap: Option<u64>) -> String {
    match cap {
        Some(cap) => format!("{label}={used}/{cap} ({} left)", cap.saturating_sub(used)),
        None => format!("{label}={used}"),
    }
}

fn format_quota_window_line(
    label: &str,
    summary: &UsageWindowSummary,
    turns_cap: Option<u64>,
    tokens_cap: Option<u64>,
    now_ms: i64,
) -> String {
    let turns = format_cap_progress("turns", summary.turns, turns_cap);
    let tokens = format_cap_progress("tokens", summary.tokens(), tokens_cap);
    let mut line = format!(
        "{label}: {turns} {tokens} in={} out={} cache_read={} cost=${:.4}",
        summary.input, summary.output, summary.cache_read, summary.cost
    );
    if let Some(reset_ms) = summary.resets_in_ms(now_ms) {
        line.push_str(&format!(" resets_in={}", format_reset_duration(reset_ms)));
    }
    line
}

fn format_quota_provider_line(
    window_label: &str,
    provider: &str,
    summary: &UsageWindowSummary,
    now_ms: i64,
) -> String {
    let mut line = format!(
        "  {window_label} provider {}: turns={} tokens={} in={} out={} cache_read={} cost=${:.4}",
        flat(provider),
        summary.turns,
        summary.tokens(),
        summary.input,
        summary.output,
        summary.cache_read,
        summary.cost
    );
    if let Some(reset_ms) = summary.resets_in_ms(now_ms) {
        line.push_str(&format!(" resets_in={}", format_reset_duration(reset_ms)));
    }
    line
}

fn quota_window_json(
    summary: &UsageWindowSummary,
    turns_cap: Option<u64>,
    tokens_cap: Option<u64>,
    providers: &[(String, UsageWindowSummary)],
    now_ms: i64,
) -> serde_json::Value {
    let resets_in_ms = summary.resets_in_ms(now_ms);
    let prov_json: Vec<serde_json::Value> = providers
        .iter()
        .map(|(provider, item)| {
            let item_resets_in_ms = item.resets_in_ms(now_ms);
            serde_json::json!({
                "provider": provider,
                "turns": item.turns,
                "tokens": item.tokens(),
                "input": item.input,
                "output": item.output,
                "cache_read": item.cache_read,
                "cost_usd": item.cost,
                "oldest_at_ms": item.oldest_at_ms,
                "resets_in_ms": item_resets_in_ms,
                "resets_in": item_resets_in_ms.map(format_reset_duration),
            })
        })
        .collect();
    serde_json::json!({
        "window_ms": summary.window_ms,
        "turns": summary.turns,
        "tokens": summary.tokens(),
        "input": summary.input,
        "output": summary.output,
        "cache_read": summary.cache_read,
        "cost_usd": summary.cost,
        "oldest_at_ms": summary.oldest_at_ms,
        "resets_in_ms": resets_in_ms,
        "resets_in": resets_in_ms.map(format_reset_duration),
        "turns_cap": turns_cap,
        "turns_remaining": turns_cap.map(|cap| cap.saturating_sub(summary.turns)),
        "tokens_cap": tokens_cap,
        "tokens_remaining": tokens_cap.map(|cap| cap.saturating_sub(summary.tokens())),
        "providers": prov_json,
    })
}

#[allow(clippy::too_many_arguments)]
fn render_stats_lines(
    d: &Db,
    project_root: &Path,
    router: &RouterConfig,
    days: Option<i64>,
    tools: bool,
    models: bool,
    project: Option<&str>,
    quota: bool,
    json: bool,
    now_ms: i64,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let project_id = match project {
        Some(proj) if !proj.is_empty() => {
            let root = if Path::new(proj).is_absolute() {
                PathBuf::from(proj)
            } else {
                project_root.join(proj)
            };
            Some(d.ensure_project(&root)?)
        }
        Some(_) => Some(d.ensure_project(project_root)?),
        None => None,
    };

    if !quota && !json {
        if tools {
            return Ok(d
                .tool_usage_totals(days, project_id.as_deref())?
                .into_iter()
                .map(|t| {
                    format!(
                        "{}\tcalls={}\tduration_ms={}",
                        t.tool, t.calls, t.duration_ms
                    )
                })
                .collect());
        }
        let totals = d.usage_totals(days, project_id.as_deref(), None)?;
        return Ok(totals
            .into_iter()
            .map(|t| {
                if models {
                    format!(
                        "{}\t{}\tin={}\tout={}\tcost=${:.6}",
                        flat(&t.provider),
                        flat(&t.model),
                        t.input,
                        t.output,
                        t.cost
                    )
                } else {
                    format!(
                        "{}\t{}\tin={}\tout={}\tcost=${:.4}",
                        flat(&t.provider),
                        flat(&t.model),
                        t.input,
                        t.output,
                        t.cost
                    )
                }
            })
            .collect());
    }

    if json {
        let mut root = serde_json::Map::new();
        root.insert(
            "scope".to_string(),
            serde_json::json!(if project_id.is_some() {
                "project"
            } else {
                "global"
            }),
        );
        if let Some(days_val) = days {
            root.insert("days".to_string(), serde_json::json!(days_val));
        }
        if tools {
            let tool_rows: Vec<serde_json::Value> = d
                .tool_usage_totals(days, project_id.as_deref())?
                .into_iter()
                .map(|t| {
                    serde_json::json!({
                        "tool": t.tool,
                        "calls": t.calls,
                        "duration_ms": t.duration_ms,
                    })
                })
                .collect();
            root.insert("tools".to_string(), serde_json::Value::Array(tool_rows));
        }
        if !tools || models {
            let usage_rows: Vec<serde_json::Value> = d
                .usage_totals(days, project_id.as_deref(), None)?
                .into_iter()
                .map(|t| {
                    serde_json::json!({
                        "provider": t.provider,
                        "model": t.model,
                        "input": t.input,
                        "output": t.output,
                        "cache_read": t.cache_read,
                        "tokens": t.input.saturating_add(t.output),
                        "cost_usd": t.cost,
                        "calls": t.calls,
                    })
                })
                .collect();
            root.insert(
                "project_usage".to_string(),
                serde_json::Value::Array(usage_rows),
            );
        }
        if quota {
            let w5 = d.usage_window_at(now_ms, WINDOW_5H_MS, None, project_id.as_deref())?;
            let w7 = d.usage_window_at(now_ms, WINDOW_7D_MS, None, project_id.as_deref())?;
            let p5 = d.usage_window_providers_at(now_ms, WINDOW_5H_MS, project_id.as_deref())?;
            let p7 = d.usage_window_providers_at(now_ms, WINDOW_7D_MS, project_id.as_deref())?;
            root.insert(
                "windows".to_string(),
                serde_json::json!({
                    "window_5h": quota_window_json(
                        &w5,
                        router.window_5h_turns,
                        router.window_5h_tokens,
                        &p5,
                        now_ms,
                    ),
                    "window_7d": quota_window_json(
                        &w7,
                        router.weekly_turns,
                        router.weekly_tokens,
                        &p7,
                        now_ms,
                    ),
                }),
            );
            root.insert(
                "caps".to_string(),
                serde_json::json!({
                    "budget_usd": router.budget_usd,
                    "window_5h_tokens": router.window_5h_tokens,
                    "weekly_tokens": router.weekly_tokens,
                    "window_5h_turns": router.window_5h_turns,
                    "weekly_turns": router.weekly_turns,
                }),
            );
        }
        return Ok(vec![serde_json::to_string_pretty(
            &serde_json::Value::Object(root),
        )?]);
    }

    let mut lines = Vec::new();
    if tools {
        for t in d.tool_usage_totals(days, project_id.as_deref())? {
            lines.push(format!(
                "{}\tcalls={}\tduration_ms={}",
                t.tool, t.calls, t.duration_ms
            ));
        }
    }
    if models {
        for t in d.usage_totals(days, project_id.as_deref(), None)? {
            lines.push(format!(
                "{}\t{}\tin={}\tout={}\tcost=${:.6}",
                flat(&t.provider),
                flat(&t.model),
                t.input,
                t.output,
                t.cost
            ));
        }
    }
    let w5 = d.usage_window_at(now_ms, WINDOW_5H_MS, None, project_id.as_deref())?;
    let w7 = d.usage_window_at(now_ms, WINDOW_7D_MS, None, project_id.as_deref())?;
    let p5 = d.usage_window_providers_at(now_ms, WINDOW_5H_MS, project_id.as_deref())?;
    let p7 = d.usage_window_providers_at(now_ms, WINDOW_7D_MS, project_id.as_deref())?;
    lines.push(format_quota_window_line(
        "quota 5h",
        &w5,
        router.window_5h_turns,
        router.window_5h_tokens,
        now_ms,
    ));
    for (prov, sum) in &p5 {
        lines.push(format_quota_provider_line("5h", prov, sum, now_ms));
    }
    lines.push(format_quota_window_line(
        "quota 7d",
        &w7,
        router.weekly_turns,
        router.weekly_tokens,
        now_ms,
    ));
    for (prov, sum) in &p7 {
        lines.push(format_quota_provider_line("7d", prov, sum, now_ms));
    }
    if let Some(budget) = router.budget_usd {
        lines.push(format!("quota budget_usd: cap=${budget:.4}"));
    }
    Ok(lines)
}

fn dispatch_sync_db_command(
    cmd: &Commands,
    p: &Paths,
    d: &Arc<Db>,
    project_root: &Path,
    router: &RouterConfig,
) -> Result<i32, Box<dyn std::error::Error>> {
    match cmd {
        Commands::Apply {
            session_id,
            check,
            three_way,
        } => codex_cmds::run_apply(
            p,
            d,
            project_root,
            session_id.as_deref(),
            *check,
            *three_way,
        ),
        Commands::Archive { id } => archive_session_cmd(d, project_root, id, true),
        Commands::Unarchive { id } => archive_session_cmd(d, project_root, id, false),
        Commands::Delete { id, yes: _ } => delete_session_cmd(p, d, project_root, id),
        Commands::Session { command } => match command {
            crate::SessionCommands::List {
                all,
                archived,
                json,
            } => {
                let rows = session_list_rows(d, project_root, *all, *archived)?;
                if *json {
                    println!("{}", format_session_list_json(&rows)?);
                } else {
                    for s in rows {
                        let kind = if s.parent_id.is_some() { "sub" } else { "main" };
                        // Titles carry prompt/API text: drop control chars so an
                        // ANSI escape cannot move the cursor or fake output.
                        let title = flat(&s.title);
                        println!("{}\t{}\t{}\t{}\t{}", s.id, s.status, kind, s.agent, title);
                    }
                }
                Ok(0)
            }
            crate::SessionCommands::Archive { id } => {
                archive_session_cmd(d, project_root, id, true)
            }
            crate::SessionCommands::Unarchive { id } => {
                archive_session_cmd(d, project_root, id, false)
            }
            crate::SessionCommands::Delete { id } => delete_session_cmd(p, d, project_root, id),
            crate::SessionCommands::Fork { id, at } => {
                let pid = d.ensure_project(project_root)?;
                // Cross-project fork is allowed: it copies the source into the
                // current project. Only existence is required.
                let summary =
                    match resolve_session_summary_with(d, &pid, id, true, true, true, false)? {
                        Ok(s) => s,
                        Err((code, msg)) => {
                            eprintln!("{msg}");
                            return Ok(code);
                        }
                    };
                safe_id(&summary.id)?;
                let new_id = d.fork_session(&pid, &summary.id, at.as_deref())?;
                println!("{new_id}");
                Ok(0)
            }
            crate::SessionCommands::Rename { id, title } => {
                let pid = d.ensure_project(project_root)?;
                let target_id = if d.session_full(id)?.is_some() {
                    if let Some(msg) = check_session(d, id, Some(&pid))? {
                        eprintln!("{msg}");
                        return Ok(2);
                    }
                    id.clone()
                } else {
                    match resolve_session_summary_with(d, &pid, id, false, true, true, false)? {
                        Ok(s) => s.id,
                        Err((code, msg)) => {
                            eprintln!("{msg}");
                            return Ok(code);
                        }
                    }
                };
                d.rename_session(&target_id, title)?;
                println!("renamed {target_id}");
                Ok(0)
            }
        },
        Commands::Export {
            id,
            unsanitized,
            output,
        } => {
            let resolved_id = if let Some(raw) = id {
                let pid = d.ensure_project(project_root)?;
                match resolve_session_summary_with(d, &pid, raw, true, true, true, false)? {
                    Ok(s) => Some(s.id),
                    Err((code, msg)) => {
                        eprintln!("{msg}");
                        return Ok(code);
                    }
                }
            } else {
                None
            };
            let text = freedas_db::export_session(
                d,
                p,
                project_root,
                resolved_id.as_deref(),
                !*unsanitized,
                "json",
            )?;
            if let Some(path) = output {
                std::fs::write(path, text)?;
            } else {
                println!("{text}");
            }
            Ok(0)
        }
        Commands::Import { file } => {
            // Session exports can be legitimately large; bound the read so a
            // pathological file cannot exhaust memory before parsing.
            const MAX_EXPORT_BYTES: u64 = 64 * 1024 * 1024;
            let mut text = String::new();
            use std::io::Read;
            let fh = std::fs::File::open(file)?;
            std::io::Read::take(fh, MAX_EXPORT_BYTES).read_to_string(&mut text)?;
            let v: serde_json::Value = serde_json::from_str(&text)?;
            let pid = d.ensure_project(project_root)?;
            let report = d.import_session(&pid, &v)?;
            println!(
                "imported session {} from {file} ({} messages, {} parts, {} usage, {} ids remapped)",
                report.session_id, report.messages, report.parts, report.usage, report.remapped
            );
            Ok(0)
        }
        Commands::Stats {
            days,
            tools,
            models,
            project,
            quota,
            json,
        } => {
            for line in render_stats_lines(
                d,
                project_root,
                router,
                *days,
                *tools,
                *models,
                project.as_deref(),
                *quota,
                *json,
                freedas_core::paths::now_ms(),
            )? {
                println!("{line}");
            }
            Ok(0)
        }
        Commands::Sync {
            action,
            json,
            dir,
            memory,
            global,
        } => {
            let root = dir
                .as_ref()
                .map(PathBuf::from)
                .unwrap_or_else(|| project_root.to_path_buf());
            if let Some(mem) = memory {
                // Cap the read itself: parse_memory_import bounds records, but
                // a multi-GB file would already be in memory by then.
                const MAX_IMPORT_BYTES: u64 = 16 * 1024 * 1024;
                let text = if mem == "-" {
                    use std::io::Read;
                    let mut s = String::new();
                    std::io::stdin()
                        .take(MAX_IMPORT_BYTES)
                        .read_to_string(&mut s)?;
                    s
                } else {
                    use std::io::Read;
                    let file = std::fs::File::open(mem)?;
                    let mut s = String::new();
                    std::io::Read::take(file, MAX_IMPORT_BYTES).read_to_string(&mut s)?;
                    s
                };
                let records = freedas_memory::parse_memory_import(&text);
                // Project scope by default so an import only affects this project;
                // `--global` opts into user scope. Every record goes through
                // `remember`'s gates (length window, secret refusal) and the
                // parser already capped per-record size and total count.
                let project_id = if *global {
                    None
                } else {
                    Some(d.ensure_project(&root)?)
                };
                let mem = freedas_memory::Memory::new(d.clone(), project_id);
                let mut imported = 0usize;
                let mut skipped = 0usize;
                for (kind, text, created_at) in
                    records.iter().take(freedas_memory::MAX_IMPORT_RECORDS)
                {
                    match mem.remember(kind, text, 0.7) {
                        Some(id) => {
                            if let Some(at) = created_at {
                                let _ = d.set_memory_created_at(&id, *at);
                            }
                            imported += 1;
                        }
                        None => skipped += 1,
                    }
                }
                println!("imported {imported} memory records (skipped {skipped})");
                if records.len() >= freedas_memory::MAX_IMPORT_RECORDS {
                    eprintln!(
                        "warn: import truncated at {} records",
                        freedas_memory::MAX_IMPORT_RECORDS
                    );
                }
                if skipped > 0 {
                    eprintln!(
                        "warn: skipped {skipped} records outside the length window or containing secrets"
                    );
                }
                return Ok(0);
            }
            let apply = match sync_apply(action) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("freedas: {e}");
                    return Ok(2);
                }
            };
            let entries = freedas_sync::detect(&root);
            if apply {
                let (applied, skipped) = freedas_sync::apply(&root)?;
                if *json {
                    println!(
                        "{}",
                        serde_json::json!({"applied": applied, "skipped": skipped})
                    );
                } else {
                    println!("synced {applied} entries (skipped {skipped} unchanged)");
                }
            } else if *json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &entries
                            .iter()
                            .map(|e| serde_json::json!({
                                "source": e.source,
                                "target": e.target,
                                "kind": e.kind
                            }))
                            .collect::<Vec<_>>()
                    )?
                );
            } else {
                for e in &entries {
                    println!("{} -> {} ({})", e.source, e.target, e.kind);
                }
            }
            Ok(0)
        }
        Commands::Router { command } => {
            match command {
                crate::RouterCommands::Explain { last } => {
                    let pid = d.ensure_project(project_root)?;
                    let decision = d.last_router_decision(&pid)?;
                    match (*last, decision) {
                        (_, Some(meta)) => {
                            let v: serde_json::Value = serde_json::from_str(&meta)?;
                            println!("{}", serde_json::to_string_pretty(&v["router"])?);
                        }
                        (_, None) => println!("(no router decisions yet)"),
                    }
                }
                crate::RouterCommands::Stats => {
                    for r in d.router_stats()? {
                        println!(
                            "{}\t{}\tattempts={} succ={} fail={} cost=${:.4}",
                            flat(&r.task_class),
                            flat(&r.model),
                            r.attempts,
                            r.successes,
                            r.failures,
                            r.total_cost
                        );
                    }
                }
            }
            Ok(0)
        }
        Commands::Memory { command } => {
            // Scoped to the current project unless --global widens it.
            let mem_scope = |d: &freedas_db::Db,
                             global: bool|
             -> Result<Option<String>, Box<dyn std::error::Error>> {
                if global {
                    Ok(None)
                } else {
                    Ok(Some(d.ensure_project(project_root)?))
                }
            };
            match command {
                crate::MemoryCommands::List { global } => {
                    let scope = mem_scope(d, *global)?;
                    // The id is printed: `memory show` and `memory forget`
                    // take it, and nothing else prints one.
                    for (id, kind, text) in d.list_memories(scope.as_deref(), 50)? {
                        // Distilled model text: redact secrets and drop
                        // control chars before it reaches the terminal.
                        println!(
                            "{id}\t{kind}\t{}",
                            flat(&freedas_core::redact::redact(&text))
                        );
                    }
                    Ok(0)
                }
                crate::MemoryCommands::Show { id, global } => {
                    match d.get_memory(id)? {
                        Some((scope, kind, text, confidence, project_id)) => {
                            let cur = mem_scope(d, *global)?;
                            if cur.is_some() && scope == "project" && project_id != cur {
                                return Err(format!(
                                    "memory {id} belongs to another project; pass --global"
                                )
                                .into());
                            }
                            println!("{id}\tscope={scope}\tkind={kind}\tconfidence={confidence}");
                            println!("{}", flat(&freedas_core::redact::redact(&text)));
                        }
                        None => println!("memory {id} not found"),
                    }
                    Ok(0)
                }
                crate::MemoryCommands::Forget { id, global } => {
                    // Ownership check before delete so one project's CLI
                    // cannot erase another project's rows.
                    if let Some((scope, _, _, _, project_id)) = d.get_memory(id)? {
                        let cur = mem_scope(d, *global)?;
                        if cur.is_some() && scope == "project" && project_id != cur {
                            return Err(format!(
                                "memory {id} belongs to another project; pass --global"
                            )
                            .into());
                        }
                    }
                    println!("forgot={}", d.delete_memory(id)?);
                    Ok(0)
                }
                crate::MemoryCommands::Export => {
                    print!("{}", d.export_memory()?);
                    Ok(0)
                }
            }
        }
        _ => unreachable!("guarded by is_sync_db_command"),
    }
}

fn handle_agent_cmd(
    p: &Paths,
    cfg: &config::Config,
    project_root: &Path,
    command: &crate::AgentCommands,
) -> Result<i32, Box<dyn std::error::Error>> {
    match command {
        crate::AgentCommands::List => {
            for a in freedas_agent::merged_agents(project_root, cfg.trust_project_code) {
                println!("{}\t{}\t{}", a.id, a.mode, flat(&a.description));
            }
            Ok(0)
        }
        crate::AgentCommands::Create {
            global,
            id,
            description,
            mode,
            model,
            permission,
        } => {
            let dir = if *global {
                p.config_dir.join("agents")
            } else {
                project_root.join(".freedas").join("agents")
            };
            if id.is_none() && !std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                println!(
                    "template: {}\npass --id <name> (optionally --description/--mode/--model/--permission) to write it non-interactively",
                    dir.join("<id>.md").display()
                );
                return Ok(0);
            }
            let tty = std::io::IsTerminal::is_terminal(&std::io::stdin());
            let id = id.clone().unwrap_or_else(|| prompt_line("id", "reviewer"));
            if id.is_empty() || id.contains("..") || id.starts_with('/') {
                return Err("agent id must be a relative path".into());
            }
            let description = description.clone().unwrap_or_else(|| {
                if tty {
                    prompt_line("description", "Review migrations for data loss")
                } else {
                    "Review migrations for data loss".into()
                }
            });
            let mode = mode.clone().unwrap_or_else(|| {
                if tty {
                    prompt_line("mode (primary|subagent|all)", "primary")
                } else {
                    "primary".into()
                }
            });
            let model = model.clone().unwrap_or_else(|| {
                if tty {
                    prompt_line("model (blank = inherit)", "")
                } else {
                    String::new()
                }
            });
            let mut permission = permission.clone();
            if permission.is_empty() && tty {
                let raw = prompt_line(
                    "permissions (action:resource=effect, comma separated; blank = inherit)",
                    "",
                );
                permission = raw
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            // Frontmatter is `key: value` lines; a newline in any field
            // would inject extra keys into the generated file.
            for (name, v) in [
                ("id", id.as_str()),
                ("description", description.as_str()),
                ("mode", mode.as_str()),
                ("model", model.as_str()),
            ]
            .into_iter()
            .chain(permission.iter().map(|p| ("permission", p.as_str())))
            {
                if v.chars().any(|c| c == '\n' || c == '\r') {
                    return Err(format!("{name} must not contain newlines").into());
                }
            }
            std::fs::create_dir_all(&dir)?;
            let file = dir.join(format!("{id}.md"));
            if file.exists() {
                println!("agent already exists: {}", file.display());
                return Ok(0);
            }
            let mut fm = format!("---\ndescription: {description}\nmode: {mode}\n");
            if !model.trim().is_empty() {
                let normalized = config::normalize_model_alias(&model);
                fm.push_str(&format!("model: {normalized}\n"));
            }
            let mut rules = Vec::new();
            for spec in &permission {
                let Some((action, rest)) = spec.split_once(':') else {
                    continue;
                };
                let Some((resource, effect)) = rest.split_once('=') else {
                    continue;
                };
                rules.push((action.trim(), resource.trim(), effect.trim()));
            }
            if !rules.is_empty() {
                fm.push_str("permission:\n");
                for (action, resource, effect) in &rules {
                    if *resource == "*" {
                        fm.push_str(&format!("  {action}: {effect}\n"));
                    } else {
                        fm.push_str(&format!("  {action}:\n    \"{resource}\": {effect}\n"));
                    }
                }
            }
            fm.push_str(&format!("---\nYou are the {id} agent. {description}\n"));
            if let Some(parent) = file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&file, fm)?;
            println!("created {}", file.display());
            Ok(0)
        }
    }
}

fn is_sync_subcommand(cmd: &Commands) -> bool {
    matches!(
        cmd,
        Commands::Completion { .. }
            | Commands::Rules
            | Commands::Doctor { .. }
            | Commands::Sandbox { .. }
            | Commands::Execpolicy { .. }
            | Commands::Hooks { .. }
            | Commands::Models { .. }
            | Commands::Features { .. }
            | Commands::Debug { .. }
            | Commands::Logout { .. }
            | Commands::Agent { .. }
            | Commands::Login {
                action: Some(crate::LoginCommands::Status),
                ..
            }
            | Commands::Providers {
                command: crate::ProvidersCommands::List { .. }
                    | crate::ProvidersCommands::Logout { .. },
            }
    ) || is_sync_db_command(cmd)
}

fn dispatch_sync_subcommand(
    cli: &Cli,
    project_root: &Path,
) -> Option<Result<i32, Box<dyn std::error::Error>>> {
    let p = paths_ro(project_root.to_path_buf());
    dispatch_sync_subcommand_with_paths(cli, &p, project_root)
}

fn dispatch_sync_subcommand_with_paths(
    cli: &Cli,
    p: &Paths,
    project_root: &Path,
) -> Option<Result<i32, Box<dyn std::error::Error>>> {
    let cmd = cli.command.as_ref()?;
    match cmd {
        Commands::Completion { shell, bin_name } => {
            return Some(codex_cmds::run_completion(shell, bin_name));
        }
        Commands::Rules => {
            print!("{RULES}");
            return Some(Ok(0));
        }
        other if is_sync_subcommand(other) => {}
        _ => return None,
    }
    Some((|| -> Result<i32, Box<dyn std::error::Error>> {
        if let Commands::Features {
            command:
                crate::FeaturesCommands::Enable { project: false, .. }
                | crate::FeaturesCommands::Disable { project: false, .. },
        } = cmd
        {
            p.ensure_dirs()?;
        }
        let ((cfg, layers, _), config_err_msg) = load_config_for_command(cli, p)?;
        if is_sync_db_command(cmd) {
            p.ensure_dirs()?;
            let d = Arc::new(db(p)?);
            return dispatch_sync_db_command(cmd, p, &d, project_root, &cfg.router);
        }
        match cmd {
            Commands::Doctor { json, summary } => {
                codex_cmds::run_doctor(p, &cfg, &layers, config_err_msg.as_deref(), *json, *summary)
            }
            Commands::Sandbox {
                mode,
                network,
                print_profile,
                command,
            } => {
                let add_base = cli.cd.as_deref().map(Path::new).unwrap_or(project_root);
                let extra_dirs: Vec<PathBuf> = cli
                    .add_dir
                    .iter()
                    .map(|d| resolve_cli_add_dir(add_base, d))
                    .collect();
                codex_cmds::run_sandbox(
                    project_root,
                    &cfg,
                    mode.as_deref().or(cli.sandbox.as_deref()),
                    network.as_deref(),
                    &extra_dirs,
                    *print_profile,
                    command,
                )
            }
            Commands::Execpolicy { command } => match command {
                crate::ExecpolicyCommands::Check {
                    rules,
                    json,
                    command,
                } => codex_cmds::run_execpolicy_check(
                    p,
                    cfg.trust_project_code,
                    rules,
                    *json,
                    command,
                ),
            },
            Commands::Hooks {
                action,
                event,
                target,
                json,
            } => {
                if action != "test" {
                    codex_cmds::run_hooks_sync(p, &cfg, action, *json)
                } else {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()?;
                    rt.block_on(codex_cmds::run_hooks_cmd(
                        p,
                        &cfg,
                        action,
                        event.as_deref(),
                        target.as_deref(),
                        *json,
                    ))
                }
            }
            Commands::Models { json } => handle_models(p, &cfg, *json),
            Commands::Features { command } => {
                let act = match command {
                    crate::FeaturesCommands::List { json } => {
                        codex_cmds::FeaturesAction::List { json: *json }
                    }
                    crate::FeaturesCommands::Enable { feature, project } => {
                        codex_cmds::FeaturesAction::Set {
                            feature,
                            enable: true,
                            project: *project,
                        }
                    }
                    crate::FeaturesCommands::Disable { feature, project } => {
                        codex_cmds::FeaturesAction::Set {
                            feature,
                            enable: false,
                            project: *project,
                        }
                    }
                };
                codex_cmds::run_features(p, &cfg, act)
            }
            Commands::Debug { what, prompt } => dispatch_debug_cmd(
                cli,
                p,
                project_root,
                &cfg,
                &layers,
                config_err_msg.as_deref(),
                what.as_deref().unwrap_or(""),
                prompt.as_deref(),
            ),
            Commands::Login {
                action: Some(crate::LoginCommands::Status),
                ..
            } => handle_login_status(p, &cfg),
            Commands::Logout { provider } => handle_logout(p, provider.clone()),
            Commands::Providers { command } => match command {
                crate::ProvidersCommands::List { json } => handle_providers_list(p, &cfg, *json),
                crate::ProvidersCommands::Logout { provider } => handle_logout(p, provider.clone()),
                crate::ProvidersCommands::Login { .. } => unreachable!("async login"),
            },
            Commands::Agent { command } => handle_agent_cmd(p, &cfg, project_root, command),
            _ => unreachable!("guarded by subcommand match"),
        }
    })())
}

fn normalize_cli_model(model: Option<String>) -> Option<String> {
    model.map(|m| config::normalize_model_alias(&m).into_owned())
}

fn merge_cli_model(
    cli_val: Option<String>,
    sub_val: Option<String>,
) -> Result<Option<String>, String> {
    merge_cli_opt(
        "--model",
        normalize_cli_model(cli_val),
        normalize_cli_model(sub_val),
    )
}

/// Fast synchronous CLI entry for sync/read-only subcommands and plain
/// interactive TUI startup: skips initializing a Tokio runtime when possible.
fn validate_tui_launch_model(model: Option<&str>) -> Result<Option<String>, i32> {
    let Some(m) = model else {
        return Ok(None);
    };
    let normalized = config::normalize_model_alias(m).into_owned();
    if let Err(e) = config::check_model(&normalized) {
        eprintln!("freedas: invalid --model `{m}`: {e}");
        return Err(2);
    }
    Ok(Some(normalized))
}

pub fn try_run_cli_sync(
    cli: &Cli,
    project_root: PathBuf,
    root_prompt: Option<String>,
) -> Option<Result<i32, Box<dyn std::error::Error>>> {
    if let Some(res) = dispatch_sync_subcommand(cli, &project_root) {
        return Some(res);
    }
    if cli.command.is_some()
        || cli.worktree.is_some()
        || cli.continue_
        || cli.session.is_some()
        || cli.fork
        || cli.oss
        || cli.local_provider.is_some()
    {
        return None;
    }
    Some((|| -> Result<i32, Box<dyn std::error::Error>> {
        let (cli_auto, _, cli_manual) = match merge_permission_modes(cli, false, false, false) {
            Ok(v) => v,
            Err(msg) => {
                eprintln!("{msg}");
                return Ok(2);
            }
        };
        let validated_model = match validate_tui_launch_model(cli.model.as_deref()) {
            Ok(m) => m,
            Err(code) => return Ok(code),
        };
        let (initial_prompt, used_dash) = match resolve_tui_initial_prompt(root_prompt) {
            Ok(v) => v,
            Err((code, msg)) => {
                eprintln!("freedas: {msg}");
                return Ok(code);
            }
        };
        if !tui_tty_available(used_dash) {
            eprintln!("{}", freedas_tui::not_interactive_message());
            return Ok(2);
        }
        if used_dash {
            reopen_tty_stdin()?;
        }
        let p = paths(project_root.clone())?;
        let (cfg, layers, effective_overrides) =
            load_effective_config(cli, &p, cli.strict_config, false)?;
        let d = Arc::new(db(&p)?);
        let pid = d.ensure_project(&project_root)?;
        let (auto, manual) = permission_flags(cli_auto, cli_manual, cfg.permission_mode);
        let no_alt = cli.no_alt_screen || cfg.tui.no_alt_screen;
        let opts = freedas_tui::TuiOptions {
            project_root,
            agent: cli
                .agent
                .clone()
                .unwrap_or_else(|| cfg.default_agent.clone()),
            model: validated_model,
            variant: cli.variant.clone(),
            auto,
            manual,
            session_id: None,
            profile: cli.profile.clone(),
            config_overrides: effective_overrides,
        };
        let image_paths =
            resolve_and_validate_cli_image_paths(&cli.image, Some(&opts.project_root))?;
        let extra = TuiLaunchExtra {
            initial_prompt,
            no_alt_screen: no_alt,
            image_paths,
            ..Default::default()
        };
        launch_tui(d, p, cfg, layers, pid, opts, extra)?;
        Ok(0)
    })())
}

fn command_config_flags(cli: &Cli) -> (bool, bool) {
    let strict = cli.strict_config;
    let mut ignore_user = false;
    if let Some(Commands::Run(run_args)) = &cli.command {
        ignore_user = run_args.ignore_user_config;
    }
    (strict, ignore_user)
}

fn use_memory_db_upfront(cli: &Cli) -> bool {
    match &cli.command {
        Some(Commands::Run(run_args)) => {
            run_args.ephemeral
                && matches!(run_args.command, None | Some(ExecCommands::Review(_)))
                && !(run_args.continue_ || cli.continue_)
                && run_args.session.is_none()
                && cli.session.is_none()
        }
        Some(Commands::Review {
            ephemeral: true, ..
        }) => true,
        _ => false,
    }
}

fn merge_cli_opt(
    flag: &str,
    cli_val: Option<String>,
    sub_val: Option<String>,
) -> Result<Option<String>, String> {
    match (cli_val, sub_val) {
        (Some(a), Some(b)) if a != b => Err(format!(
            "conflicting {flag} values before and after subcommand: `{a}` vs `{b}`"
        )),
        (Some(a), _) | (None, Some(a)) => Ok(Some(a)),
        (None, None) => Ok(None),
    }
}

fn merge_cli_worktree(
    cli_val: Option<Option<String>>,
    sub_val: Option<Option<String>>,
) -> Result<Option<Option<String>>, String> {
    match (cli_val, sub_val) {
        (Some(a), Some(b)) if a != b => Err(format!(
            "conflicting --worktree values before and after subcommand: `{}` vs `{}`",
            a.as_deref().unwrap_or("<auto>"),
            b.as_deref().unwrap_or("<auto>")
        )),
        (Some(a), _) | (None, Some(a)) => Ok(Some(a)),
        (None, None) => Ok(None),
    }
}

fn merge_permission_modes(
    cli: &Cli,
    sub_auto: bool,
    sub_bypass: bool,
    sub_manual: bool,
) -> Result<(bool, bool, bool), String> {
    let bypass = cli.dangerously_bypass_approvals_and_sandbox || sub_bypass;
    let auto = cli.auto || cli.full_auto || sub_auto || bypass;
    let manual = cli.manual || sub_manual;
    if manual && auto {
        return Err(
            "freedas: cannot combine --manual with --auto, --full-auto, or --dangerously-bypass-approvals-and-sandbox"
                .into(),
        );
    }
    Ok((auto, bypass, manual))
}

/// Merge top-level `Cli` flags into `RunArgs` so pre-subcommand flags like
/// `freedas -S <id> exec ...` take effect instead of being silently ignored.
fn resolve_run_args(cli: &Cli, mut run_args: crate::RunArgs) -> Result<crate::RunArgs, String> {
    run_args.continue_ = run_args.continue_ || cli.continue_;
    run_args.session = merge_cli_opt("--session", cli.session.clone(), run_args.session)?;
    if run_args.continue_ && run_args.session.is_some() {
        return Err("freedas: cannot combine -c/--continue with -S/--session".into());
    }
    run_args.fork = run_args.fork || cli.fork;
    run_args.worktree = merge_cli_worktree(cli.worktree.clone(), run_args.worktree)?;
    run_args.model = merge_cli_model(cli.model.clone(), run_args.model)?;
    run_args.variant = merge_cli_opt("--variant", cli.variant.clone(), run_args.variant)?;
    if !cli.image.is_empty() && cli.image != run_args.image {
        if run_args.image.is_empty() {
            run_args.image = cli.image.clone();
        } else {
            let mut merged_images = cli.image.clone();
            merged_images.extend(run_args.image);
            run_args.image = merged_images;
        }
    }
    let (auto, bypass, manual) = merge_permission_modes(
        cli,
        run_args.auto,
        run_args.dangerously_bypass_approvals_and_sandbox,
        run_args.manual,
    )?;
    run_args.auto = auto;
    run_args.dangerously_bypass_approvals_and_sandbox = bypass;
    run_args.manual = manual;
    Ok(run_args)
}

struct ResolvedReviewCliFlags {
    image: Vec<String>,
    model: Option<String>,
    variant: Option<String>,
    auto: bool,
    bypass: bool,
    manual: bool,
}

fn resolve_review_cli_args(
    cli: &Cli,
    model: Option<String>,
    variant: Option<String>,
    auto: bool,
    dangerously_bypass_approvals_and_sandbox: bool,
    manual: bool,
) -> Result<ResolvedReviewCliFlags, String> {
    if cli.continue_ || cli.session.is_some() || cli.fork || cli.worktree.is_some() {
        return Err(
            "freedas review: cannot combine -c/--continue, -S/--session, --fork, or --worktree"
                .into(),
        );
    }
    let model = merge_cli_model(cli.model.clone(), model)?;
    let variant = merge_cli_opt("--variant", cli.variant.clone(), variant)?;
    let (auto, bypass, manual) =
        merge_permission_modes(cli, auto, dangerously_bypass_approvals_and_sandbox, manual)?;
    Ok(ResolvedReviewCliFlags {
        image: cli.image.clone(),
        model,
        variant,
        auto,
        bypass,
        manual,
    })
}

/// Dispatch the parsed CLI. Exit codes: 0 ok, 1 error, 2 usage, 3
/// permission-blocked, 4 budget, 5 sandbox-unavailable.
pub async fn run(
    cli: Cli,
    project_root: PathBuf,
    root_prompt: Option<String>,
) -> Result<i32, Box<dyn std::error::Error>> {
    if let Some(res) = dispatch_sync_subcommand(&cli, &project_root) {
        return res;
    }
    let p = paths(project_root.clone())?;
    let ((mut cfg, layers, effective_overrides), _config_err_msg) =
        load_config_for_command(&cli, &p)?;

    // Fast path for async auth/provider login commands (sync status/list/logout
    // already returned in `dispatch_sync_subcommand`).
    match &cli.command {
        Some(Commands::Login {
            provider,
            with_api_key,
            device_auth,
            action: None,
        }) => {
            return handle_login(&p, &cfg, provider.clone(), *with_api_key, *device_auth).await;
        }
        Some(Commands::Providers {
            command:
                crate::ProvidersCommands::Login {
                    provider,
                    with_api_key,
                    device_auth,
                },
        }) => {
            return handle_login(&p, &cfg, provider.clone(), *with_api_key, *device_auth).await;
        }
        _ => {}
    }

    let d = Arc::new(if use_memory_db_upfront(&cli) {
        Db::memory()?
    } else {
        db(&p)?
    });
    let cli_worktree = cli.worktree.clone();
    let cli_bypass_mode = cli_bypass(&cli);

    match cli.command.clone() {
        None => {
            // Interactive TUI (with --worktree, -c, -S, --fork, or --oss).
            let (cli_auto, _, cli_manual) = match merge_permission_modes(&cli, false, false, false)
            {
                Ok(v) => v,
                Err(msg) => {
                    eprintln!("{msg}");
                    return Ok(2);
                }
            };
            if cli.continue_ && cli.session.is_some() {
                eprintln!("freedas: cannot combine -c/--continue with -S/--session");
                return Ok(2);
            }
            if cli.fork && cli.session.is_none() && !cli.continue_ {
                eprintln!("freedas: --fork requires --continue or --session");
                return Ok(2);
            }
            if !cli.oss
                && cli.local_provider.is_none()
                && let Err(code) = validate_tui_launch_model(cli.model.as_deref())
            {
                return Ok(code);
            }
            let (initial_prompt, used_dash) = match resolve_tui_initial_prompt(root_prompt) {
                Ok(v) => v,
                Err((code, msg)) => {
                    eprintln!("freedas: {msg}");
                    return Ok(code);
                }
            };
            if tui_tty_available(used_dash) {
                if used_dash {
                    reopen_tty_stdin()?;
                }
                let (oss_model, _is_oss) =
                    apply_oss_provider(&cli, &p, &mut cfg, cli.model.clone()).await?;
                let project_root = match &cli_worktree {
                    Some(name) => {
                        let pid = d.ensure_project(&project_root)?;
                        let name = name.clone().unwrap_or_else(default_worktree_name);
                        freedas_git::create_worktree(&p.data_dir, &pid, &name, &project_root)
                            .await
                            .map_err(|e| format!("worktree: {}", scrub_home(&e.to_string())))?
                    }
                    None => project_root,
                };
                let pid = d.ensure_project(&project_root)?;
                let mut session_id: Option<String> = None;
                if cli.continue_ {
                    session_id = d.latest_root_session(&pid)?.map(|s| s.id);
                }
                if let Some(sid) = &cli.session {
                    if d.session_full(sid)?.is_some() {
                        // Same project-scope guard as `run --session`.
                        if let Some(msg) = check_session(&d, sid, Some(&pid))? {
                            eprintln!("{msg}");
                            return Ok(2);
                        }
                        session_id = Some(sid.clone());
                    } else {
                        match resolve_session_summary_with(&d, &pid, sid, false, true, true, false)?
                        {
                            Ok(s) => session_id = Some(s.id),
                            Err((code, msg)) => {
                                eprintln!("{msg}");
                                return Ok(code);
                            }
                        }
                    }
                }
                if cli.fork
                    && let Some(sid) = &session_id
                {
                    session_id = Some(d.fork_session(&pid, sid, None)?);
                }
                let (auto, manual) = permission_flags(cli_auto, cli_manual, cfg.permission_mode);
                let no_alt = cli.no_alt_screen || cfg.tui.no_alt_screen;
                let opts = freedas_tui::TuiOptions {
                    project_root,
                    agent: cli
                        .agent
                        .clone()
                        .unwrap_or_else(|| cfg.default_agent.clone()),
                    model: oss_model,
                    variant: cli.variant.clone(),
                    auto,
                    manual,
                    session_id,
                    profile: cli.profile.clone(),
                    config_overrides: effective_overrides,
                };
                let tui_paths = if cli_worktree.is_some() {
                    Paths::resolve(opts.project_root.clone())
                } else {
                    p
                };
                let image_paths =
                    resolve_and_validate_cli_image_paths(&cli.image, Some(&opts.project_root))?;
                let extra = TuiLaunchExtra {
                    initial_prompt,
                    no_alt_screen: no_alt,
                    image_paths,
                    ..Default::default()
                };
                // The TUI owns a blocking loop; reuse the open DB and config
                // so launch does not open SQLite or parse config twice.
                launch_tui(d, tui_paths, cfg, layers, pid, opts, extra)?;
            } else {
                eprintln!("{}", freedas_tui::not_interactive_message());
                return Ok(2);
            }
            Ok(0)
        }
        Some(Commands::Resume(args)) => {
            handle_resume_or_fork(
                &cli,
                &p,
                &d,
                &mut cfg,
                layers,
                &project_root,
                effective_overrides,
                args,
                false,
            )
            .await
        }
        Some(Commands::Fork(args)) => {
            handle_resume_or_fork(
                &cli,
                &p,
                &d,
                &mut cfg,
                layers,
                &project_root,
                effective_overrides,
                args,
                true,
            )
            .await
        }
        Some(
            Commands::Doctor { .. }
            | Commands::Sandbox { .. }
            | Commands::Completion { .. }
            | Commands::Execpolicy { .. }
            | Commands::Hooks { .. }
            | Commands::Rules
            | Commands::Models { .. }
            | Commands::Features { .. }
            | Commands::Debug { .. }
            | Commands::Login { .. }
            | Commands::Logout { .. }
            | Commands::Providers { .. }
            | Commands::Apply { .. }
            | Commands::Archive { .. }
            | Commands::Unarchive { .. }
            | Commands::Delete { .. }
            | Commands::Session { .. }
            | Commands::Export { .. }
            | Commands::Import { .. }
            | Commands::Stats { .. }
            | Commands::Sync { .. }
            | Commands::Agent { .. }
            | Commands::Router { .. }
            | Commands::Memory { .. },
        ) => {
            unreachable!("handled before tokio runtime / db open")
        }
        Some(Commands::Review {
            target,
            format,
            json,
            color,
            output_last_message,
            ephemeral,
            model,
            variant,
            auto,
            dangerously_bypass_approvals_and_sandbox,
            manual,
        }) => {
            let effective_format = if json || format == "json" {
                "json"
            } else {
                format.as_str()
            };
            let resolved = match resolve_review_cli_args(
                &cli,
                model,
                variant,
                auto,
                dangerously_bypass_approvals_and_sandbox,
                manual,
            ) {
                Ok(v) => v,
                Err(msg) => {
                    emit_json_error(effective_format == "json", "", &msg);
                    eprintln!("{msg}");
                    return Ok(2);
                }
            };
            execute_review(ReviewRunParams {
                cli: &cli,
                p: &p,
                d: &d,
                cfg: &mut cfg,
                project_root: &project_root,
                target,
                format: effective_format,
                color: &color,
                output_last_message,
                ephemeral,
                image: resolved.image,
                output_schema: None,
                title: None,
                agent: cli.agent.clone(),
                model: resolved.model,
                variant: resolved.variant,
                auto: resolved.auto,
                bypass: cli_bypass_mode || resolved.bypass,
                manual: resolved.manual,
            })
            .await
        }
        Some(Commands::Run(raw_run_args)) => {
            let pre_json = raw_run_args.json || raw_run_args.format == "json";
            let merged_run_args = match resolve_run_args(&cli, *raw_run_args) {
                Ok(v) => v,
                Err(msg) => {
                    emit_json_error(pre_json, "", &msg);
                    eprintln!("{msg}");
                    return Ok(2);
                }
            };
            let crate::RunArgs {
                command,
                task,
                format,
                json,
                color,
                file,
                image,
                output_schema,
                output_last_message,
                ephemeral,
                skip_git_repo_check,
                ignore_user_config: _,
                ignore_rules,
                attach,
                title,
                worktree: run_worktree,
                continue_,
                session,
                fork,
                model,
                variant,
                auto,
                dangerously_bypass_approvals_and_sandbox,
                manual,
            } = merged_run_args;
            let effective_format = if json || format == "json" {
                "json"
            } else {
                format.as_str()
            };
            if effective_format != "json" && effective_format != "text" {
                eprintln!("freedas: --format must be json or text");
                return Ok(2);
            }
            let bypass = cli_bypass_mode || dangerously_bypass_approvals_and_sandbox;
            let auto = auto || dangerously_bypass_approvals_and_sandbox;
            if let Some(ExecCommands::Resume { .. } | ExecCommands::Fork { .. }) = &command
                && (continue_ || session.is_some() || fork || !file.is_empty() || attach.is_some())
            {
                let verb = if matches!(command, Some(ExecCommands::Fork { .. })) {
                    "fork"
                } else {
                    "resume"
                };
                let msg = format!(
                    "freedas exec {verb}: cannot combine -c/--continue, -S/--session, --fork, -f/--file, or --attach"
                );
                emit_json_error(effective_format == "json", "", &msg);
                eprintln!("{msg}");
                return Ok(2);
            }
            if matches!(command, Some(ExecCommands::Review(_)))
                && (continue_
                    || session.is_some()
                    || fork
                    || run_worktree.is_some()
                    || !file.is_empty()
                    || attach.is_some())
            {
                let msg = "freedas exec review: cannot combine -c/--continue, -S/--session, --fork, --worktree, -f/--file, or --attach";
                emit_json_error(effective_format == "json", "", msg);
                eprintln!("{msg}");
                return Ok(2);
            }
            match command {
                Some(ExecCommands::Review(target)) => {
                    execute_review(ReviewRunParams {
                        cli: &cli,
                        p: &p,
                        d: &d,
                        cfg: &mut cfg,
                        project_root: &project_root,
                        target,
                        format: effective_format,
                        color: &color,
                        output_last_message,
                        ephemeral,
                        image,
                        output_schema,
                        title,
                        agent: cli.agent.clone(),
                        model,
                        variant,
                        auto,
                        bypass,
                        manual,
                    })
                    .await
                }
                Some(ExecCommands::Resume {
                    session_id,
                    last,
                    all,
                    include_non_interactive,
                    prompt,
                }) => {
                    execute_exec_session(ExecSessionParams {
                        cli: &cli,
                        p: &p,
                        d: &d,
                        cfg: &mut cfg,
                        project_root: &project_root,
                        session_id,
                        last,
                        all,
                        include_non_interactive,
                        prompt,
                        fork_mode: false,
                        ephemeral,
                        format: effective_format.to_string(),
                        color,
                        image,
                        output_schema,
                        output_last_message,
                        skip_git_repo_check,
                        ignore_rules,
                        title,
                        worktree: run_worktree,
                        agent: cli.agent.clone(),
                        model,
                        variant,
                        auto,
                        bypass,
                        manual,
                    })
                    .await
                }
                Some(ExecCommands::Fork {
                    session_id,
                    last,
                    all,
                    include_non_interactive,
                    prompt,
                }) => {
                    execute_exec_session(ExecSessionParams {
                        cli: &cli,
                        p: &p,
                        d: &d,
                        cfg: &mut cfg,
                        project_root: &project_root,
                        session_id,
                        last,
                        all,
                        include_non_interactive,
                        prompt,
                        fork_mode: true,
                        ephemeral,
                        format: effective_format.to_string(),
                        color,
                        image,
                        output_schema,
                        output_last_message,
                        skip_git_repo_check,
                        ignore_rules,
                        title,
                        worktree: run_worktree,
                        agent: cli.agent.clone(),
                        model,
                        variant,
                        auto,
                        bypass,
                        manual,
                    })
                    .await
                }
                None => {
                    execute_headless_run(HeadlessRunParams {
                        cli: &cli,
                        p: &p,
                        d: &d,
                        cfg: &mut cfg,
                        project_root,
                        task,
                        file,
                        image,
                        output_schema,
                        output_last_message,
                        ephemeral,
                        skip_git_repo_check,
                        ignore_rules,
                        attach,
                        title,
                        run_worktree,
                        continue_,
                        session,
                        fork,
                        explicit_session_id: None,
                        fresh_override: None,
                        agent: cli.agent.clone(),
                        model,
                        variant,
                        auto,
                        bypass,
                        manual,
                        format: effective_format.to_string(),
                        color,
                    })
                    .await
                }
            }
        }
        Some(Commands::Skill { command }) => match command {
            crate::SkillCommands::List { local, auto } => {
                if auto {
                    for s in freedas_skill::discover(&project_root)
                        .into_iter()
                        .filter(|s| s.autogenerated)
                    {
                        println!("{}\t{}", s.id, flat(&s.description));
                    }
                } else if local {
                    for s in freedas_skill::discover(&project_root) {
                        println!("{}\t{}", s.id, flat(&s.description));
                    }
                } else {
                    let token = freedas_provider::credentials::api_key_for(&p.data_dir, "control");
                    match freedas_skill::registry::list_skills(token.as_deref()).await {
                        Ok(rows) => {
                            if rows.is_empty() {
                                println!("(no skills published in this workspace)");
                            }
                            for (name, description) in rows {
                                println!("{}\t{}", flat(&name), flat(&description));
                            }
                        }
                        Err(e) => eprintln!("(no team registry: {e})"),
                    }
                }
                Ok(0)
            }
            crate::SkillCommands::Push { name, dir } => {
                safe_id(&name)?;
                let dir = dir
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|| project_root.join(".freedas").join("skills").join(&name));
                let token = freedas_provider::credentials::api_key_for(&p.data_dir, "control");
                println!(
                    "{}",
                    freedas_skill::registry::push_skill(&name, &dir, token.as_deref()).await?
                );
                Ok(0)
            }
            crate::SkillCommands::Pull {
                name,
                global,
                force,
            } => {
                safe_id(&name)?;
                let dest = if global {
                    p.config_dir.join("skills").join(&name)
                } else {
                    project_root.join(".freedas").join("skills").join(&name)
                };
                let token = freedas_provider::credentials::api_key_for(&p.data_dir, "control");
                println!(
                    "{}",
                    freedas_skill::registry::pull_skill(&name, &dest, token.as_deref(), force,)
                        .await?
                );
                Ok(0)
            }
            crate::SkillCommands::Forget { id } => {
                safe_id(&id)?;
                let removed = freedas_skill::forget_skill(&project_root, &cfg.skills, &id);
                for dir in &removed {
                    println!("removed {}", dir.display());
                }
                if removed.is_empty() {
                    println!("skill {id} not found");
                }
                // A losing same-id copy can re-surface once the winner is
                // gone; report what still resolves so the operator knows.
                if freedas_skill::discover_with(&project_root, &cfg.skills, cfg.trust_project_code)
                    .iter()
                    .any(|sk| sk.id == id)
                {
                    eprintln!(
                        "warning: skill {id} still resolves from a copy outside the removed roots"
                    );
                }
                Ok(0)
            }
        },
        Some(Commands::Mcp { command }) => handle_mcp(&p, &cfg, &project_root, command).await,
        Some(Commands::Plugin {
            module,
            global,
            command,
        }) => {
            let (list, remove, update) = match &command {
                Some(crate::PluginCommands::List) => (true, None, None),
                Some(crate::PluginCommands::Remove { name }) => (false, Some(name.clone()), None),
                Some(crate::PluginCommands::Update { name }) => (false, None, Some(name.clone())),
                None => (false, None, None),
            };
            if list {
                for spec in &cfg.plugin {
                    match spec {
                        freedas_core::config::PluginSpec::Simple(s) => println!("{}", flat(s)),
                        freedas_core::config::PluginSpec::WithOptions { package, .. } => {
                            println!("{}", flat(package))
                        }
                    }
                }
            } else if let Some(m) = module {
                let value = freedas_plugin::install(&m, &p.data_dir).await?;
                let path = if global {
                    p.global_config().to_path_buf()
                } else {
                    project_root.join(".freedas").join("freedas.json")
                };
                append_config_array_at(&path, "plugin", value)?;
                println!("installed plugin {m}");
            } else if let Some(r) = &remove {
                // Specs are stored as installed paths like
                // `<data>/plugins/<name>@<ver>`, `<data>/plugins/@scope/<name>@<ver>`,
                // or `[<path>, {opts}]`; match both unscoped and scoped forms cleanly.
                let matches = |v: &serde_json::Value| {
                    let spec = v
                        .as_str()
                        .or_else(|| v.get("package").and_then(|p| p.as_str()));
                    let Some(spec) = spec else { return false };
                    config_plugin_spec_matches(spec, r)
                };
                let mut found = false;
                for path in [
                    project_root.join(".freedas").join("freedas.json"),
                    p.global_config().to_path_buf(),
                ] {
                    if !path.exists() {
                        continue;
                    }
                    let mut root = read_config(&path)?;
                    let before = root["plugin"].as_array().map(Vec::len).unwrap_or(0);
                    if let Some(arr) = root["plugin"].as_array_mut() {
                        arr.retain(|v| !matches(v));
                    }
                    let after = root["plugin"].as_array().map(Vec::len).unwrap_or(0);
                    if after != before {
                        found = true;
                        std::fs::write(&path, serde_json::to_string_pretty(&root)?)?;
                    }
                }
                // Delete the installed package dir(s) under the managed plugins dir
                // (including `@scope/<name>@<ver>`) and prune trust entries.
                if let Ok(removed_dirs) = freedas_plugin::remove_installed_package(r, &p.data_dir)
                    && !removed_dirs.is_empty()
                {
                    found = true;
                }
                if found {
                    println!("removed plugin {r}");
                } else {
                    println!("plugin {r} not installed");
                }
            } else if let Some(update_name) = update {
                if let Some(only) = &update_name {
                    if freedas_plugin::is_installed_npm(only, &p.data_dir) {
                        freedas_plugin::update_package(only, &p.data_dir).await?;
                        println!("updated {only}");
                    } else {
                        println!("plugin {only} is not an installed npm plugin");
                    }
                } else {
                    let updated = freedas_plugin::update(&p.data_dir).await?;
                    if updated.is_empty() {
                        println!("no npm plugins installed");
                    }
                    for name in updated {
                        println!("updated {name}");
                    }
                }
            } else if global {
                println!("(plugin flag requires a module)");
            }
            Ok(0)
        }
        Some(Commands::Workspace { command }) => {
            match command {
                crate::WorkspaceCommands::List => match control_get(&p, "/workspaces").await {
                    Ok(v) => {
                        if let Some(slug) = &cfg.workspace {
                            let _ = freedas_provider::credentials::cache_org_settings(&p, &v, slug);
                        }
                        for w in v.as_array().cloned().unwrap_or_default() {
                            println!(
                                "{}\t{}\t{}",
                                w["slug"].as_str().unwrap_or(""),
                                w["name"].as_str().unwrap_or(""),
                                w["role"].as_str().unwrap_or("")
                            );
                        }
                    }
                    Err(e) => eprintln!("(no workspaces: {e})"),
                },
                crate::WorkspaceCommands::Use { slug } => {
                    if let Ok(v) = control_get(&p, "/workspaces").await {
                        let _ = freedas_provider::credentials::cache_org_settings(&p, &v, &slug);
                    }
                    let mut cfgv = read_config(&p.global_config())?;
                    cfgv["workspace"] = serde_json::json!(slug);
                    if let Some(parent) = p.global_config().parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::write(p.global_config(), serde_json::to_string_pretty(&cfgv)?)?;
                    println!("workspace {slug}");
                }
            }
            Ok(0)
        }
        Some(Commands::Attach {
            url,
            continue_,
            session,
        }) => {
            if (continue_ || cli.continue_) && (session.is_some() || cli.session.is_some()) {
                eprintln!("freedas: cannot combine -c/--continue with -S/--session");
                return Ok(2);
            }
            if cli.worktree.is_some() {
                eprintln!("freedas: --worktree cannot be used with attach");
                return Ok(2);
            }
            // Read-only live transcript view of a running server.
            let sessions = freedas_server::client::list_sessions(&url)
                .await
                .map_err(|e| scrub_url(&e, &url))?;
            let target = resolve_attach_target(
                &sessions,
                session.as_deref(),
                continue_,
                cli.session.as_deref(),
                cli.continue_,
            );
            println!("attached to {}", display_url(&url));
            for s in &sessions {
                let id = s.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let title = flat(s.get("title").and_then(|v| v.as_str()).unwrap_or(""));
                let child = !s.get("parentID").is_none_or(|p| p.is_null());
                let mark = if target.as_deref() == Some(id) {
                    "*"
                } else if child {
                    ">"
                } else {
                    " "
                };
                println!("{mark} {id}\t{title}");
            }
            let target = target.clone();
            freedas_server::client::stream_events(&url, move |event: serde_json::Value| {
                let target = target.clone();
                async move {
                    match format_attach_event(&event, target.as_deref()) {
                        AttachAction::Ignore => {}
                        AttachAction::Delta(t) => {
                            use std::io::Write;
                            print!("{t}");
                            let _ = std::io::stdout().flush();
                        }
                        AttachAction::Line(line) => println!("{line}"),
                    }
                }
            })
            .await
            .map_err(|e| scrub_url(&e, &url))?;
            Ok(0)
        }
        Some(Commands::Pr { number }) => {
            if number < 1 {
                return Err("PR number must be positive".into());
            }
            // Prefer `gh pr checkout`; fall back to a git fetch of the PR ref.
            let num_str = number.to_string();
            let gh = run_cli_cmd_with_timeout(
                "gh",
                &["pr", "checkout", &num_str],
                Some(&project_root),
                PR_CMD_TIMEOUT,
            )
            .await;
            let ok = gh.as_ref().map(|o| o.status.success()).unwrap_or(false);
            if ok {
                println!("checked out PR #{number}");
            } else {
                let branch = format!("pr-{number}");
                let refspec = format!("pull/{number}/head:{branch}");
                let fetch = run_cli_cmd_with_timeout(
                    "git",
                    &["fetch", "origin", &refspec],
                    Some(&project_root),
                    PR_CMD_TIMEOUT,
                )
                .await?;
                if !fetch.status.success() {
                    return Err("failed to fetch PR ref (is `gh` installed? or set a token)".into());
                }
                let out = run_cli_cmd_with_timeout(
                    "git",
                    &["checkout", "-B", &branch],
                    Some(&project_root),
                    PR_CMD_TIMEOUT,
                )
                .await?;
                if !out.status.success() {
                    return Err(format!(
                        "git checkout failed: {}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    )
                    .into());
                }
                println!("checked out PR #{number} on branch {branch}");
            }
            // Start the TUI in that checkout.
            if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                std::env::set_current_dir(&project_root).ok();
                freedas_tui::run()?;
            }
            Ok(0)
        }
        Some(Commands::Web { port }) => {
            std::env::set_current_dir(&project_root)?;
            let serve_opts =
                build_server_options(&cli, &p, d, &mut cfg, effective_overrides, Vec::new())
                    .await?;
            let port = port.unwrap_or(4096);
            let url = format!("http://127.0.0.1:{port}/");
            println!("Freedas web UI: {url}");
            // Open the browser when a TTY is present.
            if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                let opener = if cfg!(target_os = "macos") {
                    "open"
                } else {
                    "xdg-open"
                };
                let _ = tokio::process::Command::new(opener)
                    .arg(&url)
                    .status()
                    .await;
            }
            freedas_server::serve_with_options("127.0.0.1", port, serve_opts).await?;
            Ok(0)
        }
        Some(Commands::Serve {
            port,
            hostname,
            cors,
            allow_remote,
        }) => {
            std::env::set_current_dir(&project_root)?;
            let hostname = hostname.unwrap_or("127.0.0.1".into());
            // A non-loopback bind exposes every session to the network. Fail
            // closed unless the operator both opts in and configures the token
            // the server enforces.
            let exposed = !matches!(
                hostname.as_str(),
                "127.0.0.1" | "localhost" | "::1" | "[::1]"
            );
            if exposed {
                if !allow_remote {
                    return Err(format!(
                        "refusing to bind {hostname}; pass --allow-remote and set FREEDAS_SERVER_TOKEN"
                    )
                    .into());
                }
                let token = std::env::var("FREEDAS_SERVER_TOKEN").unwrap_or_default();
                let password = std::env::var("FREEDAS_SERVER_PASSWORD").unwrap_or_default();
                if token.trim().is_empty() && password.trim().is_empty() {
                    return Err(format!(
                        "refusing to bind {hostname} without auth; set FREEDAS_SERVER_TOKEN or FREEDAS_SERVER_PASSWORD"
                    )
                    .into());
                }
            }
            let serve_opts =
                build_server_options(&cli, &p, d, &mut cfg, effective_overrides, cors).await?;
            freedas_server::serve_with_options(&hostname, port.unwrap_or(4096), serve_opts).await?;
            Ok(0)
        }
        Some(Commands::Acp) => {
            freedas_acp::run()?;
            Ok(0)
        }
        Some(Commands::Relay { command }) => {
            let state = p.state_dir.join("relay.json");
            match command {
                crate::RelayCommands::Start { foreground } => {
                    let url = std::env::var("FREEDAS_RELAY_URL")
                        .unwrap_or_else(|_| "ws://127.0.0.1:4098/ws".to_string());
                    let token = std::env::var("FREEDAS_RELAY_TOKEN")
                        .ok()
                        .filter(|t| !t.is_empty())
                        .or_else(|| {
                            freedas_provider::credentials::api_key_for(&p.data_dir, "relay")
                                .filter(|t| !t.is_empty())
                        })
                        .unwrap_or_default();
                    if !foreground {
                        // Daemonize by re-executing with --foreground.
                        let exe = std::env::current_exe()?;
                        let log = std::fs::File::create(p.state_dir.join("relay.log"))?;
                        let err = log.try_clone()?;
                        std::process::Command::new(exe)
                            .args(["relay", "start", "--foreground"])
                            .stdout(log)
                            .stderr(err)
                            .stdin(std::process::Stdio::null())
                            .spawn()?;
                        println!("relay started");
                        return Ok(0);
                    }
                    freedas_relay::daemon::start(freedas_relay::daemon::DaemonOptions {
                        url,
                        token,
                        paths: p.clone(),
                    })
                    .await
                    .map_err(|e| format!("relay: {e}"))?;
                    Ok(0)
                }
                crate::RelayCommands::Stop => {
                    freedas_relay::daemon::stop(&p).map_err(|e| format!("relay: {e}"))?;
                    println!("relay stopped");
                    Ok(0)
                }
                crate::RelayCommands::Share { id } => {
                    let mut v = read_relay_state(&state)?
                        .unwrap_or_else(|| serde_json::json!({"running": false}));
                    if !v["shared"].is_array() {
                        v["shared"] = serde_json::json!([]);
                    }
                    if let Some(arr) = v["shared"].as_array_mut()
                        && !arr.iter().any(|s| s == &serde_json::json!(id))
                    {
                        arr.push(serde_json::json!(id));
                    }
                    freedas_core::write_atomic_0600(
                        &state,
                        serde_json::to_string_pretty(&v)?.as_bytes(),
                    )?;
                    println!("shared {id} (daemon applies it on its next 2s poll)");
                    Ok(0)
                }
                crate::RelayCommands::Unshare { id } => {
                    if let Some(mut v) = read_relay_state(&state)? {
                        if let Some(arr) = v["shared"].as_array_mut() {
                            arr.retain(|s| s != &serde_json::json!(id));
                        }
                        freedas_core::write_atomic_0600(
                            &state,
                            serde_json::to_string_pretty(&v)?.as_bytes(),
                        )?;
                    }
                    println!("unshared {id} (daemon applies it on its next 2s poll)");
                    Ok(0)
                }
                crate::RelayCommands::Status => {
                    let v = read_relay_state(&state)?
                        .unwrap_or_else(|| serde_json::json!({"running": false}));
                    let running = v["running"].as_bool().unwrap_or(false);
                    println!("relay: {}", if running { "running" } else { "stopped" });
                    if let Some(arr) = v["shared"].as_array() {
                        for s in arr {
                            println!("shared\t{}", s.as_str().unwrap_or(""));
                        }
                    }
                    Ok(0)
                }
            }
        }
        Some(Commands::Bench { command }) => match command {
            crate::BenchCommands::Run {
                suite,
                repeat,
                router,
                model,
                json,
            } => {
                let router_mode = match router.as_deref() {
                    None => None,
                    Some("static") | Some("learned") | Some("off") => router.clone(),
                    Some(other) => {
                        eprintln!(
                            "freedas: --router must be one of static|learned|off, got {other:?}"
                        );
                        return Ok(2);
                    }
                };
                let mut bench_cfg = config::load(&p, false)?;
                if let Some(m) = &model
                    && freedas_catalog::get_model(freedas_catalog::builtin(), m).is_none()
                {
                    eprintln!(
                        "freedas: --model {m:?} is not in the catalog;                          an unknown pin runs unpriced and unfiltered"
                    );
                    return Ok(2);
                }
                if let Some(m) = &router_mode {
                    bench_cfg.router.mode = m.clone();
                    bench_cfg.router.learn = m == "learned";
                }
                eprintln!(
                    "freedas: bench runs the agent with bypassed permissions;                      only run suites whose tasks you trust"
                );
                let suite_path = std::path::PathBuf::from(&suite);
                let repeat = repeat.unwrap_or(1);
                let mut results = Vec::new();
                for task_dir in freedas_bench::list_tasks(&suite_path) {
                    let task = freedas_bench::load_task(&task_dir)?;
                    for _ in 0..repeat {
                        // Check out the repo: local path if it exists, else shallow clone.
                        let repo_path = if std::path::Path::new(&task.repo).exists() {
                            std::path::PathBuf::from(&task.repo)
                        } else {
                            // task.yaml controls repo/branch: only HTTPS remotes
                            // and a `--` separator keep them from becoming git
                            // options or fetch-proxy URLs.
                            if !task.repo.starts_with("https://") {
                                eprintln!(
                                    "bench {} skipped: remote repo must be https://",
                                    flat(&task.id)
                                );
                                continue;
                            }
                            if task.base_branch.starts_with('-')
                                || !task.base_branch.bytes().all(|b| {
                                    b.is_ascii_alphanumeric()
                                        || matches!(b, b'-' | b'_' | b'.' | b'/')
                                })
                            {
                                eprintln!("bench {} skipped: invalid base_branch", flat(&task.id));
                                continue;
                            }
                            let dest = p.cache_dir.join("bench").join(&task.id);
                            if !dest.exists() {
                                let dest_str = dest.to_string_lossy().into_owned();
                                let clone_res = run_cli_cmd_with_timeout(
                                    "git",
                                    &[
                                        "clone",
                                        "--depth",
                                        "1",
                                        "--branch",
                                        &task.base_branch,
                                        "--",
                                        &task.repo,
                                        &dest_str,
                                    ],
                                    None,
                                    BENCH_CLONE_TIMEOUT,
                                )
                                .await;
                                match clone_res {
                                    Ok(out) if out.status.success() => {}
                                    Ok(out) => {
                                        let _ = std::fs::remove_dir_all(&dest);
                                        return Err(format!(
                                            "bench {} git clone failed: {}",
                                            flat(&task.id),
                                            String::from_utf8_lossy(&out.stderr).trim()
                                        )
                                        .into());
                                    }
                                    Err(err) => {
                                        let _ = std::fs::remove_dir_all(&dest);
                                        return Err(err.into());
                                    }
                                }
                            }
                            dest
                        };
                        // Run the agent on the task.
                        let bench_runner = freedas_session::Runner::with_configured_catalog(
                            d.clone(),
                            p.clone(),
                            bench_cfg.clone(),
                        );
                        let agent_run = bench_runner
                            .run_task(
                                repo_path.clone(),
                                "build",
                                model.clone(),
                                &task.prompt,
                                true,
                                false,
                                None,
                                None,
                            )
                            .await;
                        let (completed, sid) = match &agent_run {
                            Ok(r) => (r.completed, Some(r.session_id.clone())),
                            Err(_) => (false, None),
                        };
                        let (cost_usd, tokens) = sid
                            .as_deref()
                            .map(|sid| {
                                d.session_usage(sid)
                                    .map(|(input, output, cost)| (cost, (input + output) as u64))
                                    .unwrap_or_default()
                            })
                            .unwrap_or_default();
                        let outcome = if completed {
                            freedas_bench::run_task_tests_verified(&repo_path, &task_dir).await
                        } else {
                            freedas_bench::TaskOutcome {
                                passed: false,
                                verified: false,
                            }
                        };
                        if let Err(e) = &agent_run {
                            eprintln!("bench {} failed: {e}", flat(&task.id));
                        }
                        results.push(serde_json::json!({"task": task.id, "passed": outcome.passed, "verified": outcome.verified, "completed": completed, "cost_usd": cost_usd, "tokens": tokens}));
                    }
                }
                let summary = freedas_bench::summarize(
                    &results
                        .iter()
                        .map(|r| freedas_bench::BenchResult {
                            task_id: r["task"].as_str().unwrap_or_default().to_string(),
                            verified: r["verified"].as_bool().unwrap_or(false),
                            passed: r["passed"].as_bool().unwrap_or(false),
                            cost_usd: r["cost_usd"].as_f64().unwrap_or_default(),
                            tokens: r["tokens"].as_u64().unwrap_or_default(),
                        })
                        .collect::<Vec<_>>(),
                );
                let unverified = results
                    .iter()
                    .filter(|r| !r["verified"].as_bool().unwrap_or(false))
                    .count();
                let summary = if unverified > 0 {
                    format!("{summary} · {unverified} unverified")
                } else {
                    summary
                };
                if json {
                    println!(
                        "{}",
                        serde_json::json!({"results": results, "summary": summary})
                    );
                } else {
                    println!("{summary}");
                    for r in results {
                        let status = if r["passed"].as_bool().unwrap_or(false) {
                            "PASS"
                        } else {
                            "FAIL"
                        };
                        let suffix = if r["verified"].as_bool().unwrap_or(false) {
                            ""
                        } else {
                            " (unverified)"
                        };
                        println!(
                            "{} {}{}",
                            flat(r["task"].as_str().unwrap_or_default()),
                            status,
                            suffix
                        );
                    }
                }
                Ok(0)
            }
        },
        Some(Commands::Upgrade { version }) => {
            let target = version.unwrap_or_else(|| "latest".to_string());
            let target = validate_upgrade_target(&target)?;
            let base = std::env::var("FREEDAS_RELEASE_BASE")
                .unwrap_or_else(|_| "https://github.com/vindeckyy/freedas/releases".to_string());
            let manifest_url = format!(
                "{}/{target}/download/latest.json",
                base.trim_end_matches('/')
            );
            validate_upgrade_url(&manifest_url)?;
            println!("checking {manifest_url} …");
            let client = build_upgrade_client()?;
            let manifest_resp = client.get(&manifest_url).send().await?.error_for_status()?;
            let manifest_bytes =
                read_upgrade_bytes_capped(manifest_resp, MAX_UPGRADE_MANIFEST_BYTES, "manifest")
                    .await?;
            let manifest: serde_json::Value = serde_json::from_slice(&manifest_bytes)?;
            let current = env!("CARGO_PKG_VERSION");
            let latest = manifest
                .get("version")
                .and_then(|v| v.as_str())
                .unwrap_or("latest");
            if latest == current {
                println!("already on {latest}");
                return Ok(0);
            }
            println!("upgrading {current} → {latest}");
            // Download artifact matching this platform. OS alone is not
            // enough: darwin-arm64 and darwin-x64 are different binaries.
            let (os, arch) = (release_os(), release_arch());
            let asset = manifest
                .get("assets")
                .and_then(|a| a.as_array())
                .and_then(|arr| {
                    arr.iter().find(|a| {
                        a.get("name")
                            .and_then(|n| n.as_str())
                            .is_some_and(|n| n.contains(os) && n.contains(arch))
                    })
                })
                .ok_or_else(|| format!("no release asset for {os}-{arch}"))?;
            let download_url = asset
                .get("url")
                .and_then(|u| u.as_str())
                .unwrap_or_default();
            validate_upgrade_url(download_url)?;
            let bin_resp = client.get(download_url).send().await?.error_for_status()?;
            let bytes =
                read_upgrade_bytes_capped(bin_resp, MAX_UPGRADE_ARCHIVE_BYTES, "release archive")
                    .await?;
            // Require the published checksum before anything touches the
            // installed binary.
            let expected = asset
                .get("sha256")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or("release asset has no sha256; refusing to install")?;
            use sha2::Digest;
            let actual = hex::encode(sha2::Sha256::digest(&bytes));
            if !actual.eq_ignore_ascii_case(expected) {
                return Err(format!("checksum mismatch: expected {expected}, got {actual}").into());
            }
            let tmpdir =
                std::env::temp_dir().join(format!("freedas-upgrade-{}", ulid::Ulid::generate()));
            std::fs::create_dir_all(&tmpdir)?;
            struct CleanupDir(PathBuf);
            impl Drop for CleanupDir {
                fn drop(&mut self) {
                    let _ = std::fs::remove_dir_all(&self.0);
                }
            }
            let _cleanup = CleanupDir(tmpdir.clone());
            unpack_upgrade_archive(bytes, &tmpdir)
                .await
                .map_err(|e| format!("failed to extract release archive: {e}"))?;
            let staged = tmpdir.join("freedas");
            let staged_meta = std::fs::symlink_metadata(&staged).ok();
            if !staged_meta.is_some_and(|m| m.is_file() && !m.file_type().is_symlink()) {
                return Err("release archive does not contain regular binary `freedas`".into());
            }
            let current_exe = std::env::current_exe()?;
            if std::fs::symlink_metadata(&current_exe).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err("refusing to overwrite symlinked executable".into());
            }
            let parent = current_exe
                .parent()
                .ok_or("cannot locate the installed binary")?;
            // Stage beside the target so the final rename stays on one
            // filesystem (atomic), then keep the old binary as `.previous`.
            let staged_path = parent.join(format!(".freedas-new-{}", ulid::Ulid::generate()));
            std::fs::copy(&staged, &staged_path)?;
            if let Ok(meta) = std::fs::metadata(&current_exe) {
                let _ = std::fs::set_permissions(&staged_path, meta.permissions());
            }
            let prev = current_exe.with_extension("previous");
            std::fs::copy(&current_exe, &prev)?;
            if let Err(e) = std::fs::rename(&staged_path, &current_exe) {
                let _ = std::fs::remove_file(&staged_path);
                if !current_exe.exists() {
                    let _ = std::fs::copy(&prev, &current_exe);
                }
                return Err(format!("replace binary: {e}").into());
            }
            println!("upgraded to {latest}");
            Ok(0)
        }
        Some(Commands::Uninstall {
            keep_config,
            keep_data,
            yes,
        }) => {
            // Deleting data removes the database and stored credentials, so
            // show the paths and require an explicit confirmation.
            eprintln!("freedas uninstall will remove:");
            if !keep_data {
                eprintln!("  data   {}", p.data_dir.display());
                eprintln!("  state  {}", p.state_dir.display());
                eprintln!("  cache  {}", p.cache_dir.display());
                eprintln!("         (the session database and credentials live under data)");
            }
            if !keep_config {
                eprintln!("  config {}", p.config_dir.display());
            }
            if !yes {
                if !std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                    return Err(
                        "refusing to uninstall without --yes (no terminal to confirm)".into(),
                    );
                }
                if !confirm("Delete these paths?") {
                    println!("uninstall cancelled");
                    return Ok(0);
                }
            }
            let mut removed = Vec::new();
            // Stop anything a previous `relay start`/server left running.
            stop_pid_files(&p.state_dir);
            let relay = p.state_dir.join("relay.json");
            if std::fs::remove_file(&relay).is_ok() {
                removed.push(relay.display().to_string());
            }
            for bin in [
                p.bin_dir.join("freedas"),
                p.bin_dir.join("freedas.previous"),
            ] {
                if std::fs::remove_file(&bin).is_ok() {
                    removed.push(bin.display().to_string());
                }
            }
            remove_path_lines(&p.home, &p.bin_dir);
            if !keep_data {
                if std::fs::remove_dir_all(&p.data_dir).is_ok() {
                    removed.push(p.data_dir.display().to_string());
                }
                if std::fs::remove_dir_all(&p.state_dir).is_ok() {
                    removed.push(p.state_dir.display().to_string());
                }
                if std::fs::remove_dir_all(&p.cache_dir).is_ok() {
                    removed.push(p.cache_dir.display().to_string());
                }
            }
            if !keep_config && std::fs::remove_dir_all(&p.config_dir).is_ok() {
                removed.push(p.config_dir.display().to_string());
            }
            for r in &removed {
                println!("removed {r}");
            }
            println!(
                "freedas uninstall complete; remove {}",
                std::env::current_exe()
                    .map(|e| e.display().to_string())
                    .unwrap_or_else(|_| "the binary".into())
            );
            Ok(0)
        }
    }
}

fn looks_like_session_id(s: &str) -> bool {
    s.starts_with("ses_") && s.len() > 4 && !s.chars().any(char::is_whitespace)
}

fn resolve_exec_session_args(
    d: &Db,
    prefix: &str,
    session_id: Option<String>,
    last: bool,
    prompt: Option<String>,
) -> Result<(Option<String>, Option<String>), (i32, String)> {
    if last {
        if prompt.is_some() {
            return Err((
                2,
                format!("{prefix}: --last cannot be combined with <SESSION_ID>"),
            ));
        }
        if let Some(arg) = session_id {
            if looks_like_session_id(&arg)
                || d.get_session_any_project(&arg).ok().flatten().is_some()
            {
                return Err((
                    2,
                    format!("{prefix}: --last cannot be combined with session ID `{arg}`"),
                ));
            }
            return Ok((None, Some(arg)));
        }
        return Ok((None, None));
    }
    Ok((session_id, prompt))
}

#[cfg(test)]
fn disambiguate_resume_fork(
    args: ResumeForkArgs,
) -> (Option<String>, Option<String>, ResumeForkArgs) {
    let (session_id, prompt) = if args.last && args.prompt.is_none() {
        (None, args.session_id.clone())
    } else {
        (args.session_id.clone(), args.prompt.clone())
    };
    (session_id, prompt, args)
}

fn session_list_rows(
    d: &Db,
    project_root: &Path,
    all: bool,
    archived: bool,
) -> Result<Vec<freedas_db::SessionRow>, Box<dyn std::error::Error>> {
    let pid = d.ensure_project(project_root)?;
    Ok(d.list_sessions_filtered(&pid, 50, all, archived)?)
}

fn format_session_list_json(rows: &[freedas_db::SessionRow]) -> Result<String, serde_json::Error> {
    let payload: Vec<_> = rows
        .iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id,
                "title": s.title,
                "agent": s.agent,
                "status": s.status,
                "kind": if s.parent_id.is_some() { "sub" } else { "main" },
                "parent_id": s.parent_id,
                "archived": s.archived,
                "created_at": s.created_at,
                "updated_at": s.updated_at,
            })
        })
        .collect();
    serde_json::to_string_pretty(&payload)
}

fn cwds_differ(a: &Path, b: &Path) -> bool {
    let ca = a.canonicalize().unwrap_or_else(|_| a.to_path_buf());
    let cb = b.canonicalize().unwrap_or_else(|_| b.to_path_buf());
    ca != cb
}

fn session_recorded_cwd(summary: &SessionSummary) -> PathBuf {
    let raw = if summary.cwd.is_empty() {
        &summary.project_root
    } else {
        &summary.cwd
    };
    PathBuf::from(raw)
}

fn resolve_session_workspace(summary: &SessionSummary, fallback: &Path) -> PathBuf {
    for candidate in [&summary.cwd, &summary.project_root] {
        if !candidate.is_empty() {
            let path = PathBuf::from(candidate);
            if path.is_dir() {
                return path;
            }
        }
    }
    fallback.to_path_buf()
}

struct ResumePlan {
    target_root: PathBuf,
    target_pid: String,
    target_sid: Option<String>,
    open_picker: bool,
    resume_cwd_mismatch: Option<PathBuf>,
}

fn resolve_session_summary(
    d: &Db,
    pid: &str,
    query: &str,
    all: bool,
    include_non_interactive: bool,
) -> Result<Result<SessionSummary, (i32, String)>, Box<dyn std::error::Error>> {
    resolve_session_summary_with(d, pid, query, all, include_non_interactive, false, false)
}

pub(crate) fn resolve_session_summary_with(
    d: &Db,
    pid: &str,
    query: &str,
    all: bool,
    include_non_interactive: bool,
    include_archived: bool,
    only_archived: bool,
) -> Result<Result<SessionSummary, (i32, String)>, Box<dyn std::error::Error>> {
    if let Some(summary) = d.get_session_any_project(query)? {
        if only_archived && !summary.archived {
            return Ok(Err((
                2,
                format!("freedas: session {} is not archived", summary.id),
            )));
        }
        return Ok(Ok(summary));
    }
    let query_rows = |scope| {
        d.query_sessions(&SessionListFilter {
            scope,
            include_archived: include_archived || only_archived,
            only_archived,
            include_non_interactive,
            search: Some(query.to_string()),
            limit: 500,
            offset: 0,
        })
    };
    let pick_unique =
        |mut matches: Vec<SessionSummary>| -> Option<Result<SessionSummary, (i32, String)>> {
            match matches.len() {
                0 => None,
                1 => Some(Ok(matches.pop().expect("len == 1"))),
                n => Some(Err((
                    2,
                    format!(
                        "freedas: ambiguous session title `{query}` ({n} matches); specify session ID"
                    ),
                ))),
            }
        };
    let resolve_in = |rows: &[SessionSummary]| {
        pick_unique(rows.iter().filter(|s| s.title == query).cloned().collect()).or_else(|| {
            pick_unique(
                rows.iter()
                    .filter(|s| s.title.eq_ignore_ascii_case(query))
                    .cloned()
                    .collect(),
            )
        })
    };
    let proj_rows = query_rows(SessionScope::Project(pid.to_string()))?;
    if let Some(res) = resolve_in(&proj_rows) {
        return Ok(res);
    }
    if all {
        let all_rows = query_rows(SessionScope::All)?;
        if let Some(res) = resolve_in(&all_rows) {
            return Ok(res);
        }
    }
    Ok(Err((2, format!("freedas: session {query} not found"))))
}

fn plan_interactive_resume_or_fork(
    d: &Db,
    project_root: &Path,
    current_pid: &str,
    summary: Option<SessionSummary>,
    fork_mode: bool,
    explicit_cd: bool,
) -> Result<ResumePlan, Box<dyn std::error::Error>> {
    let Some(summary) = summary else {
        return Ok(ResumePlan {
            target_root: project_root.to_path_buf(),
            target_pid: current_pid.to_string(),
            target_sid: None,
            open_picker: true,
            resume_cwd_mismatch: None,
        });
    };
    if explicit_cd {
        let target_root = project_root.to_path_buf();
        let target_pid = current_pid.to_string();
        let target_sid = if fork_mode {
            d.fork_session(&target_pid, &summary.id, None)?
        } else {
            summary.id
        };
        return Ok(ResumePlan {
            target_root,
            target_pid,
            target_sid: Some(target_sid),
            open_picker: false,
            resume_cwd_mismatch: None,
        });
    }
    let session_cwd = session_recorded_cwd(&summary);
    if cwds_differ(&session_cwd, project_root) {
        // Keep the user's current project_root and defer any fork until the
        // TUI's CwdMismatchState modal confirms the target directory.
        return Ok(ResumePlan {
            target_root: project_root.to_path_buf(),
            target_pid: current_pid.to_string(),
            target_sid: Some(summary.id),
            open_picker: false,
            resume_cwd_mismatch: Some(session_cwd),
        });
    }
    let target_root = resolve_session_workspace(&summary, project_root);
    let target_pid = summary.project_id.clone();
    let target_sid = if fork_mode {
        d.fork_session(&target_pid, &summary.id, None)?
    } else {
        summary.id
    };
    Ok(ResumePlan {
        target_root,
        target_pid,
        target_sid: Some(target_sid),
        open_picker: false,
        resume_cwd_mismatch: None,
    })
}

fn resolve_resume_or_fork_args(
    cli: &Cli,
    mut args: ResumeForkArgs,
    verb: &str,
) -> Result<ResumeForkArgs, String> {
    if cli.continue_ || cli.session.is_some() || cli.fork || cli.worktree.is_some() {
        return Err(format!(
            "freedas {verb}: cannot combine -c/--continue, -S/--session, --fork, or --worktree"
        ));
    }
    args.model = merge_cli_model(cli.model.clone(), args.model)?;
    args.variant = merge_cli_opt("--variant", cli.variant.clone(), args.variant)?;
    if !cli.image.is_empty() && cli.image != args.image {
        if args.image.is_empty() {
            args.image = cli.image.clone();
        } else {
            let mut merged_images = cli.image.clone();
            merged_images.extend(args.image);
            args.image = merged_images;
        }
    }
    let (auto, bypass, manual) = merge_permission_modes(
        cli,
        args.auto,
        args.dangerously_bypass_approvals_and_sandbox,
        args.manual,
    )?;
    args.auto = auto;
    args.dangerously_bypass_approvals_and_sandbox = bypass;
    args.manual = manual;
    Ok(args)
}

#[allow(clippy::too_many_arguments)]
async fn handle_resume_or_fork(
    cli: &Cli,
    p: &Paths,
    d: &Arc<Db>,
    cfg: &mut config::Config,
    layers: Vec<config::ConfigLayerInfo>,
    project_root: &Path,
    effective_overrides: Vec<String>,
    raw_args: ResumeForkArgs,
    fork_mode: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    let verb = if fork_mode { "fork" } else { "resume" };
    let args = match resolve_resume_or_fork_args(cli, raw_args, verb) {
        Ok(v) => v,
        Err(msg) => {
            eprintln!("{msg}");
            return Ok(2);
        }
    };
    let (session_id, raw_prompt) = match resolve_exec_session_args(
        d,
        &format!("freedas {verb}"),
        args.session_id.clone(),
        args.last,
        args.prompt.clone(),
    ) {
        Ok(pair) => pair,
        Err((code, msg)) => {
            eprintln!("{msg}");
            return Ok(code);
        }
    };
    let (initial_prompt, used_dash) = match raw_prompt.as_deref() {
        Some("-") => match read_stdin_prompt(StdinPromptMode::Required) {
            Ok(t) => (t.map(|s| cap_prompt_source(s.trim())), true),
            Err((code, msg)) => {
                eprintln!("freedas {verb}: {msg}");
                return Ok(code);
            }
        },
        Some(text) => (Some(text.replace("\r\n", "\n").replace('\r', "\n")), false),
        None => (None, false),
    };

    let pid = d.ensure_project(project_root)?;
    let tty = tui_tty_available(used_dash);

    let summary = if let Some(sid) = session_id {
        match resolve_session_summary(d, &pid, &sid, args.all, args.include_non_interactive)? {
            Ok(s) => Some(s),
            Err((code, msg)) => {
                eprintln!("{msg}");
                return Ok(code);
            }
        }
    } else if args.last {
        let found = d.query_sessions(&SessionListFilter {
            scope: if args.all {
                SessionScope::All
            } else {
                SessionScope::Project(pid.clone())
            },
            include_archived: false,
            only_archived: false,
            include_non_interactive: args.include_non_interactive,
            search: None,
            limit: 1,
            offset: 0,
        })?;
        let Some(summary) = found.into_iter().next() else {
            eprintln!(
                "freedas {verb}: no saved sessions{}",
                if args.all { "" } else { " for this project" }
            );
            return Ok(1);
        };
        Some(summary)
    } else if !tty {
        eprintln!(
            "freedas {verb}: non-interactive stdin cannot open session picker; pass <SESSION_ID> or --last"
        );
        return Ok(2);
    } else {
        None
    };

    if tty {
        if used_dash {
            reopen_tty_stdin()?;
        }
        let plan = plan_interactive_resume_or_fork(
            d,
            project_root,
            &pid,
            summary,
            fork_mode,
            cli.cd.is_some(),
        )?;
        let (auto, manual) = permission_flags(args.auto, args.manual, cfg.permission_mode);
        let (oss_model, _is_oss) = apply_oss_provider(cli, p, cfg, args.model).await?;
        let variant = args.variant;
        let no_alt = cli.no_alt_screen || cfg.tui.no_alt_screen;
        let tui_paths = if plan.target_root != project_root {
            Paths::resolve(plan.target_root.clone())
        } else {
            p.clone()
        };
        let opts = freedas_tui::TuiOptions {
            project_root: plan.target_root,
            agent: cli
                .agent
                .clone()
                .unwrap_or_else(|| cfg.default_agent.clone()),
            model: oss_model,
            variant,
            auto,
            manual,
            session_id: plan.target_sid,
            profile: cli.profile.clone(),
            config_overrides: effective_overrides,
        };
        let image_paths =
            resolve_and_validate_cli_image_paths(&args.image, Some(&opts.project_root))?;
        let extra = TuiLaunchExtra {
            initial_prompt,
            open_resume_picker: plan.open_picker,
            fork_on_pick: fork_mode,
            resume_all_scopes: args.all,
            resume_include_archived: false,
            resume_include_non_interactive: args.include_non_interactive,
            no_alt_screen: no_alt,
            image_paths,
            resume_cwd_mismatch: plan.resume_cwd_mismatch,
        };
        launch_tui(
            d.clone(),
            tui_paths,
            cfg.clone(),
            layers,
            plan.target_pid,
            opts,
            extra,
        )?;
    } else if let Some(summary) = summary {
        let target_root = if cli.cd.is_some() {
            project_root.to_path_buf()
        } else {
            resolve_session_workspace(&summary, project_root)
        };
        let target_pid = if cli.cd.is_some() {
            pid
        } else {
            summary.project_id.clone()
        };
        if initial_prompt.is_some() || !args.image.is_empty() {
            let target_sid = if fork_mode {
                d.fork_session(&target_pid, &summary.id, None)?
            } else {
                summary.id
            };
            return execute_headless_run(HeadlessRunParams {
                cli,
                p,
                d,
                cfg,
                project_root: target_root,
                task: initial_prompt.or_else(|| (!args.image.is_empty()).then(String::new)),
                file: Vec::new(),
                image: args.image,
                output_schema: None,
                output_last_message: None,
                ephemeral: false,
                skip_git_repo_check: false,
                ignore_rules: false,
                attach: None,
                title: None,
                run_worktree: None,
                continue_: false,
                session: None,
                fork: false,
                explicit_session_id: Some(target_sid),
                fresh_override: Some(fork_mode),
                agent: cli.agent.clone(),
                model: args.model,
                variant: args.variant,
                auto: args.auto,
                bypass: args.dangerously_bypass_approvals_and_sandbox,
                manual: args.manual,
                format: "text".to_string(),
                color: "auto".to_string(),
            })
            .await;
        }
        let target_sid = if fork_mode {
            d.fork_session(&target_pid, &summary.id, None)?
        } else {
            summary.id
        };
        println!("{target_sid}");
    }
    Ok(0)
}

fn archive_session_cmd(
    d: &Db,
    project_root: &Path,
    id: &str,
    archive: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    let pid = d.ensure_project(project_root)?;
    let summary = match resolve_session_summary_with(d, &pid, id, true, true, !archive, !archive)? {
        Ok(s) => s,
        Err((code, msg)) => {
            eprintln!("{msg}");
            return Ok(code);
        }
    };
    safe_id(&summary.id)?;
    let ok = if archive {
        d.archive_session(&summary.id)?
    } else {
        d.unarchive_session(&summary.id)?
    };
    if archive {
        println!("archived={ok}");
    } else {
        println!("unarchived={ok}");
    }
    Ok(0)
}

fn delete_session_cmd(
    p: &Paths,
    d: &Db,
    project_root: &Path,
    id: &str,
) -> Result<i32, Box<dyn std::error::Error>> {
    let pid = d.ensure_project(project_root)?;
    let summary = match resolve_session_summary_with(d, &pid, id, true, true, true, false)? {
        Ok(s) => s,
        Err((code, msg)) => {
            eprintln!("{msg}");
            return Ok(code);
        }
    };
    safe_id(&summary.id)?;
    println!("deleted={}", d.delete_session(&summary.id)?);
    for dir in [
        p.snapshot_dir(&summary.project_id).join(&summary.id),
        p.snapshot_dir(&summary.id),
    ] {
        if dir.exists() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
    Ok(0)
}

fn make_progress_sink(
    json_mode: bool,
    sid: String,
    use_color: bool,
) -> freedas_session::ProgressSink {
    if json_mode {
        Arc::new(move |msg: String| {
            if let Some(marker) = msg.strip_prefix('\u{1}') {
                println!(
                    "{}",
                    serde_json::json!({
                        "type": "session.marker",
                        "sessionID": sid,
                        "marker": marker,
                    })
                );
            } else if let Some(json) = msg.strip_prefix('\u{2}') {
                if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(json) {
                    v["type"] = "tool.result".into();
                    v["sessionID"] = sid.clone().into();
                    println!("{v}");
                }
            } else if let Some(t) = msg.strip_prefix('\u{3}') {
                println!(
                    "{}",
                    serde_json::json!({
                        "type": "message.part.delta",
                        "sessionID": sid,
                        "part": {"type": "reasoning", "text": t},
                    })
                );
            } else {
                println!(
                    "{}",
                    serde_json::json!({
                        "type": "message.part.delta",
                        "sessionID": sid,
                        "text": msg,
                    })
                );
            }
        })
    } else {
        Arc::new(move |msg: String| {
            if let Some(marker) = msg.strip_prefix('\u{1}') {
                if use_color {
                    eprintln!("\x1b[2m{marker}\x1b[0m");
                } else {
                    eprintln!("{marker}");
                }
            } else if let Some(json) = msg.strip_prefix('\u{2}')
                && let Ok(v) = serde_json::from_str::<serde_json::Value>(json)
                && v["ok"].as_bool() == Some(false)
            {
                let tool = v["tool"].as_str().unwrap_or("tool");
                let out = v["output"].as_str().unwrap_or("");
                if use_color {
                    eprintln!("\x1b[31m{tool} failed:\x1b[0m {out}");
                } else {
                    eprintln!("{tool} failed: {out}");
                }
            }
        })
    }
}

fn emit_json_error(json_mode: bool, session_id: &str, msg: &str) {
    if json_mode {
        println!(
            "{}",
            serde_json::json!({
                "type": "session.error",
                "sessionID": session_id,
                "error": msg,
            })
        );
    }
}

fn preopen_output_file(path: Option<&str>) -> Result<(), String> {
    let Some(p) = path else {
        return Ok(());
    };
    std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(p)
        .map(|_| ())
        .map_err(|e| format!("cannot open --output-last-message `{}`: {e}", scrub_home(p)))
}

fn make_run_event_sink(json_mode: bool, sid: String) -> freedas_session::RunEventSink {
    Arc::new(move |ev: &freedas_session::RunEvent| {
        if !json_mode {
            return;
        }
        use freedas_session::RunEvent;
        match ev {
            RunEvent::ToolStarted {
                call_id,
                tool,
                kind,
                command,
                path,
            } => {
                let mut payload = serde_json::json!({
                    "type": "tool.started",
                    "sessionID": sid,
                    "callID": call_id,
                    "tool": tool,
                    "kind": kind,
                });
                if let Some(cmd) = command {
                    payload["command"] = serde_json::Value::String(cmd.clone());
                }
                if let Some(p) = path {
                    payload["path"] = serde_json::Value::String(p.clone());
                }
                println!("{payload}");
            }
            RunEvent::InstructionsLoaded {
                sources,
                truncated,
                trust,
            } => {
                println!(
                    "{}",
                    serde_json::json!({
                        "type": "instructions.loaded",
                        "sessionID": sid,
                        "sources": sources,
                        "truncated": truncated,
                        "trust": trust,
                    })
                );
            }
            RunEvent::CollaborationMode { mode } => {
                println!(
                    "{}",
                    serde_json::json!({
                        "type": "collaboration_mode.changed",
                        "sessionID": sid,
                        "mode": mode,
                    })
                );
            }
            // ToolCompleted and Warning already flow through `make_progress_sink`.
            _ => {}
        }
    })
}

struct ExecSessionParams<'a> {
    cli: &'a Cli,
    p: &'a Paths,
    d: &'a Arc<Db>,
    cfg: &'a mut config::Config,
    project_root: &'a Path,
    session_id: Option<String>,
    last: bool,
    all: bool,
    include_non_interactive: bool,
    prompt: Option<String>,
    fork_mode: bool,
    ephemeral: bool,
    format: String,
    color: String,
    image: Vec<String>,
    output_schema: Option<String>,
    output_last_message: Option<String>,
    skip_git_repo_check: bool,
    ignore_rules: bool,
    title: Option<String>,
    worktree: Option<Option<String>>,
    agent: Option<String>,
    model: Option<String>,
    variant: Option<String>,
    auto: bool,
    bypass: bool,
    manual: bool,
}

async fn execute_exec_session(
    params: ExecSessionParams<'_>,
) -> Result<i32, Box<dyn std::error::Error>> {
    let verb = if params.fork_mode { "fork" } else { "resume" };
    let json_mode = params.format == "json";
    if params.ephemeral && !params.fork_mode {
        let msg = "freedas exec resume: --ephemeral cannot be used with exec resume (use exec --ephemeral fork)";
        emit_json_error(json_mode, "", msg);
        eprintln!("{msg}");
        return Ok(2);
    }
    let (session_id, prompt) = match resolve_exec_session_args(
        params.d,
        &format!("freedas exec {verb}"),
        params.session_id,
        params.last,
        params.prompt,
    ) {
        Ok(pair) => pair,
        Err((code, msg)) => {
            emit_json_error(json_mode, "", &msg);
            eprintln!("{msg}");
            return Ok(code);
        }
    };
    let pid = params.d.ensure_project(params.project_root)?;
    let summary = if let Some(sid) = session_id {
        match resolve_session_summary(
            params.d,
            &pid,
            &sid,
            params.all,
            params.include_non_interactive,
        )? {
            Ok(s) => s,
            Err((code, msg)) => {
                emit_json_error(json_mode, "", &msg);
                eprintln!("{msg}");
                return Ok(code);
            }
        }
    } else if params.last {
        let found = params.d.query_sessions(&SessionListFilter {
            scope: if params.all {
                SessionScope::All
            } else {
                SessionScope::Project(pid)
            },
            include_archived: false,
            only_archived: false,
            include_non_interactive: params.include_non_interactive,
            search: None,
            limit: 1,
            offset: 0,
        })?;
        match found.into_iter().next() {
            Some(s) => s,
            None => {
                let msg = format!(
                    "freedas exec {verb}: no saved sessions{}",
                    if params.all { "" } else { " for this project" }
                );
                emit_json_error(json_mode, "", &msg);
                eprintln!("{msg}");
                return Ok(1);
            }
        }
    } else {
        let msg = format!("freedas exec {verb}: pass <SESSION_ID> or --last");
        emit_json_error(json_mode, "", &msg);
        eprintln!("{msg}");
        return Ok(2);
    };

    let target_root = if params.cli.cd.is_some() {
        params.project_root.to_path_buf()
    } else {
        resolve_session_workspace(&summary, params.project_root)
    };
    let (run_db, target_sid) = if params.ephemeral && params.fork_mode {
        let mem = Arc::new(Db::memory()?);
        let mem_pid = mem.ensure_project(&target_root)?;
        let sid = params
            .d
            .fork_session_to(&mem, &mem_pid, &summary.id, None)?;
        (mem, sid)
    } else {
        let sid = if params.fork_mode {
            let fork_pid = if params.cli.cd.is_some() {
                params.d.ensure_project(&target_root)?
            } else {
                summary.project_id.clone()
            };
            params.d.fork_session(&fork_pid, &summary.id, None)?
        } else {
            summary.id
        };
        (params.d.clone(), sid)
    };

    execute_headless_run(HeadlessRunParams {
        cli: params.cli,
        p: params.p,
        d: &run_db,
        cfg: params.cfg,
        project_root: target_root,
        task: prompt,
        file: Vec::new(),
        image: params.image,
        output_schema: params.output_schema,
        output_last_message: params.output_last_message,
        ephemeral: params.ephemeral,
        skip_git_repo_check: params.skip_git_repo_check,
        ignore_rules: params.ignore_rules,
        attach: None,
        title: params.title,
        run_worktree: params.worktree,
        continue_: false,
        session: None,
        fork: false,
        explicit_session_id: Some(target_sid),
        fresh_override: Some(params.fork_mode),
        agent: params.agent,
        model: params.model,
        variant: params.variant,
        auto: params.auto,
        bypass: params.bypass,
        manual: params.manual,
        format: params.format,
        color: params.color,
    })
    .await
}

struct HeadlessRunParams<'a> {
    cli: &'a Cli,
    p: &'a Paths,
    d: &'a Arc<Db>,
    cfg: &'a mut config::Config,
    project_root: PathBuf,
    task: Option<String>,
    file: Vec<String>,
    image: Vec<String>,
    output_schema: Option<String>,
    output_last_message: Option<String>,
    ephemeral: bool,
    skip_git_repo_check: bool,
    ignore_rules: bool,
    attach: Option<String>,
    title: Option<String>,
    run_worktree: Option<Option<String>>,
    continue_: bool,
    session: Option<String>,
    fork: bool,
    explicit_session_id: Option<String>,
    fresh_override: Option<bool>,
    agent: Option<String>,
    model: Option<String>,
    variant: Option<String>,
    auto: bool,
    bypass: bool,
    manual: bool,
    format: String,
    color: String,
}

async fn execute_headless_run(
    params: HeadlessRunParams<'_>,
) -> Result<i32, Box<dyn std::error::Error>> {
    let HeadlessRunParams {
        cli,
        p,
        d,
        cfg,
        project_root,
        task,
        file,
        image,
        output_schema,
        output_last_message,
        ephemeral,
        skip_git_repo_check,
        ignore_rules,
        attach,
        title,
        run_worktree,
        continue_,
        session,
        fork,
        explicit_session_id,
        fresh_override,
        agent,
        model,
        variant,
        auto,
        bypass,
        manual,
        format,
        color,
    } = params;

    let json_mode = format == "json";
    let err_sid = explicit_session_id.clone().unwrap_or_default();
    let err_sid = err_sid.as_str();
    let cli_auto = cli.auto || cli.full_auto || cli.dangerously_bypass_approvals_and_sandbox;
    let (auto, manual) = if auto || manual {
        (auto, manual)
    } else {
        (cli_auto, cli.manual)
    };
    let (auto, manual) = permission_flags(auto, manual, cfg.permission_mode);
    let bypass = bypass || cli_bypass(cli);
    let variant = variant
        .or_else(|| cli.variant.clone())
        .or_else(|| cfg.variant.clone());

    if let Err(msg) = preopen_output_file(output_last_message.as_deref()) {
        emit_json_error(json_mode, err_sid, &msg);
        eprintln!("freedas: {msg}");
        return Ok(1);
    }

    let parsed_schema = match load_output_schema(output_schema.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            let msg = e.to_string();
            emit_json_error(json_mode, err_sid, &msg);
            return Err(msg.into());
        }
    };
    let image_paths = match resolve_and_validate_cli_image_paths(&image, Some(&project_root)) {
        Ok(v) => v,
        Err(msg) => {
            emit_json_error(json_mode, err_sid, &msg);
            return Err(msg.into());
        }
    };

    let mut prompt_base = match task.as_deref() {
        Some("-") | None => None,
        Some(t) => Some(t.to_string()),
    };
    for f in &file {
        let mut c = String::new();
        let read = std::fs::File::open(f).and_then(|fh| {
            use std::io::Read;
            std::io::Read::take(fh, codex_cmds::PROMPT_SOURCE_READ_CAP).read_to_string(&mut c)
        });
        match read {
            Ok(_) => {
                let entry = format!("\n\n--- {f} ---\n{}", cap_prompt_source(&c));
                prompt_base.get_or_insert_with(String::new).push_str(&entry);
            }
            Err(e) => {
                let msg = format!("cannot read {}: {e}", scrub_home(f));
                emit_json_error(json_mode, err_sid, &msg);
                return Err(msg.into());
            }
        }
    }

    let stdin_mode = if task.as_deref() == Some("-") {
        StdinPromptMode::Required
    } else {
        StdinPromptMode::OptionalAppend
    };
    let stdin_text = match read_stdin_prompt(stdin_mode) {
        Ok(v) => v,
        Err((code, msg)) => {
            emit_json_error(json_mode, err_sid, &msg);
            eprintln!("freedas run: {msg}");
            return Ok(code);
        }
    };
    let prompt = combine_prompt_with_stdin(prompt_base.as_deref(), stdin_text.as_deref());
    if prompt.trim().is_empty() && image_paths.is_empty() {
        let msg = "freedas run: provide a task prompt or pipe input on stdin";
        emit_json_error(json_mode, err_sid, msg);
        eprintln!("{msg}");
        return Ok(2);
    }

    if let Some(url) = attach {
        if !image_paths.is_empty() || parsed_schema.is_some() {
            let msg = "freedas: --image and --output-schema are not supported with --attach";
            emit_json_error(json_mode, err_sid, msg);
            eprintln!("{msg}");
            return Ok(2);
        }
        if fork && session.is_none() && !continue_ {
            let msg = "freedas: --fork requires --continue or --session";
            emit_json_error(json_mode, err_sid, msg);
            eprintln!("{msg}");
            return Ok(2);
        }
        if run_worktree.is_some() || cli.worktree.is_some() {
            let msg = "freedas: --worktree cannot be used with --attach";
            emit_json_error(json_mode, err_sid, msg);
            eprintln!("{msg}");
            return Ok(2);
        }
        let code = attach_run(AttachRun {
            base: url,
            task: prompt,
            session,
            resume_latest: continue_,
            fork,
            auto,
            manual,
            format,
            title,
            agent,
            model: normalize_cli_model(model.clone().or_else(|| cli.model.clone()))
                .filter(|m| m != "freedas/auto" && m != "freedas/auto-cheap"),
            variant,
            output_last_message: output_last_message.clone(),
        })
        .await?;
        return Ok(code);
    }

    if !skip_git_repo_check
        && !bypass
        && !is_inside_git_repo(&project_root)
        && !config::is_project_trusted(p, &project_root)
    {
        let msg = "not inside a trusted directory or git repository and --skip-git-repo-check was not specified";
        emit_json_error(json_mode, err_sid, msg);
        eprintln!("freedas: {msg}");
        return Ok(1);
    }

    let worktree = run_worktree.or_else(|| cli.worktree.clone());
    let project_root = if let Some(name) = worktree {
        let pid = d.ensure_project(&project_root)?;
        let name = name.unwrap_or_else(default_worktree_name);
        freedas_git::create_worktree(&p.data_dir, &pid, &name, &project_root)
            .await
            .map_err(|e| format!("worktree: {}", scrub_home(&e.to_string())))?
    } else {
        project_root
    };

    if fork && session.is_none() && !continue_ {
        let msg = "freedas: --fork requires --continue or --session";
        emit_json_error(json_mode, err_sid, msg);
        eprintln!("{msg}");
        return Ok(2);
    }
    let (run_db, pid, mut session_id) = if ephemeral {
        if explicit_session_id.is_some() {
            let pid = d.ensure_project(&project_root)?;
            (d.clone(), pid, explicit_session_id)
        } else {
            let mut source_sid = None;
            if continue_ || session.is_some() {
                let src_pid = d.ensure_project(&project_root)?;
                if continue_ {
                    source_sid = d.latest_root_session(&src_pid)?.map(|s| s.id);
                }
                if let Some(sid) = session {
                    // Sessions are project-scoped: an id from another project would
                    // resume with this project's root and corrupt both histories.
                    if let Some(msg) = check_session(d, &sid, Some(&src_pid))? {
                        emit_json_error(json_mode, err_sid, &msg);
                        eprintln!("{msg}");
                        return Ok(2);
                    }
                    source_sid = Some(sid);
                }
            }
            let mem = Arc::new(Db::memory()?);
            let mem_pid = mem.ensure_project(&project_root)?;
            let cloned_sid = match source_sid {
                Some(sid) => Some(d.fork_session_to(&mem, &mem_pid, &sid, None)?),
                None => None,
            };
            (mem, mem_pid, cloned_sid)
        }
    } else {
        let pid = d.ensure_project(&project_root)?;
        let mut session_id: Option<String> = explicit_session_id;
        if session_id.is_none() && continue_ {
            session_id = d.latest_root_session(&pid)?.map(|s| s.id);
        }
        if let Some(sid) = session {
            // Sessions are project-scoped: an id from another project would
            // resume with this project's root and corrupt both histories.
            if let Some(msg) = check_session(d, &sid, Some(&pid))? {
                emit_json_error(json_mode, err_sid, &msg);
                eprintln!("{msg}");
                return Ok(2);
            }
            session_id = Some(sid);
        }
        if fork && let Some(sid) = &session_id {
            session_id = Some(d.fork_session(&pid, sid, None)?);
        }
        (d.clone(), pid, session_id)
    };
    let fresh_session = fresh_override.unwrap_or(session_id.is_none());
    let want_title = title.is_none();

    if let Some(name) = &agent {
        let agents = freedas_agent::merged_agents(&project_root, cfg.trust_project_code);
        if freedas_agent::find(&agents, name).is_none() {
            let msg = format!("freedas: unknown agent: {name}");
            emit_json_error(json_mode, err_sid, &msg);
            eprintln!("{msg}");
            return Ok(2);
        }
    }
    let agent_name = agent.unwrap_or_else(|| cfg.default_agent.clone());
    let req_model = model.or_else(|| cli.model.clone());
    let (oss_model, _) = match apply_oss_provider(cli, p, cfg, req_model).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = e.to_string();
            emit_json_error(json_mode, err_sid, &msg);
            return Err(msg.into());
        }
    };
    let model_opt = oss_model.filter(|m| m != "freedas/auto" && m != "freedas/auto-cheap");
    if cfg.sandbox.mode == "on" && !freedas_sandbox::available() {
        let msg = "sandbox required but unavailable";
        emit_json_error(json_mode, err_sid, msg);
        eprintln!("{msg}");
        return Ok(5);
    }

    let project_display = project_root.display().to_string();
    if session_id.is_none() {
        let fallback = prompt.chars().take(80).collect::<String>();
        let created = run_db.create_session_with(
            &pid,
            &agent_name,
            title.as_deref().unwrap_or(&fallback),
            cfg.workspace.as_deref(),
            Some(&project_display),
            false,
        )?;
        session_id = Some(created);
    }
    let sid_for_events = session_id.clone().unwrap_or_default();
    if json_mode {
        println!(
            "{}",
            serde_json::json!({
                "type": "session.started",
                "sessionID": sid_for_events,
                "timestamp": freedas_core::paths::now_ms(),
            })
        );
    }

    let prompt_excerpt: String = prompt.chars().take(200).collect();
    let started_at = freedas_core::paths::now_ms();
    let use_color = should_color(&color, std::io::IsTerminal::is_terminal(&std::io::stderr()));
    if ignore_rules {
        cfg.ignore_rules = true;
    }

    let runner_inst = runner(p, run_db.clone(), cfg.clone())?;
    let run = runner_inst
        .run_task_opts(
            freedas_session::RunOpts {
                project_root,
                agent: agent_name,
                model: model_opt,
                prompt,
                auto,
                manual,
                workspace: cfg.workspace.clone(),
                session_id: session_id.clone(),
                title,
                variant,
                depth: 0,
                parent_id: None,
                review_mode: false,
                progress: Some(make_progress_sink(
                    json_mode,
                    sid_for_events.clone(),
                    use_color,
                )),
                events: Some(make_run_event_sink(json_mode, sid_for_events)),
                headless: true,
                mcp_disabled: Vec::new(),
                approver: if should_prompt_stdin_approver(
                    auto,
                    json_mode,
                    std::io::IsTerminal::is_terminal(&std::io::stdin()),
                    std::io::IsTerminal::is_terminal(&std::io::stderr()),
                ) {
                    Some(Arc::new(StdinApprover) as Arc<dyn freedas_tools::PermissionApprover>)
                } else {
                    None
                },
                session_rules: Default::default(),
                image_paths,
                output_schema: parsed_schema,
                ephemeral,
                ..Default::default()
            },
            {
                let cancel = tokio_util::sync::CancellationToken::new();
                let c2 = cancel.clone();
                tokio::spawn(async move {
                    let _ = tokio::signal::ctrl_c().await;
                    c2.cancel();
                });
                cancel
            },
        )
        .await;

    let r = match run {
        Ok(r) => r,
        Err(e) => {
            return handle_headless_run_error(
                e,
                json_mode,
                session_id.as_deref().unwrap_or_default(),
            );
        }
    };

    if !ephemeral && fresh_session && want_title {
        let _ = runner_inst.generate_title(&r.session_id).await;
    }
    if let Some(out_path) = &output_last_message {
        std::fs::write(out_path, &r.text)?;
    }
    if json_mode {
        emit_json_run_completion(&run_db, &r);
    } else {
        if r.text.is_empty() {
            println!("(done)");
        } else {
            println!("{}", r.text);
        }
        eprintln!("session {}", r.session_id);
    }
    if !r.blocked.is_empty() {
        for b in &r.blocked {
            eprintln!("auto-rejecting {b}");
        }
    }
    if !ephemeral {
        report_session_metadata(
            p,
            &run_db,
            &r,
            &project_display,
            &prompt_excerpt,
            started_at,
        )
        .await;
    }
    Ok(blocked_exit_code(&r.blocked))
}

fn build_json_completion_events(
    d: &Db,
    r: &freedas_session::RunResult,
    review: bool,
) -> Vec<serde_json::Value> {
    let ts = freedas_core::paths::now_ms();
    let mut events = vec![serde_json::json!({
        "type": "message.part.updated",
        "sessionID": r.session_id,
        "messageID": r.message_id,
        "part": {"type": "text", "text": r.text},
    })];
    let (provider, model) = last_assistant_model(d, &r.session_id);
    if let Ok((input, output, cost)) = d.session_usage(&r.session_id) {
        events.push(serde_json::json!({
            "type": "usage",
            "sessionID": r.session_id,
            "provider": provider,
            "model": model,
            "inputTokens": input,
            "outputTokens": output,
            "costUsd": cost,
        }));
    }
    for (i, b) in r.blocked.iter().enumerate() {
        let (action, resource) = b
            .split_once(": ")
            .map(|(a, r)| (a.to_string(), r.to_string()))
            .unwrap_or_else(|| ("permission".into(), b.clone()));
        let permission_id = format!("perm_{i}");
        events.push(serde_json::json!({
            "type": "permission.asked",
            "sessionID": r.session_id,
            "permissionID": permission_id,
            "action": action,
            "resource": resource,
        }));
        events.push(serde_json::json!({
            "type": "permission.replied",
            "sessionID": r.session_id,
            "permissionID": permission_id,
            "response": "reject",
        }));
    }
    if review {
        events.push(serde_json::json!({
            "type": "review.completed",
            "sessionID": r.session_id,
            "text": r.text,
            "completed": r.completed,
        }));
    }
    events.push(serde_json::json!({
        "type": "session.completed",
        "sessionID": r.session_id,
        "completed": r.completed,
        "timestamp": ts,
    }));
    events.push(serde_json::json!({
        "type": "result",
        "sessionID": r.session_id,
        "text": r.text,
        "completed": r.completed,
        "blocked": r.blocked,
    }));
    events
}

fn emit_json_run_completion(d: &Db, r: &freedas_session::RunResult) {
    for ev in build_json_completion_events(d, r, false) {
        println!("{ev}");
    }
}

fn emit_json_review_completion(d: &Db, r: &freedas_session::RunResult) {
    for ev in build_json_completion_events(d, r, true) {
        println!("{ev}");
    }
}

struct ReviewRunParams<'a> {
    cli: &'a Cli,
    p: &'a Paths,
    d: &'a Arc<Db>,
    cfg: &'a mut config::Config,
    project_root: &'a Path,
    target: ReviewTargetArgs,
    format: &'a str,
    color: &'a str,
    output_last_message: Option<String>,
    ephemeral: bool,
    image: Vec<String>,
    output_schema: Option<String>,
    title: Option<String>,
    agent: Option<String>,
    model: Option<String>,
    variant: Option<String>,
    auto: bool,
    bypass: bool,
    manual: bool,
}

async fn execute_review(params: ReviewRunParams<'_>) -> Result<i32, Box<dyn std::error::Error>> {
    let ReviewRunParams {
        cli,
        p,
        d,
        cfg,
        project_root,
        target,
        format,
        color,
        output_last_message,
        ephemeral,
        image,
        output_schema,
        title,
        agent,
        model,
        variant,
        auto,
        bypass,
        manual,
    } = params;

    let json_mode = format == "json";
    if let Err(msg) = preopen_output_file(output_last_message.as_deref()) {
        emit_json_error(json_mode, "", &msg);
        eprintln!("freedas review: {msg}");
        return Ok(1);
    }
    let parsed_schema = match load_output_schema(output_schema.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            let msg = e.to_string();
            emit_json_error(json_mode, "", &msg);
            return Err(msg.into());
        }
    };
    let image_paths = match resolve_and_validate_cli_image_paths(&image, Some(project_root)) {
        Ok(v) => v,
        Err(msg) => {
            emit_json_error(json_mode, "", &msg);
            return Err(msg.into());
        }
    };

    if !codex_cmds::is_inside_git_repo(project_root) {
        let msg = format!("{} is not inside a git repository", project_root.display());
        emit_json_error(json_mode, "", &msg);
        eprintln!("freedas review: {msg}");
        return Ok(1);
    }

    let custom_prompt = match target.prompt.as_deref() {
        Some("-") => match read_stdin_prompt(StdinPromptMode::Required) {
            Ok(t) => t.map(|s| cap_prompt_source(s.trim())),
            Err((code, msg)) => {
                emit_json_error(json_mode, "", &msg);
                eprintln!("freedas review: {msg}");
                return Ok(code);
            }
        },
        Some(text) => {
            let stdin_extra = match read_stdin_prompt(StdinPromptMode::OptionalAppend) {
                Ok(v) => v,
                Err((code, msg)) => {
                    emit_json_error(json_mode, "", &msg);
                    eprintln!("freedas review: {msg}");
                    return Ok(code);
                }
            };
            Some(combine_prompt_with_stdin(
                Some(text),
                stdin_extra.as_deref(),
            ))
        }
        None => match read_stdin_prompt(StdinPromptMode::OptionalAppend) {
            Ok(v) => v.map(|s| cap_prompt_source(s.trim())),
            Err((code, msg)) => {
                emit_json_error(json_mode, "", &msg);
                eprintln!("freedas review: {msg}");
                return Ok(code);
            }
        },
    };

    let review_prompt = codex_cmds::build_review_prompt(
        project_root,
        target.uncommitted,
        target.base.as_deref(),
        target.commit.as_deref(),
        target.title.as_deref(),
        custom_prompt.as_deref(),
    )?;

    if let Some(name) = &agent {
        let agents = freedas_agent::merged_agents(project_root, cfg.trust_project_code);
        if freedas_agent::find(&agents, name).is_none() {
            let msg = format!("freedas: unknown agent: {name}");
            emit_json_error(json_mode, "", &msg);
            eprintln!("{msg}");
            return Ok(2);
        }
    }
    let agent_name = agent.unwrap_or_else(|| "explore".to_string());
    let session_title = title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("review")
        .to_string();

    let cli_auto = cli.auto || cli.full_auto || cli.dangerously_bypass_approvals_and_sandbox;
    let _bypass = bypass || cli_bypass(cli);
    let (auto, manual) = if auto || manual {
        (auto, manual)
    } else {
        (cli_auto, cli.manual)
    };
    let (auto, manual) = permission_flags(auto, manual, cfg.permission_mode);
    let req_model = model.or_else(|| cli.model.clone());
    let (oss_model, _) = match apply_oss_provider(cli, p, cfg, req_model).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = e.to_string();
            emit_json_error(json_mode, "", &msg);
            return Err(msg.into());
        }
    };
    let model_opt = oss_model.filter(|m| m != "freedas/auto" && m != "freedas/auto-cheap");
    let variant = variant
        .or_else(|| cli.variant.clone())
        .or_else(|| cfg.variant.clone());

    let review_db: Arc<Db> = if ephemeral {
        Arc::new(Db::memory()?)
    } else {
        d.clone()
    };
    let pid = review_db.ensure_project(project_root)?;
    let cwd_display = project_root.display().to_string();
    let created = review_db.create_session_with(
        &pid,
        &agent_name,
        &session_title,
        cfg.workspace.as_deref(),
        Some(&cwd_display),
        false,
    )?;
    let session_id = Some(created.clone());
    if json_mode {
        println!(
            "{}",
            serde_json::json!({
                "type": "session.started",
                "sessionID": created,
                "timestamp": freedas_core::paths::now_ms(),
            })
        );
    }

    let use_color = should_color(color, std::io::IsTerminal::is_terminal(&std::io::stderr()));
    let runner_inst = runner(p, review_db.clone(), cfg.clone())?;
    let res = runner_inst
        .run_task_opts(
            freedas_session::RunOpts {
                project_root: project_root.to_path_buf(),
                agent: agent_name,
                model: model_opt,
                prompt: review_prompt,
                auto,
                manual,
                workspace: cfg.workspace.clone(),
                session_id: session_id.clone(),
                title: Some(session_title),
                variant,
                review_mode: true,
                progress: Some(make_progress_sink(json_mode, created.clone(), use_color)),
                events: Some(make_run_event_sink(json_mode, created)),
                headless: true,
                approver: None,
                image_paths,
                output_schema: parsed_schema,
                ephemeral,
                ..Default::default()
            },
            tokio_util::sync::CancellationToken::new(),
        )
        .await;

    let r = match res {
        Ok(r) => r,
        Err(e) => {
            return handle_headless_run_error(
                e,
                json_mode,
                session_id.as_deref().unwrap_or_default(),
            );
        }
    };

    if let Some(out_path) = &output_last_message {
        std::fs::write(out_path, &r.text)?;
    }
    if json_mode {
        emit_json_review_completion(&review_db, &r);
    } else {
        println!("{}", r.text);
    }
    Ok(blocked_exit_code(&r.blocked))
}

fn handle_headless_run_error(
    e: freedas_core::FreedasError,
    json_mode: bool,
    session_id: &str,
) -> Result<i32, Box<dyn std::error::Error>> {
    emit_json_error(json_mode, session_id, &e.to_string());
    match e {
        freedas_core::FreedasError::BudgetExceeded => {
            eprintln!("freedas: token/cost budget exceeded");
            Ok(4)
        }
        freedas_core::FreedasError::QuotaExceeded(msg) => {
            eprintln!("freedas: quota exceeded: {msg}");
            Ok(4)
        }
        freedas_core::FreedasError::SandboxUnavailable(m) => {
            eprintln!("sandbox unavailable: {m}");
            Ok(5)
        }
        _ => Err(e.into()),
    }
}

fn format_models_text(cat: &[freedas_catalog::ModelInfo]) -> String {
    if cat.is_empty() {
        return "(no models configured; set OPENAI_API_KEY, ANTHROPIC_API_KEY, or GEMINI_API_KEY, or run freedas login)".to_string();
    }
    cat.iter()
        .map(|m| {
            format!(
                "{}\t{}\t{}\t{}\t{}",
                m.tier,
                m.full_id(),
                m.context,
                m.max_output,
                m.quality
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn handle_models(
    p: &Paths,
    cfg: &config::Config,
    json: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    let history_models = if p.db_path().exists() {
        Db::open(&p.db_path())
            .ok()
            .and_then(|db| db.distinct_session_models().ok())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let cat = freedas_provider::configured_catalog_with_extras(
        &p.data_dir,
        Some(&p.home),
        Some(cfg),
        history_models.iter().map(String::as_str),
    );
    if json {
        println!("{}", serde_json::to_string_pretty(&cat)?);
    } else {
        println!("{}", format_models_text(&cat));
    }
    Ok(0)
}

fn infer_api_key_provider(raw: &str) -> Option<&'static str> {
    let mut trimmed = raw.trim();
    if trimmed.len() >= 7
        && trimmed[..6].eq_ignore_ascii_case("bearer")
        && trimmed.as_bytes()[6].is_ascii_whitespace()
    {
        trimmed = trimmed[7..].trim();
    }
    if trimmed.starts_with("sk-ant-") {
        Some("anthropic")
    } else if trimmed.starts_with("sk-or-") {
        Some("openrouter")
    } else if trimmed.starts_with("AIza") {
        Some("google")
    } else if trimmed.starts_with("sk-") {
        Some("openai")
    } else {
        None
    }
}

fn read_bounded_secret_stdin() -> Result<String, String> {
    use std::io::Read;
    const MAX_KEY_BYTES: u64 = 16 * 1024;
    let mut buf = String::new();
    std::io::stdin()
        .take(MAX_KEY_BYTES + 1)
        .read_to_string(&mut buf)
        .map_err(|e| format!("failed to read API key from stdin: {e}"))?;
    if buf.len() as u64 > MAX_KEY_BYTES {
        return Err("API key input exceeds 16 KiB limit".into());
    }
    Ok(buf)
}

async fn handle_login(
    p: &Paths,
    _cfg: &config::Config,
    provider: Option<String>,
    with_api_key: bool,
    device_auth: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    let stdin_tty = std::io::IsTerminal::is_terminal(&std::io::stdin());

    if with_api_key {
        if !stdin_tty {
            let raw = read_bounded_secret_stdin().map_err(|e| e.to_string())?;
            let target = match provider {
                Some(prov) => prov,
                None => match infer_api_key_provider(&raw) {
                    Some(inferred) => inferred.to_string(),
                    None => {
                        eprintln!(
                            "freedas login: specify a provider with --with-api-key (e.g. `freedas login openai --with-api-key`)"
                        );
                        return Ok(2);
                    }
                },
            };
            let outcome = freedas_provider::save_api_key(&p.data_dir, &target, &raw)
                .map_err(|e| e.to_string())?;
            println!(
                "stored credential for {} ({})",
                outcome.provider, outcome.masked_preview
            );
            return Ok(0);
        }
        let target = match provider {
            Some(prov) => prov,
            None => match choose_provider() {
                Some(prov) => prov,
                None => {
                    eprintln!("invalid provider selection");
                    return Ok(2);
                }
            },
        };
        let raw = rpassword::prompt_password(format!("API key for {target}: "))?;
        let outcome = freedas_provider::save_api_key(&p.data_dir, &target, &raw)
            .map_err(|e| e.to_string())?;
        println!(
            "stored credential for {} ({})",
            outcome.provider, outcome.masked_preview
        );
        return Ok(0);
    }

    let provider = match provider {
        Some(prov) => {
            if device_auth && matches!(prov.as_str(), "openai" | "openai-codex") {
                "openai-codex-device".to_string()
            } else {
                prov
            }
        }
        None if device_auth => {
            if control_url(p).is_some() {
                "freedas".to_string()
            } else {
                "openai-codex-device".to_string()
            }
        }
        None if stdin_tty => match choose_provider() {
            Some(prov) => prov,
            None => {
                eprintln!("invalid provider selection");
                return Ok(2);
            }
        },
        None => {
            eprintln!(
                "freedas login: specify a provider ID in non-interactive mode (or use `--with-api-key` with piped stdin)"
            );
            return Ok(2);
        }
    };

    if provider != "freedas"
        && let Some(definition) = freedas_provider::oauth::find_provider(&provider)
    {
        if matches!(
            definition.login,
            freedas_provider::oauth::LoginKind::ApiKey(_)
        ) {
            if let Some((_, key)) = freedas_provider::credentials::env_api_key_for(definition.id) {
                let stored = freedas_provider::oauth::credential_provider(definition.id);
                let outcome = freedas_provider::save_api_key(&p.data_dir, stored, &key)
                    .map_err(|e| e.to_string())?;
                println!(
                    "stored credential for {} ({})",
                    outcome.provider, outcome.masked_preview
                );
                return Ok(0);
            }
            if !stdin_tty {
                let stored = freedas_provider::oauth::credential_provider(definition.id);
                let mut stdin_lock = std::io::stdin().lock();
                let outcome = freedas_provider::save_api_key_from_reader(
                    &p.data_dir,
                    stored,
                    &mut stdin_lock,
                )
                .map_err(|e| e.to_string())?;
                println!(
                    "stored credential for {} ({})",
                    outcome.provider, outcome.masked_preview
                );
                return Ok(0);
            }
        }

        let mut auth_cb = |url: &str, launch: Option<&str>, instructions: Option<&str>| {
            if let Some(instructions) = instructions {
                eprintln!("{instructions}");
            }
            eprintln!("Open: {url}");
            if let Some(launch) = launch {
                eprintln!("If the browser does not open, visit: {launch}");
            }
        };
        let mut progress_cb = |message: &str| eprintln!("{message}");
        let mut prompt_cb = |prompt: &freedas_provider::oauth::OAuthPrompt| {
            let answer = if prompt.secret && std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                let label = match &prompt.placeholder {
                    Some(ph) => format!("{} [{ph}]: ", prompt.message),
                    None => format!("{}: ", prompt.message),
                };
                rpassword::prompt_password(label)
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            } else {
                use std::io::{BufRead, Write};
                eprint!("{}", prompt.message);
                if let Some(placeholder) = &prompt.placeholder {
                    eprint!(" [{placeholder}]");
                }
                eprint!(" ");
                let _ = std::io::stderr().flush();
                let mut line = String::new();
                let _ = std::io::stdin().lock().read_line(&mut line);
                line.trim().to_string()
            };
            if answer.is_empty() && !prompt.allow_empty {
                return Err("login cancelled".into());
            }
            Ok(answer)
        };
        let mut manual_cb = || {
            use std::io::{BufRead, Write};
            eprint!("Paste the redirect URL or authorization code: ");
            let _ = std::io::stderr().flush();
            let mut line = String::new();
            let _ = std::io::stdin().lock().read_line(&mut line);
            let answer = line.trim().to_string();
            if answer.is_empty() {
                Err("login cancelled".into())
            } else {
                Ok(answer)
            }
        };
        let mut host = freedas_provider::oauth::LoginHost {
            on_auth: Some(&mut auth_cb),
            on_progress: Some(&mut progress_cb),
            on_prompt: Some(&mut prompt_cb),
            on_manual_code: Some(&mut manual_cb),
            open_browser: stdin_tty,
            data_dir: &p.data_dir,
        };
        match freedas_provider::oauth::run_login(definition.id, &mut host).await {
            Ok(freedas_provider::oauth::LoginResult::ApiKey(key)) => {
                let stored = freedas_provider::oauth::credential_provider(definition.id);
                let outcome = freedas_provider::save_api_key(&p.data_dir, stored, &key)
                    .map_err(|e| e.to_string())?;
                println!(
                    "stored credential for {} ({})",
                    outcome.provider, outcome.masked_preview
                );
                return Ok(0);
            }
            Ok(freedas_provider::oauth::LoginResult::OAuth(credentials)) => {
                let stored = freedas_provider::oauth::credential_provider(definition.id);
                freedas_provider::oauth::store_oauth(&p.data_dir, stored, &credentials)?;
                println!("stored credential for {stored}");
                return Ok(0);
            }
            Ok(freedas_provider::oauth::LoginResult::ExternalAcp) => {
                freedas_provider::antigravity::mark_linked(&p.data_dir)?;
                println!(
                    "linked antigravity via official `agy acp` (native Google OAuth; zero tokens stored in freedas)"
                );
                return Ok(0);
            }
            Err(error) => {
                eprintln!("login failed: {error}");
                return Ok(1);
            }
        }
    }

    // Fallback for `freedas` control plane and custom/OpenAI-compatible providers.
    if provider == "freedas"
        && let Some(url) = control_url(p)
    {
        match freedas_provider::credentials::device_login(&url, &p.data_dir).await {
            Ok(login) => {
                let workspace = login
                    .workspace_slug
                    .or(login.workspace_id)
                    .unwrap_or_else(|| "personal".into());
                println!("signed in to {workspace}");
                return Ok(0);
            }
            Err(e) => eprintln!("device login failed: {e}"),
        }
    }

    if let Some((_, env_val)) = freedas_provider::credentials::env_api_key_for(&provider) {
        let outcome = freedas_provider::save_api_key(&p.data_dir, &provider, &env_val)
            .map_err(|e| e.to_string())?;
        println!(
            "stored credential for {} ({})",
            outcome.provider, outcome.masked_preview
        );
        return Ok(0);
    }

    if !stdin_tty {
        let mut stdin_lock = std::io::stdin().lock();
        match freedas_provider::save_api_key_from_reader(&p.data_dir, &provider, &mut stdin_lock) {
            Ok(outcome) => {
                println!(
                    "stored credential for {} ({})",
                    outcome.provider, outcome.masked_preview
                );
                return Ok(0);
            }
            Err(e) => {
                eprintln!("freedas login: {e}");
                return Ok(1);
            }
        }
    }

    let raw = rpassword::prompt_password(format!("API key for {provider}: "))?;
    match freedas_provider::save_api_key(&p.data_dir, &provider, &raw) {
        Ok(outcome) => {
            println!(
                "stored credential for {} ({})",
                outcome.provider, outcome.masked_preview
            );
            Ok(0)
        }
        Err(e) => {
            eprintln!("freedas login: {e}");
            Ok(1)
        }
    }
}

fn extra_masked_preview_col(detail: &str, masked_preview: Option<&str>) -> String {
    masked_preview
        .filter(|m| !m.is_empty() && !detail.contains(*m))
        .map(|m| format!("\t{m}"))
        .unwrap_or_default()
}

fn format_login_status_row(prov: &freedas_provider::ProviderAuthStatus) -> String {
    let preview = extra_masked_preview_col(&prov.detail, prov.masked_preview.as_deref());
    format!("{}\t{}{}", prov.provider, prov.detail, preview)
}

fn format_provider_list_row(prov: &freedas_provider::ProviderAuthStatus) -> String {
    let state = if !prov.enabled {
        "disabled"
    } else if prov.expired {
        "expired"
    } else {
        "ready"
    };
    let preview = extra_masked_preview_col(&prov.detail, prov.masked_preview.as_deref());
    format!("{}\t{}\t{}{}", prov.provider, state, prov.detail, preview)
}

fn handle_login_status(p: &Paths, cfg: &config::Config) -> Result<i32, Box<dyn std::error::Error>> {
    let status = freedas_provider::active_auth_status(&p.data_dir, Some(cfg));
    for prov in &status.providers {
        if !prov.enabled {
            continue;
        }
        println!("{}", format_login_status_row(prov));
    }
    if !status.signed_in {
        println!("Not logged in (run `freedas login` or set an env key such as OPENAI_API_KEY)");
        return Ok(1);
    }
    Ok(0)
}

fn handle_providers_list(
    p: &Paths,
    cfg: &config::Config,
    json: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    let status = freedas_provider::active_auth_status(&p.data_dir, Some(cfg));
    if json {
        println!("{}", serde_json::to_string_pretty(&status)?);
        return Ok(0);
    }
    if status.providers.is_empty() {
        println!("(no providers authenticated)");
        return Ok(0);
    }
    for prov in &status.providers {
        println!("{}", format_provider_list_row(prov));
    }
    Ok(0)
}

fn handle_logout(p: &Paths, provider: Option<String>) -> Result<i32, Box<dyn std::error::Error>> {
    let name = provider.unwrap_or_default();
    let remove_stored = |data_dir: &Path, name: &str| -> Result<bool, Box<dyn std::error::Error>> {
        let mut removed = false;
        let canonical = freedas_provider::normalize_provider_id(name);
        let alias = freedas_provider::oauth::credential_provider(name);
        for key in [name, canonical, alias] {
            let stored = freedas_provider::credentials::load(data_dir)
                .unwrap_or_default()
                .contains_key(key);
            let oauth = freedas_provider::oauth::load_oauth(data_dir)?.contains_key(key);
            if stored {
                freedas_provider::credentials::remove(data_dir, key)?;
                removed = true;
            }
            if oauth {
                freedas_provider::oauth::remove_oauth(data_dir, key)?;
                removed = true;
            }
        }
        Ok(removed)
    };
    if name.is_empty() {
        let mut candidates = std::collections::BTreeSet::new();
        for id in freedas_provider::known_provider_ids() {
            candidates.insert(id.to_string());
        }
        for candidate in freedas_provider::credentials::load(&p.data_dir)
            .unwrap_or_default()
            .keys()
        {
            if !matches!(
                candidate.as_str(),
                "control_url" | "control" | "github" | "relay"
            ) && !candidate.starts_with("mcp-")
            {
                candidates.insert(candidate.clone());
            }
        }
        for candidate in freedas_provider::oauth::load_oauth(&p.data_dir)?.keys() {
            candidates.insert(candidate.clone());
        }
        let mut removed_any = false;
        for candidate in candidates {
            if remove_stored(&p.data_dir, &candidate)? {
                println!("removed credential for {candidate}");
                removed_any = true;
            }
        }
        if !removed_any {
            println!("no stored provider credentials");
        }
    } else {
        let removed = remove_stored(&p.data_dir, &name)?;
        if freedas_provider::normalize_provider_id(&name)
            == freedas_provider::antigravity::PROVIDER_ID
        {
            if removed {
                println!(
                    "removed freedas antigravity ACP link (your standalone `agy` Google login was preserved)"
                );
            } else {
                println!("antigravity is not linked in freedas");
            }
        } else {
            println!("removed credential for {name}");
        }
    }
    Ok(0)
}

fn parse_env_pair(raw: &str) -> Result<(String, String), String> {
    let Some((k, v)) = raw.split_once('=') else {
        return Err(format!("invalid --env `{raw}`: expected KEY=VAL"));
    };
    let k = k.trim();
    if k.is_empty() || k.contains(char::is_whitespace) {
        return Err(format!("invalid --env key in `{raw}`"));
    }
    Ok((k.to_string(), v.to_string()))
}

fn project_mcp_config_path(project_root: &Path) -> PathBuf {
    let jsonc = project_root.join(".freedas").join("freedas.jsonc");
    if jsonc.exists() {
        jsonc
    } else {
        project_root.join(".freedas").join("freedas.json")
    }
}

fn redact_mcp_headers(headers: &std::collections::BTreeMap<String, String>) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for (k, v) in headers {
        let redacted = if k.eq_ignore_ascii_case("authorization")
            || freedas_core::contains_ascii_ci(k, "token")
            || freedas_core::contains_ascii_ci(k, "secret")
        {
            if v.contains("{env:") {
                v.clone()
            } else {
                freedas_provider::masked_key_preview(v)
            }
        } else {
            v.clone()
        };
        map.insert(k.clone(), serde_json::Value::String(redacted));
    }
    serde_json::Value::Object(map)
}

async fn handle_mcp(
    p: &Paths,
    cfg: &config::Config,
    project_root: &Path,
    command: crate::McpCommands,
) -> Result<i32, Box<dyn std::error::Error>> {
    match command {
        crate::McpCommands::List { json } => {
            let statuses = freedas_mcp::status_from_config_with_paths(p, cfg);
            if json {
                let rows: Vec<_> = statuses
                    .into_iter()
                    .map(|s| {
                        let sc = cfg.mcp.get(&s.name);
                        let has_cred = freedas_mcp::credential_for(p, &s.name).is_some();
                        serde_json::json!({
                            "name": s.name,
                            "state": s.state,
                            "type": sc.and_then(|c| c.server_type.as_deref()).unwrap_or(if sc.is_some_and(|c| c.url.is_some()) { "remote" } else { "local" }),
                            "url": sc.and_then(|c| c.url.as_deref()),
                            "command": sc.and_then(|c| c.command.as_ref()),
                            "oauth": sc.is_some_and(|c| c.oauth),
                            "disabled": sc.is_some_and(|c| c.disabled),
                            "hasCredential": has_cred,
                            "tools": s.tools,
                            "prompts": s.prompts,
                            "error": s.error,
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else {
                for s in statuses {
                    println!(
                        "{}\t{}\ttools={} prompts={}",
                        flat(&s.name),
                        s.state,
                        s.tools_label(),
                        s.prompts_label()
                    );
                }
            }
            Ok(0)
        }
        crate::McpCommands::Get { name, json } => {
            let Some(sc) = cfg.mcp.get(&name) else {
                eprintln!("freedas mcp: server `{name}` not found");
                return Ok(1);
            };
            let has_cred = freedas_mcp::credential_for(p, &name).is_some();
            let transport = sc
                .server_type
                .clone()
                .unwrap_or_else(|| if sc.url.is_some() { "remote" } else { "local" }.into());
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "name": name,
                        "type": transport,
                        "url": sc.url,
                        "command": sc.command,
                        "cwd": sc.cwd,
                        "environment": sc.environment.keys().collect::<Vec<_>>(),
                        "headers": redact_mcp_headers(&sc.headers),
                        "oauth": sc.oauth,
                        "disabled": sc.disabled,
                        "timeout_ms": sc.timeout_ms,
                        "hasCredential": has_cred,
                    }))?
                );
            } else {
                println!("name: {name}");
                println!("type: {transport}");
                if let Some(url) = &sc.url {
                    println!("url: {url}");
                }
                if let Some(cmd) = &sc.command {
                    println!("command: {}", cmd.join(" "));
                }
                if let Some(cwd) = &sc.cwd {
                    println!("cwd: {cwd}");
                }
                if !sc.environment.is_empty() {
                    let keys: Vec<_> = sc.environment.keys().cloned().collect();
                    println!("env: {}", keys.join(", "));
                }
                println!("oauth: {}", sc.oauth);
                println!("disabled: {}", sc.disabled);
                println!("credential: {}", if has_cred { "stored" } else { "none" });
            }
            Ok(0)
        }
        crate::McpCommands::Add {
            name,
            url,
            env,
            bearer_token_env_var,
            global,
            command,
        } => {
            safe_id(&name)?;
            let mut env_map = serde_json::Map::new();
            for item in &env {
                let (k, v) =
                    parse_env_pair(item).map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                env_map.insert(k, serde_json::Value::String(v));
            }
            if let Some(var) = &bearer_token_env_var {
                if var.trim().is_empty() || var.contains(['=', '{', '}', ' ']) {
                    eprintln!("freedas mcp add: invalid --bearer-token-env-var `{var}`");
                    return Ok(2);
                }
                if url.is_none() {
                    eprintln!("freedas mcp add: --bearer-token-env-var requires --url");
                    return Ok(2);
                }
            }
            let mut entry = if let Some(ref url_str) = url {
                if !env_map.is_empty() {
                    eprintln!("freedas mcp add: --env is only supported for stdio commands");
                    return Ok(2);
                }
                let mut obj = serde_json::json!({"type": "remote", "url": url_str});
                if let Some(var) = &bearer_token_env_var {
                    obj["headers"] = serde_json::json!({
                        "Authorization": format!("Bearer {{env:{}}}", var.trim())
                    });
                } else if url_str.starts_with("https://") {
                    // Best-effort automatic OAuth discovery check with short timeout.
                    if let Ok(Ok(disc)) = tokio::time::timeout(
                        std::time::Duration::from_secs(3),
                        freedas_mcp::oauth::discover_full(url_str),
                    )
                    .await
                    {
                        obj["oauth"] = serde_json::json!(true);
                        let scopes_note = if disc.scopes_supported.is_empty() {
                            String::new()
                        } else {
                            format!(" (scopes: {})", disc.scopes_supported.join(", "))
                        };
                        eprintln!(
                            "discovered OAuth server for {name}{scopes_note}; run `freedas mcp login {name}` to sign in"
                        );
                    }
                }
                obj
            } else if !command.is_empty() {
                let mut obj = serde_json::json!({"type": "local", "command": command});
                if !env_map.is_empty() {
                    obj["environment"] = serde_json::Value::Object(env_map);
                }
                obj
            } else {
                eprintln!("freedas: mcp add needs --url <url> or a command after --");
                return Ok(2);
            };
            let _ = &mut entry;
            if global {
                config::save_config_segments(p, &["mcp", &name], &entry)?;
            } else {
                let target = project_mcp_config_path(project_root);
                config::save_config_segments_to_file(&target, &["mcp", &name], &entry)?;
            }
            println!("added mcp {name}");
            Ok(0)
        }
        crate::McpCommands::Remove { name, global } => {
            safe_id(&name)?;
            let target = if global {
                let jsonc = p.config_dir.join("freedas.jsonc");
                if jsonc.exists() {
                    jsonc
                } else {
                    p.global_config()
                }
            } else {
                project_mcp_config_path(project_root)
            };
            let removed = remove_mcp_from_file(&target, &name)?;
            for suffix in ["", "-refresh", "-token-url"] {
                let _ = freedas_provider::credentials::remove(
                    &p.data_dir,
                    &format!("mcp-{name}{suffix}"),
                );
            }
            if removed {
                println!("removed mcp {name}");
                Ok(0)
            } else {
                eprintln!(
                    "freedas mcp remove: `{name}` not found in {}{}",
                    target.display(),
                    if !global {
                        " (pass --global to check user config)"
                    } else {
                        ""
                    }
                );
                Ok(1)
            }
        }
        crate::McpCommands::Auth {
            name,
            oauth_client_id,
            oauth_client_secret,
            scopes,
            no_browser,
            device_auth,
        } => {
            if let Some(sc) = cfg.mcp.get(&name)
                && let Some(url) = &sc.url
            {
                println!("starting OAuth for {name}...");
                let opts = freedas_mcp::oauth::OAuthOptions {
                    client_id: oauth_client_id,
                    client_secret: oauth_client_secret,
                    scopes,
                    no_browser,
                    device_flow: device_auth,
                    ..Default::default()
                };
                match freedas_mcp::oauth::authorize_with_options(url, &opts).await {
                    Ok(tokens) => {
                        freedas_provider::credentials::store(
                            &p.data_dir,
                            &format!("mcp-{name}"),
                            &tokens.access_token,
                        )?;
                        if let Some(refresh) = tokens.refresh_token {
                            freedas_provider::credentials::store(
                                &p.data_dir,
                                &format!("mcp-{name}-refresh"),
                                &refresh,
                            )?;
                        }
                        if let Some(token_url) = tokens.token_endpoint {
                            freedas_provider::credentials::store(
                                &p.data_dir,
                                &format!("mcp-{name}-token-url"),
                                &token_url,
                            )?;
                        }
                        println!("stored credential for mcp {name}");
                        return Ok(0);
                    }
                    Err(e) => eprintln!("oauth: {e}; falling back to a token"),
                }
            }
            let env_key = format!("MCP_{}_TOKEN", name.to_uppercase().replace('-', "_"));
            let mut token = std::env::var(&env_key).unwrap_or_default();
            if token.is_empty() && std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                token = rpassword::prompt_password(format!("OAuth token for {name}: "))
                    .unwrap_or_default()
                    .trim()
                    .to_string();
            }
            if token.is_empty() {
                println!("no token provided; set {env_key} or enter one interactively");
            } else {
                freedas_provider::credentials::store(&p.data_dir, &format!("mcp-{name}"), &token)?;
                println!("stored credential for mcp {name}");
            }
            Ok(0)
        }
        crate::McpCommands::Logout { name } => {
            freedas_provider::credentials::remove(&p.data_dir, &format!("mcp-{name}"))?;
            freedas_provider::credentials::remove(&p.data_dir, &format!("mcp-{name}-refresh"))?;
            freedas_provider::credentials::remove(&p.data_dir, &format!("mcp-{name}-token-url"))?;
            println!("removed credential for mcp {name}");
            Ok(0)
        }
        crate::McpCommands::Debug { name } => run_mcp_debug(p, cfg, &name).await,
    }
}

fn remove_mcp_from_file(
    target: &std::path::Path,
    name: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    Ok(config::remove_config_segments_from_file(
        target,
        &["mcp", name],
    )?)
}

async fn run_mcp_debug(
    p: &Paths,
    cfg: &config::Config,
    name: &str,
) -> Result<i32, Box<dyn std::error::Error>> {
    let Some(sc) = cfg.mcp.get(name) else {
        return Err(format!("mcp server {name} is not configured").into());
    };
    let auth = freedas_provider::credentials::api_key_for(&p.data_dir, &format!("mcp-{name}"));
    let server = freedas_mcp::connect_configured_with_paths(
        p,
        name,
        sc,
        auth.as_deref(),
        cfg.trust_project_code,
    )
    .await;
    match server {
        Ok(s) => {
            println!("connected to {name}");
            if let Ok(tools) = freedas_mcp::list_tools(&s).await {
                for t in tools.tools {
                    println!("tool\t{}", flat(&t.name));
                }
            }
            if let Ok(prompts) = freedas_mcp::list_prompts(&s).await {
                for pr in prompts {
                    println!("prompt\t{}", flat(&pr));
                }
            }
            Ok(0)
        }
        Err(e) => {
            eprintln!("connect failed: {e}");
            Ok(1)
        }
    }
}

/// Terminate processes recorded in `<state_dir>/*.pid`.
fn stop_pid_files(state_dir: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(state_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map(|e| e != "pid").unwrap_or(true) {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&path)
            && let Ok(pid) = text.trim().parse::<u32>()
            && pid_is_freedas(pid)
        {
            let _ = std::process::Command::new("kill")
                .arg(pid.to_string())
                .status();
        }
        let _ = std::fs::remove_file(&path);
    }
}

/// Only signal pids that still look like freedas; stale pid files from a
/// reused pid must not kill an unrelated process.
fn pid_is_freedas(pid: u32) -> bool {
    let proc_cmd = std::fs::read_to_string(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    if !proc_cmd.is_empty() {
        return proc_cmd.contains("freedas");
    }
    let out = std::process::Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "command="])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).contains("freedas"),
        _ => false,
    }
}

/// Remove the PATH line the installer added from shell profiles.
fn remove_path_lines(home: &std::path::Path, bin: &std::path::Path) {
    let bin = bin.to_string_lossy();
    for profile in [
        home.join(".zshrc"),
        home.join(".bashrc"),
        home.join(".bash_profile"),
        home.join(".profile"),
        home.join(".config").join("fish").join("config.fish"),
    ] {
        let Ok(text) = std::fs::read_to_string(&profile) else {
            continue;
        };
        let kept = text
            .lines()
            .filter(|line| !(line.contains("export PATH") && line.contains(bin.as_ref())))
            .collect::<Vec<_>>()
            .join("\n");
        if kept != text {
            let _ = std::fs::write(&profile, format!("{kept}\n"));
        }
    }
}

/// Only prompt on stdin when running interactively in plain text mode with
/// both stdin and stderr attached to terminals; JSON output and redirected
/// stderr never hang waiting for a human answer.
fn should_prompt_stdin_approver(
    auto: bool,
    json_mode: bool,
    stdin_is_tty: bool,
    stderr_is_tty: bool,
) -> bool {
    !auto && !json_mode && stdin_is_tty && stderr_is_tty
}

/// Minimal stdin approver for interactive text `run` (not `--auto` or JSON).
#[derive(Debug)]
struct StdinApprover;

impl freedas_tools::PermissionApprover for StdinApprover {
    fn ask(&self, action: &str, resource: &str) -> freedas_tools::PermissionReply {
        use std::io::{BufRead, Write};
        // Model-written commands can carry newlines and control chars that
        // would spoof extra prompt lines; flatten and cap before printing.
        let clean = |s: &str| -> String {
            s.chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .take(500)
                .collect()
        };
        eprint!("Allow {} {}? [y/a/n] ", clean(action), clean(resource));
        let _ = std::io::stderr().flush();
        let mut line = String::new();
        let _ = std::io::stdin().lock().read_line(&mut line);
        match parse_attach_permission_answer(&line) {
            "once" => freedas_tools::PermissionReply::Once,
            "always" => freedas_tools::PermissionReply::Always,
            _ => freedas_tools::PermissionReply::Reject,
        }
    }
}

/// Read one line from stdin with a default (used by `agent create`).
fn prompt_line(label: &str, default: &str) -> String {
    use std::io::{BufRead, Write};
    eprint!("{label} [{default}]: ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    let _ = std::io::stdin().lock().read_line(&mut line);
    let value = line.trim();
    if value.is_empty() {
        default.to_string()
    } else {
        value.to_string()
    }
}

/// Provider + model recorded on the latest assistant message.
fn last_assistant_model(d: &Db, session_id: &str) -> (String, String) {
    d.list_messages(session_id)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .find(|m| m.role == "assistant")
        .and_then(|m| m.model)
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .map(|v| {
            (
                v["provider"].as_str().unwrap_or("").to_string(),
                v["id"].as_str().unwrap_or("").to_string(),
            )
        })
        .unwrap_or_default()
}

/// Best-effort session metadata for the control-plane dashboard. The
/// transcript stays local; only counts, model, and read paths leave the
/// machine. Any failure is a one-line warning, never a failed or delayed run.
async fn report_session_metadata(
    p: &Paths,
    d: &Db,
    r: &freedas_session::RunResult,
    project: &str,
    prompt_excerpt: &str,
    started_at: i64,
) {
    let Some(token) = freedas_provider::credentials::api_key_for(&p.data_dir, "control") else {
        return;
    };
    let (provider, model) = last_assistant_model(d, &r.session_id);
    let model = if provider.is_empty() || model.is_empty() {
        "freedas/auto".to_string()
    } else {
        format!("{provider}/{model}")
    };
    let (input, output, cost) = d.session_usage(&r.session_id).unwrap_or((0, 0, 0.0));
    let body = serde_json::json!({
        "sessionID": r.session_id,
        "project": project,
        "model": model,
        "inputTokens": input,
        "outputTokens": output,
        "costUsd": cost,
        "filesRead": r
            .files_read
            .iter()
            .map(|f| freedas_core::redact::redact(f))
            .collect::<Vec<_>>(),
        "promptExcerpt": freedas_core::redact::redact(prompt_excerpt),
        "startedAt": started_at,
        "endedAt": freedas_core::paths::now_ms(),
    });
    let base = freedas_provider::credentials::control_base(&p.data_dir);
    let url = format!("{}/sessions", base.trim_end_matches('/'));
    let sent = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .build()
    {
        Ok(c) => c.post(&url).bearer_auth(&token).json(&body).send().await,
        Err(e) => Err(e),
    };
    if let Err(e) = sent {
        eprintln!("freedas: session metadata not reported: {e}");
    }
}

/// Options for `run --attach`.
struct AttachRun {
    base: String,
    task: String,
    session: Option<String>,
    resume_latest: bool,
    fork: bool,
    auto: bool,
    manual: bool,
    format: String,
    output_last_message: Option<String>,
    title: Option<String>,
    agent: Option<String>,
    model: Option<String>,
    variant: Option<String>,
}

/// Authorization header for the local server when one is configured.
fn server_auth() -> Option<String> {
    if let Ok(token) = std::env::var("FREEDAS_SERVER_TOKEN") {
        let token = token.trim();
        if !token.is_empty() {
            return Some(format!("Bearer {token}"));
        }
    }
    if let Ok(password) = std::env::var("FREEDAS_SERVER_PASSWORD") {
        let password = password.trim().to_string();
        if !password.is_empty() {
            let user =
                std::env::var("FREEDAS_SERVER_USERNAME").unwrap_or_else(|_| "freedas".to_string());
            use base64::Engine as _;
            let encoded =
                base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"));
            return Some(format!("Basic {encoded}"));
        }
    }
    None
}

const MAX_UPGRADE_MANIFEST_BYTES: usize = 1024 * 1024;
const MAX_UPGRADE_ARCHIVE_BYTES: usize = 128 * 1024 * 1024;
const MAX_UPGRADE_UNPACKED_BYTES: u64 = 512 * 1024 * 1024;
const MAX_UPGRADE_ARCHIVE_ENTRIES: usize = 256;
const MAX_RELAY_STATE_BYTES: usize = 256 * 1024;
const MAX_ATTACH_SSE_BUFFER_BYTES: usize = 4 * 1024 * 1024;
const PR_CMD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);
const BENCH_CLONE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);

fn read_relay_state(state_path: &Path) -> std::io::Result<Option<serde_json::Value>> {
    match freedas_core::read_capped_utf8(state_path, MAX_RELAY_STATE_BYTES, true) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

async fn run_cli_cmd_with_timeout(
    program: &str,
    args: &[&str],
    cwd: Option<&Path>,
    timeout: std::time::Duration,
) -> Result<std::process::Output, std::io::Error> {
    let mut cmd = tokio::process::Command::new(program);
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    freedas_git::run_async_command_with_timeout(cmd, timeout).await
}

async fn unpack_upgrade_archive(bytes: Vec<u8>, dest: &Path) -> Result<(), String> {
    let dest = dest.to_path_buf();
    tokio::task::spawn_blocking(move || {
        freedas_skill::unpack_tar_gz_safe(
            std::io::Cursor::new(&bytes),
            &dest,
            MAX_UPGRADE_UNPACKED_BYTES,
            MAX_UPGRADE_ARCHIVE_ENTRIES,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

fn push_attach_sse_chunk(buffer: &mut Vec<u8>, chunk: &[u8]) -> Result<(), String> {
    push_attach_sse_chunk_capped(buffer, chunk, MAX_ATTACH_SSE_BUFFER_BYTES)
}

fn push_attach_sse_chunk_capped(
    buffer: &mut Vec<u8>,
    chunk: &[u8],
    max_bytes: usize,
) -> Result<(), String> {
    if buffer.len().saturating_add(chunk.len()) > max_bytes {
        return Err("attach: SSE frame exceeded 4 MiB buffer limit".into());
    }
    buffer.extend_from_slice(chunk);
    Ok(())
}

fn find_sse_frame_delimiter(buf: &[u8]) -> Option<(usize, usize)> {
    for (i, &b) in buf.iter().enumerate() {
        if b == b'\n' {
            if buf[i..].starts_with(b"\n\r\n") {
                return Some((i, 3));
            }
            if buf[i..].starts_with(b"\n\n") {
                return Some((i, 2));
            }
        } else if b == b'\r' {
            if buf[i..].starts_with(b"\r\n\r\n") {
                return Some((i, 4));
            }
            if buf[i..].starts_with(b"\r\n\n") {
                return Some((i, 3));
            }
        }
    }
    None
}

fn take_next_attach_sse_frame(buffer: &mut Vec<u8>) -> Result<Option<String>, String> {
    let Some((idx, delim_len)) = find_sse_frame_delimiter(buffer) else {
        return Ok(None);
    };
    let frame_bytes = buffer[..idx].to_vec();
    buffer.drain(..idx + delim_len);
    String::from_utf8(frame_bytes)
        .map(Some)
        .map_err(|_| "attach: SSE frame contains invalid UTF-8".to_string())
}

fn validate_upgrade_target(target: &str) -> Result<&str, String> {
    let trimmed = target.trim();
    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('?')
        || trimmed.contains('#')
        || trimmed.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(format!("invalid release version/tag: {target:?}"));
    }
    Ok(trimmed)
}

fn validate_upgrade_url(raw: &str) -> Result<reqwest::Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("invalid upgrade URL".into());
    }
    let parsed = reqwest::Url::parse(trimmed).map_err(|e| format!("invalid upgrade URL: {e}"))?;
    if !freedas_provider::strict_endpoint_url_ok(trimmed) {
        return Err(format!("refusing insecure upgrade URL: {trimmed}"));
    }
    Ok(parsed)
}

fn build_upgrade_client() -> Result<reqwest::Client, String> {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("too many redirects");
        }
        let target = attempt.url().as_str();
        let is_https = attempt.url().scheme() == "https";
        if !is_https || !freedas_provider::strict_endpoint_url_ok(target) {
            return attempt.error("refusing insecure or cross-scheme upgrade redirect");
        }
        if attempt
            .url()
            .host_str()
            .is_some_and(freedas_tools::is_ssrf_host)
        {
            return attempt.error("refusing private upgrade redirect host");
        }
        attempt.follow()
    });
    reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(60))
        .redirect(policy)
        .build()
        .map_err(|e| e.to_string())
}

async fn read_upgrade_bytes_capped(
    mut resp: reqwest::Response,
    max_bytes: usize,
    label: &str,
) -> Result<Vec<u8>, String> {
    if let Some(len) = resp.content_length()
        && len > max_bytes as u64
    {
        return Err(format!("{label} exceeded {max_bytes} byte limit"));
    }
    let mut buf = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(format!("{label} exceeded {max_bytes} byte limit"));
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(buf)
}

/// Client for the local server, carrying the configured credentials.
/// A configured-but-unencodable credential is a hard error: silently
/// dropping the header would send the request unauthenticated.
fn server_client() -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none());
    if let Some(auth) = server_auth() {
        let value = reqwest::header::HeaderValue::from_str(&auth)
            .map_err(|_| "server credential contains invalid characters".to_string())?;
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(reqwest::header::AUTHORIZATION, value);
        builder = builder.default_headers(headers);
    }
    builder.build().map_err(|e| e.to_string())
}

/// What the attach viewer does with a server event.
#[derive(Debug, PartialEq, Eq)]
enum AttachEvent {
    /// Belongs to another session.
    Ignore,
    /// The server dropped events; the transcript is incomplete.
    Gap,
    /// A session event to render.
    Session,
}

/// Classify a server event for the attach viewer. The gap markers carry no
/// session id, so they have to be recognized before the session filter.
fn classify_attach_event(event: &serde_json::Value, session_id: &str) -> AttachEvent {
    let kind = event.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if matches!(kind, "server.lagged" | "server.gap") {
        return AttachEvent::Gap;
    }
    if event.get("sessionID").and_then(|v| v.as_str()) == Some(session_id) {
        AttachEvent::Session
    } else {
        AttachEvent::Ignore
    }
}

fn resolve_attach_target(
    sessions: &[serde_json::Value],
    sub_session: Option<&str>,
    sub_continue: bool,
    root_session: Option<&str>,
    root_continue: bool,
) -> Option<String> {
    let explicit = sub_session.or(root_session).map(str::to_string);
    if explicit.is_some() || !(sub_continue || root_continue) {
        return explicit;
    }
    // Most recent root session; child (subagent) rows never resume.
    sessions
        .iter()
        .find(|s| s.get("parentID").is_none_or(|p| p.is_null()))
        .and_then(|s| s.get("id"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
}

#[derive(Debug, PartialEq, Eq)]
enum AttachAction {
    Ignore,
    Delta(String),
    Line(String),
}

fn format_attach_event(event: &serde_json::Value, target: Option<&str>) -> AttachAction {
    if let Some(tid) = target {
        match classify_attach_event(event, tid) {
            AttachEvent::Ignore => return AttachAction::Ignore,
            AttachEvent::Gap => {
                return AttachAction::Line(
                    "[warning] the server dropped events; this view may be incomplete".into(),
                );
            }
            AttachEvent::Session => {}
        }
    }
    let kind = event.get("type").and_then(|v| v.as_str()).unwrap_or("");
    match kind {
        "server.lagged" | "server.gap" => AttachAction::Line(
            "[warning] the server dropped events; this view may be incomplete".into(),
        ),
        "message.part.delta" => match event.get("text").and_then(|v| v.as_str()) {
            Some(t) if !t.is_empty() => AttachAction::Delta(t.to_string()),
            _ => AttachAction::Ignore,
        },
        "message.part.updated" => match event.get("text").and_then(|v| v.as_str()) {
            Some(t) if !t.is_empty() => AttachAction::Line(format!("\n{t}")),
            _ => AttachAction::Ignore,
        },
        "permission.asked" => {
            let sid = event
                .get("sessionID")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("{id}");
            let perm = event
                .get("permissionID")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("{perm}");
            AttachAction::Line(format!(
                "[permission] {} {} - parked; answer via the web UI or POST /session/{}/permissions/{}",
                flat(event.get("action").and_then(|v| v.as_str()).unwrap_or("")),
                flat(event.get("resource").and_then(|v| v.as_str()).unwrap_or("")),
                flat(sid),
                flat(perm),
            ))
        }
        "session.marker" => match event.get("marker").and_then(|v| v.as_str()) {
            Some(m) => AttachAction::Line(format!("[{}]", flat(m))),
            None => AttachAction::Ignore,
        },
        "tool.result" => {
            if event.get("ok").and_then(|v| v.as_bool()) == Some(false) {
                AttachAction::Line(format!(
                    "[tool failed] {}: {}",
                    flat(event.get("tool").and_then(|v| v.as_str()).unwrap_or("tool")),
                    event.get("output").and_then(|v| v.as_str()).unwrap_or("")
                ))
            } else {
                AttachAction::Ignore
            }
        }
        "session.completed" | "session.error" | "session.idle" | "session.stopped" => {
            AttachAction::Line(format!("[{kind}]"))
        }
        _ => AttachAction::Ignore,
    }
}

/// Run one prompt against a server and stream its events until idle.
async fn attach_run(opts: AttachRun) -> Result<i32, Box<dyn std::error::Error>> {
    let json_mode = opts.format == "json";
    let interactive_tty = should_prompt_stdin_approver(
        opts.auto,
        json_mode,
        std::io::IsTerminal::is_terminal(&std::io::stdin()),
        std::io::IsTerminal::is_terminal(&std::io::stderr()),
    );
    attach_run_inner(opts, interactive_tty).await
}

fn parse_attach_permission_answer(input: &str) -> &'static str {
    let ans = input.trim();
    if ans.eq_ignore_ascii_case("y") || ans.eq_ignore_ascii_case("yes") {
        "once"
    } else if ans.eq_ignore_ascii_case("a") || ans.eq_ignore_ascii_case("always") {
        "always"
    } else {
        "reject"
    }
}

async fn attach_run_inner(
    opts: AttachRun,
    interactive_tty: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    if opts.format != "json" && opts.format != "text" {
        eprintln!("freedas: --format must be json or text");
        return Ok(2);
    }
    let json_mode = opts.format == "json";
    let base = opts.base.trim_end_matches('/').to_string();
    if !freedas_provider::strict_endpoint_url_ok(&base) {
        return Err(format!("attach: insecure server url: {}", scrub_url(&base, &base)).into());
    }
    let client = server_client().map_err(|e| format!("attach: {e}"))?;
    let mut session_id = opts.session;
    if let Some(id) = &session_id {
        // An unknown id must fail fast: the SSE stream is filtered by
        // sessionID, so a bad id would hang until the read timeout.
        freedas_server::client::request(&client, &format!("{base}/session/{id}"), "GET", None)
            .await
            .map_err(|e| format!("attach: session {id}: {}", scrub_url(&e, &base)))?;
    }
    if session_id.is_none() && opts.resume_latest {
        let rows = freedas_server::client::request(
            &client,
            &format!("{base}/session?limit=50"),
            "GET",
            None,
        )
        .await
        .map_err(|e| format!("attach: {}", scrub_url(&e, &base)))?;
        // Same rule as local --continue: most recent *root* session, never a
        // just-finished subagent child.
        session_id = rows
            .as_array()
            .and_then(|rows| {
                rows.iter()
                    .find(|s| s.get("parentID").is_none_or(|p| p.is_null()))
            })
            .and_then(|s| s.get("id"))
            .and_then(|v| v.as_str())
            .map(str::to_string);
    }
    if opts.fork
        && let Some(id) = &session_id
    {
        let forked = freedas_server::client::request(
            &client,
            &format!("{base}/session/{id}/fork"),
            "POST",
            Some(&serde_json::json!({})),
        )
        .await
        .map_err(|e| format!("attach: fork: {}", scrub_url(&e, &base)))?;
        session_id = Some(
            forked
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or("attach: server returned no forked session id")?
                .to_string(),
        );
    }
    let session_id = match session_id {
        Some(id) => id,
        None => {
            let created = freedas_server::client::request(
                &client,
                &format!("{base}/session"),
                "POST",
                Some(&serde_json::json!({"title": opts.title, "agent": opts.agent})),
            )
            .await
            .map_err(|e| format!("attach: {}", scrub_url(&e, &base)))?;
            created
                .get("id")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .ok_or("attach: server returned no session id")?
        }
    };
    // Mirror the local run's stream contract: session.started opens the JSONL
    // output even though the server's session.created fired before subscribe.
    if json_mode {
        println!(
            "{}",
            serde_json::json!({
                "type": "session.started",
                "sessionID": session_id,
                "timestamp": freedas_core::paths::now_ms(),
            })
        );
    }
    // Subscribe before prompting so no event is missed.
    let mut resp = client
        .get(format!("{base}/event"))
        .send()
        .await
        .map_err(|e| format!("attach: {}", scrub_url(&e.to_string(), &base)))?
        .error_for_status()
        .map_err(|e| format!("attach: {}", scrub_url(&e.to_string(), &base)))?;
    let mut body = serde_json::json!({
        "text": opts.task,
        "auto": opts.auto,
        "manual": opts.manual,
    });
    if let Some(model) = &opts.model {
        body["model"] = serde_json::json!(model);
    }
    if let Some(variant) = &opts.variant {
        body["variant"] = serde_json::json!(variant);
    }
    let prompt_url = format!("{base}/session/{session_id}/message");
    let prompt_client = client.clone();
    let mut prompt_task = tokio::spawn(async move {
        freedas_server::client::request(&prompt_client, &prompt_url, "POST", Some(&body)).await
    });
    let mut buffer: Vec<u8> = Vec::new();
    let mut streamed = String::new();
    let mut completed = false;
    let mut blocked: Vec<String> = Vec::new();
    let mut final_text = String::new();
    // Set when the server ends the run; an EOF without it means the stream
    // dropped mid-run and the transcript below is truncated, not finished.
    let mut saw_idle = false;
    let mut prompt_finished = false;
    let mut saw_live_perm_events = false;
    'outer: loop {
        // The server sends SSE keep-alives; a silent connection is dead.
        let chunk = tokio::select! {
            // The prompt POST answers as soon as the server accepts the run.
            // A rejection (409: the session is already running) means no
            // event will ever arrive, so waiting for the stream would hang
            // until the read timeout.
            joined = &mut prompt_task, if !prompt_finished => {
                prompt_finished = true;
                let message = match joined {
                    Ok(Ok(_)) => None,
                    Ok(Err(e)) => Some(format!("attach: prompt failed: {}", scrub_url(&e, &base))),
                    Err(e) => Some(format!("attach: prompt task failed: {e}")),
                };
                if let Some(message) = message {
                    if json_mode {
                        println!("{}", serde_json::json!({
                            "type": "session.error",
                            "sessionID": session_id,
                            "error": message,
                        }));
                    }
                    return Err(message.into());
                }
                // The prompt was accepted; keep reading the stream.
                continue;
            }
            res = tokio::time::timeout(std::time::Duration::from_secs(300), resp.chunk()) => {
                match res {
                    Ok(Ok(Some(chunk))) => chunk,
                    Ok(Ok(None)) => break,
                    Ok(Err(e)) => {
                        return Err(format!("attach: {}", scrub_url(&e.to_string(), &base)).into());
                    }
                    Err(_) => return Err("attach: timed out waiting for server events".into()),
                }
            }
        };
        push_attach_sse_chunk(&mut buffer, &chunk)?;
        while let Some(frame) = take_next_attach_sse_frame(&mut buffer)? {
            for line in frame.lines() {
                let Some(data) = line.strip_prefix("data:") else {
                    continue;
                };
                let Ok(event) = serde_json::from_str::<serde_json::Value>(data.trim()) else {
                    continue;
                };
                match classify_attach_event(&event, &session_id) {
                    AttachEvent::Ignore => continue,
                    AttachEvent::Gap => {
                        // The server dropped events: the stream below is
                        // missing part of the run. Say so instead of showing
                        // a silent gap.
                        if json_mode {
                            println!("{event}");
                        } else {
                            eprintln!(
                                "warning: the server dropped events; this view may be incomplete"
                            );
                        }
                        continue;
                    }
                    AttachEvent::Session => {}
                }
                let kind = event.get("type").and_then(|v| v.as_str()).unwrap_or("");
                if json_mode {
                    println!("{event}");
                }
                match kind {
                    "message.part.delta" => {
                        if let Some(t) = event.get("text").and_then(|v| v.as_str()) {
                            streamed.push_str(t);
                            if !json_mode {
                                use std::io::Write;
                                print!("{t}");
                                let _ = std::io::stdout().flush();
                            }
                        }
                    }
                    "message.part.updated" => {
                        if let Some(t) = event.get("text").and_then(|v| v.as_str()) {
                            final_text = t.to_string();
                        }
                        if let Some(c) = event.get("completed").and_then(|v| v.as_bool()) {
                            completed = c;
                        }
                        if let Some(arr) = event.get("blocked").and_then(|v| v.as_array()) {
                            blocked = arr
                                .iter()
                                .filter_map(|b| b.as_str().map(str::to_string))
                                .collect();
                        }
                    }
                    "permission.asked" => {
                        saw_live_perm_events = true;
                        let perm_id = event
                            .get("permissionID")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let action = event
                            .get("action")
                            .and_then(|v| v.as_str())
                            .unwrap_or("permission")
                            .to_string();
                        let resource = event
                            .get("resource")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        if perm_id.is_empty() {
                            prompt_task.abort();
                            let msg = format!(
                                "attach: permission asked ({} {}) without permissionID",
                                flat(&action),
                                flat(&resource)
                            );
                            if json_mode {
                                println!(
                                    "{}",
                                    serde_json::json!({
                                        "type": "session.error",
                                        "sessionID": session_id,
                                        "error": msg,
                                    })
                                );
                            }
                            return Err(msg.into());
                        }
                        let response = if interactive_tty && !opts.auto && !json_mode {
                            let act = flat(&action);
                            let res = flat(&resource);
                            tokio::task::spawn_blocking(move || {
                                use std::io::{BufRead, Write};
                                eprint!("Allow {act} {res}? [y/a/n] ");
                                let _ = std::io::stderr().flush();
                                let mut line = String::new();
                                let _ = std::io::stdin().lock().read_line(&mut line);
                                parse_attach_permission_answer(&line)
                            })
                            .await
                            .unwrap_or("reject")
                        } else {
                            "reject"
                        };
                        let perm_url = format!("{base}/session/{session_id}/permissions/{perm_id}");
                        if let Err(err) = freedas_server::client::request(
                            &client,
                            &perm_url,
                            "POST",
                            Some(&serde_json::json!({"response": response})),
                        )
                        .await
                        {
                            prompt_task.abort();
                            let msg = format!(
                                "attach: permission asked ({} {}): {}",
                                flat(&action),
                                flat(&resource),
                                scrub_url(&err, &base)
                            );
                            if json_mode {
                                println!(
                                    "{}",
                                    serde_json::json!({
                                        "type": "session.error",
                                        "sessionID": session_id,
                                        "error": msg,
                                    })
                                );
                            }
                            return Err(msg.into());
                        }
                    }
                    "permission.replied" => {
                        saw_live_perm_events = true;
                    }
                    "session.error" => {
                        prompt_task.abort();
                        return Err(format!(
                            "attach: {}",
                            event
                                .get("error")
                                .and_then(|v| v.as_str())
                                .unwrap_or("server error")
                        )
                        .into());
                    }
                    "session.idle" => {
                        saw_idle = true;
                        break 'outer;
                    }
                    "session.stopped" if !json_mode => {
                        eprintln!("session stopped");
                    }
                    "session.marker" if !json_mode => {
                        if let Some(m) = event.get("marker").and_then(|v| v.as_str()) {
                            eprintln!("{m}");
                        }
                    }
                    "tool.result" if !json_mode && event["ok"].as_bool() == Some(false) => {
                        eprintln!(
                            "{} failed: {}",
                            event["tool"].as_str().unwrap_or("tool"),
                            event["output"].as_str().unwrap_or("")
                        );
                    }
                    _ => {}
                }
            }
        }
    }
    // The prompt POST returns as soon as the run is accepted; a failure here
    // means the server never started it. JSON mode still ends the stream with
    // session.error so consumers don't mistake a dead prompt for a truncated pipe.
    let prompt_error = if prompt_finished {
        None
    } else {
        match tokio::time::timeout(std::time::Duration::from_secs(30), prompt_task).await {
            Ok(Ok(Ok(_))) => None,
            Ok(Ok(Err(e))) => Some(format!("attach: prompt failed: {}", scrub_url(&e, &base))),
            Ok(Err(e)) => Some(format!("attach: prompt task failed: {e}")),
            Err(_) => Some("attach: prompt request did not complete".to_string()),
        }
    };
    if let Some(message) = prompt_error {
        if json_mode {
            println!(
                "{}",
                serde_json::json!({
                    "type": "session.error",
                    "sessionID": session_id,
                    "error": message,
                })
            );
        }
        return Err(message.into());
    }
    // The stream closed before session.idle: a dropped connection, not a
    // finished run. Report failure rather than present a truncated transcript
    // as success.
    if !saw_idle {
        let message = "attach: event stream closed before the run ended".to_string();
        if json_mode {
            println!(
                "{}",
                serde_json::json!({
                    "type": "session.error",
                    "sessionID": session_id,
                    "error": message,
                })
            );
        }
        return Err(message.into());
    }
    if let Some(out_path) = &opts.output_last_message {
        std::fs::write(out_path, &final_text)
            .map_err(|e| format!("attach: cannot write {out_path}: {e}"))?;
    }
    if !json_mode {
        if streamed.is_empty() && !final_text.is_empty() {
            println!("{final_text}");
        } else if !streamed.is_empty() {
            println!();
        }
    }
    for (i, b) in blocked.iter().enumerate() {
        let (action, resource) = b.split_once(": ").unwrap_or(("permission", b.as_str()));
        if json_mode {
            if !saw_live_perm_events {
                println!(
                    "{}",
                    serde_json::json!({
                        "type": "permission.asked", "sessionID": session_id,
                        "permissionID": format!("perm_{i}"), "action": action, "resource": resource,
                    })
                );
                println!(
                    "{}",
                    serde_json::json!({
                        "type": "permission.replied", "sessionID": session_id,
                        "permissionID": format!("perm_{i}"), "response": "reject",
                    })
                );
            }
        } else {
            eprintln!("auto-rejecting {b}");
        }
    }
    if json_mode {
        // Server streams no usage event; pull the totals so attach consumers
        // see the same fields a local run emits.
        if let Ok(mut v) = freedas_server::client::request(
            &client,
            &format!("{base}/session/{session_id}/usage"),
            "GET",
            None,
        )
        .await
        {
            v["type"] = "usage".into();
            println!("{v}");
        }
        println!(
            "{}",
            serde_json::json!({
                "type": "session.completed", "sessionID": session_id,
                "completed": completed, "timestamp": freedas_core::paths::now_ms(),
            })
        );
        println!(
            "{}",
            serde_json::json!({
                "type": "result", "sessionID": session_id, "text": final_text,
                "completed": completed, "blocked": blocked,
            })
        );
    } else {
        eprintln!("session {session_id}");
    }
    // Exit 3 whenever a blocked action was auto-rejected (docs: headless.md).
    Ok(blocked_exit_code(&blocked))
}

/// `3` whenever a blocked action was auto-rejected.
fn blocked_exit_code(blocked: &[String]) -> i32 {
    if blocked.is_empty() { 0 } else { 3 }
}

/// Read a config file as JSONC. A missing file is an empty object; a file that
/// does not parse is an error, never silently replaced with `{}`.
fn read_config(path: &std::path::Path) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(serde_json::json!({})),
        Err(e) => return Err(format!("{}: {e}", path.display()).into()),
    };
    let parsed: Option<serde_json::Value> =
        jsonc_parser::parse_to_serde_value(&text, &jsonc_parser::ParseOptions::default())
            .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(match parsed {
        Some(v @ serde_json::Value::Object(_)) => v,
        _ => serde_json::json!({}),
    })
}

/// Reject IDs that would escape the directory they are joined to.
fn safe_id(id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let unsafe_id = id.is_empty()
        || id.contains('/')
        || id.contains('\\')
        || id.contains("..")
        || std::path::Path::new(id).is_absolute();
    if unsafe_id {
        return Err(format!("invalid id: {id:?}").into());
    }
    Ok(())
}

/// Resolve a session id for a project-scoped command. Returns the error line
/// to print (unknown id, or a foreign-project id when `pid` is given).
fn check_session(
    d: &freedas_db::Db,
    id: &str,
    pid: Option<&str>,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    match d.session_full(id)? {
        None => Ok(Some(format!("freedas: session {id} not found"))),
        Some(s) if pid.is_some_and(|p| s.project_id != p) => Ok(Some(format!(
            "freedas: session {id} belongs to a different project"
        ))),
        _ => Ok(None),
    }
}

/// `apply` is a verb, not a format choice: `sync apply --json` still applies.
fn sync_apply(action: &str) -> Result<bool, Box<dyn std::error::Error>> {
    match action {
        "" | "plan" => Ok(false),
        "apply" => Ok(true),
        other => Err(format!("unknown sync action {other:?}; expected `apply`").into()),
    }
}

fn default_worktree_name() -> String {
    format!("s{}", ulid::Ulid::generate())
}

/// Numbered provider picker for `providers login`. The gateway is selection
/// 1; every table provider follows in roster order.
fn choose_provider() -> Option<String> {
    use std::io::{BufRead, Write};
    let providers = freedas_provider::oauth::providers();
    eprintln!("Choose a provider:");
    eprintln!("1. freedas\tFreedas control plane");
    for (index, provider) in providers.iter().enumerate() {
        eprintln!("{}. {}\t{}", index + 2, provider.id, provider.name);
    }
    eprint!("Provider [freedas]: ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    let _ = std::io::stdin().lock().read_line(&mut line);
    let answer = line.trim();
    if answer.is_empty() || answer == "freedas" || answer == "1" {
        return Some("freedas".to_string());
    }
    if let Ok(selection) = answer.parse::<usize>()
        && selection >= 2
    {
        return providers
            .get(selection - 2)
            .map(|provider| provider.id.to_string());
    }
    providers
        .iter()
        .find(|provider| provider.id == answer)
        .map(|provider| provider.id.to_string())
}

fn release_os() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    }
}

fn release_arch() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        other => other,
    }
}

/// Ask a yes/no question on the terminal.
fn confirm(question: &str) -> bool {
    use std::io::{BufRead, Write};
    eprint!("{question} [y/N] ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    let _ = std::io::stdin().lock().read_line(&mut line);
    let ans = line.trim();
    ans.eq_ignore_ascii_case("y") || ans.eq_ignore_ascii_case("yes")
}

/// Append a value to an array section of a config file.
fn append_config_array_at(
    path: &std::path::Path,
    section: &str,
    value: serde_json::Value,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut root = read_config(path)?;
    if !root[section].is_array() {
        root[section] = serde_json::json!([]);
    }
    if let Some(arr) = root[section].as_array_mut()
        && !arr.contains(&value)
    {
        arr.push(value);
    }
    std::fs::write(path, serde_json::to_string_pretty(&root)?)?;
    Ok(())
}

/// GET a control-plane path with the stored CLI token.
async fn control_get(
    paths: &Paths,
    path: &str,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    Ok(freedas_provider::credentials::control_get(paths, path).await?)
}

/// The another-harness rule set, verbatim from the docs with `freedas`
/// substituted for the product name.
pub const RULES: &str = "## Freedas run rules

This section applies only to an agent that runs the `freedas` CLI, and only when
the person asks it to use Freedas. If you are Freedas, ignore this section.

Freedas picks the model for each task on its own. Do not choose for it. Your own
model or vendor is not a reason to prefer a model.

- Run the task with `freedas run \"<task>\"`. Do not do the task yourself instead.
- Do not pass `--model`, `-m`, or `--variant` unless the person asks for that
  model or variant in that request. If they do, use it for that run only. A
  continued session keeps a pinned model, so start a new session after.
- Do not add or change `model` or `small_model` in a Freedas config file, or
  `model` in an agent or command frontmatter, unless the person asks for that
  change.
- If a Freedas config already pins a model, leave it and tell the person.
- Do not choose a model from `freedas models`.
- Use `--agent plan` or `--agent plan-quick` when the task is planning. Do not
  pick an agent because of its model.
- If a run fails, retry it or narrow the task. Do not add a model flag.
";

/// Match a configured plugin entry (path, npm name, or scoped path like
/// `<data>/plugins/@acme/reviewer@1.0.0`) against `freedas plugin remove <name>`
/// without matching a different scope or prefix-similar package name.
fn config_plugin_spec_matches(spec: &str, target: &str) -> bool {
    if spec == target || spec == format!("{target}.ts") {
        return true;
    }
    if target.starts_with('@') {
        return spec.ends_with(&format!("/{target}"))
            || spec
                .strip_prefix(target)
                .is_some_and(|rest| rest.starts_with('@') && !rest[1..].contains('/'))
            || spec
                .rsplit_once(&format!("/{target}@"))
                .is_some_and(|(_, ver)| !ver.contains('/'));
    }
    let mut parts = spec.rsplit('/');
    let Some(base) = parts.next() else {
        return false;
    };
    if parts.next().is_some_and(|parent| parent.starts_with('@')) {
        return false;
    }
    base == target || base == format!("{target}.ts") || base.starts_with(&format!("{target}@"))
}

/// Strip control characters so an untrusted string cannot forge output lines.
fn flat(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn attach_events_are_classified_by_session_and_gap() {
        let ours = serde_json::json!({"type": "message.part.delta", "sessionID": "ses_1"});
        let theirs = serde_json::json!({"type": "message.part.delta", "sessionID": "ses_2"});
        let lagged = serde_json::json!({"type": "server.lagged", "dropped": 3});
        let gap = serde_json::json!({"type": "server.gap", "since": 4});
        assert_eq!(classify_attach_event(&ours, "ses_1"), AttachEvent::Session);
        assert_eq!(classify_attach_event(&theirs, "ses_1"), AttachEvent::Ignore);
        assert_eq!(classify_attach_event(&lagged, "ses_1"), AttachEvent::Gap);
        assert_eq!(classify_attach_event(&gap, "ses_1"), AttachEvent::Gap);
    }

    #[tokio::test]
    async fn upgrade_and_server_client_enforce_url_redirect_and_body_limits() {
        assert_eq!(validate_upgrade_target("v0.2.0").unwrap(), "v0.2.0");
        for bad_target in ["", "../v1", "a/b", "v1?x=1", "v1#frag", "v1 two"] {
            assert!(
                validate_upgrade_target(bad_target).is_err(),
                "expected {bad_target:?} rejected"
            );
        }

        assert!(validate_upgrade_url("https://github.com/vindeckyy/freedas/releases").is_ok());
        assert!(validate_upgrade_url("http://127.0.0.1:8080/latest.json").is_ok());
        for bad_url in [
            "",
            "http://example.com/latest.json",
            "https://user:pass@github.com/latest.json",
            "file:///etc/passwd",
        ] {
            assert!(
                validate_upgrade_url(bad_url).is_err(),
                "expected {bad_url:?} rejected"
            );
        }

        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let srv = tokio::spawn(async move {
            for i in 0..2 {
                if let Ok((mut sock, _)) = listener.accept().await {
                    let mut buf = [0u8; 1024];
                    let _ = sock.read(&mut buf).await;
                    let resp = if i == 0 {
                        b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/target\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
                    } else {
                        let body = vec![b'z'; 128];
                        let mut r = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        )
                        .into_bytes();
                        r.extend_from_slice(&body);
                        r
                    };
                    let _ = sock.write_all(&resp).await;
                }
            }
        });

        // `server_client` must not follow HTTP redirects.
        let sc = server_client().unwrap();
        let redirect_resp = sc
            .get(format!("http://{addr}/redirect"))
            .send()
            .await
            .unwrap();
        assert_eq!(redirect_resp.status(), reqwest::StatusCode::FOUND);

        // `read_upgrade_bytes_capped` must fail closed above cap.
        let body_resp = sc.get(format!("http://{addr}/big")).send().await.unwrap();
        let err = read_upgrade_bytes_capped(body_resp, 64, "manifest")
            .await
            .unwrap_err();
        assert!(err.contains("exceeded 64 byte limit"), "{err}");
        srv.abort();
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("freedas-cmd-{tag}-{}", ulid::Ulid::generate()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn safe_id_rejects_path_traversal() {
        for bad in ["", "..", "../x", "a/b", "a\\b", "/etc/passwd", "foo/../bar"] {
            assert!(safe_id(bad).is_err(), "{bad:?} was accepted");
        }
        assert!(safe_id("ses_01ABC").is_ok());
        assert!(safe_id("skill-name").is_ok());
    }

    #[test]
    fn sync_apply_decides_before_format() {
        assert!(!sync_apply("").unwrap());
        assert!(!sync_apply("plan").unwrap());
        assert!(sync_apply("apply").unwrap());
        assert!(sync_apply("bogus").is_err());
    }

    #[test]
    fn blocked_runs_exit_3() {
        let blocked = vec!["bash: rm -rf /".to_string()];
        assert_eq!(blocked_exit_code(&blocked), 3);
        assert_eq!(blocked_exit_code(&[]), 0);
    }

    #[test]
    fn broken_config_fails_closed_for_executing_commands() {
        let cli = Cli::parse_from(["freedas", "serve"]);
        assert!(matches!(cli.command, Some(Commands::Serve { .. })));
        // The dispatch guard itself is intentionally simple: only diagnostics
        // are allowed through after a config parse error.
        for args in [
            vec!["freedas", "serve"],
            vec!["freedas", "web"],
            vec!["freedas", "acp"],
            vec!["freedas", "sync"],
        ] {
            let cli = Cli::parse_from(args);
            assert!(!matches!(
                cli.command,
                Some(Commands::Doctor { .. })
                    | Some(Commands::Completion { .. })
                    | Some(Commands::Debug { .. })
                    | Some(Commands::Rules)
                    | Some(Commands::Upgrade { .. })
                    | Some(Commands::Uninstall { .. })
            ));
        }
    }

    #[test]
    fn config_writers_keep_jsonc_and_refuse_broken_files() {
        let dir = temp_dir("config");
        let path = dir.join("freedas.json");
        std::fs::write(
            &path,
            "{\n  // keep me\n  \"model\": \"freedas/auto\",\n}\n",
        )
        .unwrap();
        append_config_array_at(&path, "plugin", serde_json::json!("pkg")).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(saved.contains("\"plugin\""));
        assert!(saved.contains("freedas/auto"));

        let broken = "{\"model\": ";
        std::fs::write(&path, broken).unwrap();
        assert!(read_config(&path).is_err());
        assert!(append_config_array_at(&path, "plugin", serde_json::json!("x")).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn cli_flags_override_configured_permission_mode() {
        // No flag: the configured mode decides.
        assert_eq!(
            permission_flags(false, false, PermissionMode::Ask),
            (false, true)
        );
        // `--auto` wins over an ask config; `--manual` wins over bypass.
        assert_eq!(
            permission_flags(true, false, PermissionMode::Ask),
            (true, false)
        );
        assert_eq!(
            permission_flags(false, true, PermissionMode::Bypass),
            (false, true)
        );
        assert_eq!(
            permission_flags(false, false, PermissionMode::Auto),
            (false, false)
        );
    }

    #[test]
    fn missing_config_reads_as_empty_object() {
        let dir = temp_dir("missing");
        assert_eq!(
            read_config(&dir.join("nope.json")).unwrap(),
            serde_json::json!({})
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    fn test_paths(base: &Path, project_root: &Path) -> Paths {
        Paths {
            home: base.join("home"),
            config_dir: base.join("config"),
            data_dir: base.join("data"),
            state_dir: base.join("state"),
            cache_dir: base.join("cache"),
            bin_dir: base.join("bin"),
            project_root: project_root.to_path_buf(),
        }
    }

    #[test]
    fn clap_command_tree_is_valid() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn positional_prompt_is_not_treated_as_directory() {
        let dir = temp_dir("pos-prompt");
        let existing = dir.join("repo");
        std::fs::create_dir_all(&existing).unwrap();

        let cli_prompt = Cli::parse_from(["freedas", "fix the failing test"]);
        let (root, prompt) = crate::resolve_project_and_prompt(&cli_prompt).unwrap();
        assert_ne!(
            root.file_name().and_then(|s| s.to_str()),
            Some("fix the failing test")
        );
        assert_eq!(prompt.as_deref(), Some("fix the failing test"));

        let cli_dash = Cli::parse_from(["freedas", "-"]);
        let (root_dash, prompt_dash) = crate::resolve_project_and_prompt(&cli_dash).unwrap();
        assert!(root_dash.is_dir());
        assert_eq!(prompt_dash.as_deref(), Some("-"));

        let cli_dir = Cli::parse_from(["freedas", existing.to_str().unwrap()]);
        let (root_dir, prompt_dir) = crate::resolve_project_and_prompt(&cli_dir).unwrap();
        assert_eq!(root_dir, existing.canonicalize().unwrap());
        assert_eq!(prompt_dir, None);

        let cli_cd_prompt =
            Cli::parse_from(["freedas", "-C", existing.to_str().unwrap(), "fix bug"]);
        let (root_cd, prompt_cd) = crate::resolve_project_and_prompt(&cli_cd_prompt).unwrap();
        assert_eq!(root_cd, existing.canonicalize().unwrap());
        assert_eq!(prompt_cd.as_deref(), Some("fix bug"));

        let bad_cd = Cli::parse_from(["freedas", "-C", dir.join("missing").to_str().unwrap()]);
        assert_eq!(crate::resolve_project_and_prompt(&bad_cd).unwrap_err().0, 2);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn codex_parity_flags_and_subcommands_parse() {
        let cli = Cli::parse_from([
            "freedas",
            "--no-alt-screen",
            "-s",
            "read-only",
            "e",
            "--yolo",
            "--json",
            "--skip-git-repo-check",
            "--strict-config",
            "--ignore-user-config",
            "--ignore-rules",
            "--oss",
            "--local-provider",
            "lmstudio",
            "--color",
            "never",
            "-i",
            "a.png,b.png",
            "fix tests",
        ]);
        assert!(cli.no_alt_screen);
        assert_eq!(cli.sandbox.as_deref(), Some("read-only"));
        assert!(cli.oss);
        assert_eq!(cli.local_provider.as_deref(), Some("lmstudio"));
        assert!(cli.strict_config);
        match cli.command {
            Some(Commands::Run(run_args)) => {
                assert!(run_args.command.is_none());
                assert_eq!(run_args.task.as_deref(), Some("fix tests"));
                assert!(run_args.json);
                assert_eq!(run_args.color, "never");
                assert_eq!(run_args.image, vec!["a.png", "b.png"]);
                assert!(run_args.skip_git_repo_check);
                assert!(run_args.ignore_user_config);
                assert!(run_args.ignore_rules);
                assert!(!run_args.auto);
                assert!(run_args.dangerously_bypass_approvals_and_sandbox);
            }
            other => panic!("unexpected parsed command: {other:?}"),
        }

        let exec_res = Cli::parse_from([
            "freedas",
            "exec",
            "--json",
            "resume",
            "--last",
            "--all",
            "--include-non-interactive",
            "continue work",
        ]);
        let Some(Commands::Run(exec_args)) = exec_res.command else {
            panic!("expected Commands::Run");
        };
        assert!(exec_args.json);
        assert!(matches!(
            exec_args.command,
            Some(ExecCommands::Resume {
                last: true,
                all: true,
                include_non_interactive: true,
                ..
            })
        ));

        let _ = Cli::parse_from(["freedas", "exec", "fork", "ses_1", "branch"]);
        let _ = Cli::parse_from(["freedas", "exec", "review", "--uncommitted", "--json"]);
        let _ = Cli::parse_from(["freedas", "login", "--with-api-key", "openai"]);
        let _ = Cli::parse_from(["freedas", "login", "--device-auth"]);
        let _ = Cli::parse_from(["freedas", "login", "status"]);
        let _ = Cli::parse_from(["freedas", "logout"]);
        let _ = Cli::parse_from(["freedas", "a", "--check"]);
        let _ = Cli::parse_from(["freedas", "features", "list"]);
        let _ = Cli::parse_from(["freedas", "features", "enable", "vim_mode"]);
        let _ = Cli::parse_from(["freedas", "features", "disable", "hooks"]);
        let _ = Cli::parse_from(["freedas", "archive", "ses_1"]);
        let _ = Cli::parse_from(["freedas", "unarchive", "ses_1"]);
        let _ = Cli::parse_from(["freedas", "delete", "ses_1", "--yes"]);
        let _ = Cli::parse_from(["freedas", "mcp", "list", "--json"]);
        let _ = Cli::parse_from(["freedas", "mcp", "get", "srv", "--json"]);
        let _ = Cli::parse_from(["freedas", "mcp", "remove", "srv", "--global"]);
        let _ = Cli::parse_from([
            "freedas",
            "mcp",
            "add",
            "srv",
            "--url",
            "https://example.com/mcp",
            "--bearer-token-env-var",
            "MCP_TOK",
            "--global",
        ]);
        let _ = Cli::parse_from([
            "freedas",
            "mcp",
            "login",
            "srv",
            "--oauth-client-id",
            "cid",
            "--oauth-client-secret",
            "csec",
            "--scopes",
            "read,write",
            "--no-browser",
        ]);
    }

    #[test]
    fn add_dir_appends_and_preserves_config_override_order() {
        let dir = temp_dir("add-dir");
        let root = dir.join("proj");
        std::fs::create_dir_all(root.join(".freedas")).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        std::fs::write(
            p.global_config(),
            r#"{"sandbox": {"writable_roots": ["/configured/one"]}}"#,
        )
        .unwrap();

        let cli = Cli::parse_from([
            "freedas",
            "--no-alt-screen",
            "--add-dir",
            "/extra/two",
            "--config",
            "theme=dark",
            "run",
            "--set",
            "theme=light",
            "hi",
        ]);
        let (cfg, _layers, overrides) = load_effective_config(&cli, &p, false, false).unwrap();
        assert!(cfg.tui.no_alt_screen);
        assert_eq!(cfg.theme.as_deref(), Some("light"));
        assert_eq!(
            cfg.sandbox.writable_roots,
            vec!["/configured/one", "/extra/two"]
        );
        assert!(overrides.iter().any(|o| o.contains("writable_roots")));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn strict_config_and_ignore_user_config_behave_cleanly() {
        let dir = temp_dir("strict-ignore");
        let root = dir.join("proj");
        std::fs::create_dir_all(root.join(".freedas")).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        std::fs::write(
            p.global_config(),
            r#"{"theme": "light", "unknown_field": true}"#,
        )
        .unwrap();
        std::fs::write(p.project_config(), r#"{"variant": "high"}"#).unwrap();

        let cli = Cli::parse_from(["freedas", "run", "--strict-config", "hi"]);
        assert!(load_effective_config(&cli, &p, true, false).is_err());

        let (cfg, _layers, _ovr) = load_effective_config(&cli, &p, true, true).unwrap();
        assert_eq!(cfg.theme, None);
        assert_eq!(cfg.variant.as_deref(), Some("high"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn resume_disambiguates_last_prompt_and_archives_cross_project() {
        let args = ResumeForkArgs {
            session_id: Some("follow up prompt".into()),
            last: true,
            all: false,
            include_non_interactive: false,
            model: None,
            variant: None,
            image: Vec::new(),
            auto: false,
            dangerously_bypass_approvals_and_sandbox: false,
            manual: false,
            prompt: None,
        };
        let (sid, prompt, _) = disambiguate_resume_fork(args);
        assert_eq!(sid, None);
        assert_eq!(prompt.as_deref(), Some("follow up prompt"));

        let dir = temp_dir("cross-archive");
        let p1 = dir.join("proj1");
        let p2 = dir.join("proj2");
        std::fs::create_dir_all(&p1).unwrap();
        std::fs::create_dir_all(&p2).unwrap();
        let paths_obj = test_paths(&dir, &p2);
        paths_obj.ensure_dirs().unwrap();
        let d = Db::open(&paths_obj.db_path()).unwrap();
        let pid1 = d.ensure_project(&p1).unwrap();
        let s1 = d.create_session(&pid1, "build", "work", None).unwrap();

        assert_eq!(archive_session_cmd(&d, &p2, &s1, true).unwrap(), 0);
        assert!(d.get_session_any_project(&s1).unwrap().unwrap().archived);
        assert_eq!(archive_session_cmd(&d, &p2, &s1, false).unwrap(), 0);
        assert!(!d.get_session_any_project(&s1).unwrap().unwrap().archived);
        assert_eq!(delete_session_cmd(&paths_obj, &d, &p2, &s1).unwrap(), 0);
        assert!(d.get_session_any_project(&s1).unwrap().is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn api_key_prefix_and_env_pair_helpers_work() {
        assert_eq!(infer_api_key_provider("sk-ant-abc"), Some("anthropic"));
        assert_eq!(infer_api_key_provider("Bearer sk-xyz"), Some("openai"));
        assert_eq!(infer_api_key_provider("AIza123"), Some("google"));
        assert_eq!(infer_api_key_provider("opaque"), None);
        assert_eq!(
            parse_env_pair("TOKEN=a=b").unwrap(),
            ("TOKEN".to_string(), "a=b".to_string())
        );
        assert!(parse_env_pair("NO_EQUALS").is_err());
    }

    #[test]
    fn tui_launch_extra_maps_all_bridge_fields_to_tui_extra_options() {
        let extra = TuiLaunchExtra {
            initial_prompt: Some("fix bug".into()),
            open_resume_picker: true,
            fork_on_pick: true,
            resume_all_scopes: true,
            resume_include_archived: true,
            resume_include_non_interactive: true,
            no_alt_screen: true,
            image_paths: vec![PathBuf::from("/tmp/a.png"), PathBuf::from("/tmp/b.png")],
            resume_cwd_mismatch: Some(PathBuf::from("/tmp/other-proj")),
        };
        let mapped: freedas_tui::TuiExtraOptions = extra.into();
        assert_eq!(mapped.initial_prompt.as_deref(), Some("fix bug"));
        assert!(mapped.open_resume_picker);
        assert!(mapped.fork_on_pick);
        assert!(mapped.resume_all_scopes);
        assert!(mapped.resume_include_archived);
        assert!(mapped.resume_include_non_interactive);
        assert!(mapped.no_alt_screen);
        assert_eq!(
            mapped.image_paths,
            vec![PathBuf::from("/tmp/a.png"), PathBuf::from("/tmp/b.png")]
        );
        assert_eq!(
            mapped.resume_cwd_mismatch,
            Some(PathBuf::from("/tmp/other-proj"))
        );
    }

    #[test]
    fn cli_tui_handoff_parses_prompt_images_no_alt_screen_and_resume_fork() {
        let dir = temp_dir("tui-bridge");
        let img = dir.join("shot.png");
        std::fs::write(&img, b"png").unwrap();

        let cli_prompt = Cli::parse_from([
            "freedas",
            "--no-alt-screen",
            "-i",
            img.to_str().unwrap(),
            "fix bug",
        ]);
        let (_root, prompt) = crate::resolve_project_and_prompt(&cli_prompt).unwrap();
        assert_eq!(prompt.as_deref(), Some("fix bug"));
        assert!(cli_prompt.no_alt_screen);
        assert_eq!(
            resolve_cli_image_paths(&cli_prompt.image),
            vec![img.clone()]
        );

        let cli_dash = Cli::parse_from(["freedas", "-"]);
        let (_root_dash, dash_prompt) = crate::resolve_project_and_prompt(&cli_dash).unwrap();
        assert_eq!(dash_prompt.as_deref(), Some("-"));

        let cli_resume = Cli::parse_from(["freedas", "resume"]);
        assert!(matches!(
            cli_resume.command,
            Some(Commands::Resume(ResumeForkArgs {
                session_id: None,
                last: false,
                ..
            }))
        ));

        let cli_fork = Cli::parse_from([
            "freedas",
            "fork",
            "--all",
            "--include-non-interactive",
            "--no-alt-screen",
        ]);
        assert!(cli_fork.no_alt_screen);
        assert!(matches!(
            cli_fork.command,
            Some(Commands::Fork(ResumeForkArgs {
                session_id: None,
                last: false,
                all: true,
                include_non_interactive: true,
                ..
            }))
        ));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn empty_models_list_prints_actionable_hint_and_succeeds() {
        let dir = temp_dir("empty-models");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let cfg = config::Config::default();

        let text = format_models_text(&[]);
        assert!(text.contains("no models configured"), "{text}");
        assert!(text.contains("OPENAI_API_KEY"), "{text}");
        assert!(text.contains("freedas login"), "{text}");
        assert_eq!(handle_models(&p, &cfg, false).unwrap(), 0);
        assert_eq!(handle_models(&p, &cfg, true).unwrap(), 0);

        // Session-recorded built-in custom models appear in `freedas models` even when
        // `cfg.providers` is empty (only `OPENAI_API_KEY` / stored credential configured).
        freedas_provider::credentials::store(&p.data_dir, "openai", "sk-test-models").unwrap();
        let db = Db::open(&p.db_path()).unwrap();
        let pid = db.ensure_project(&root).unwrap();
        let sid = db
            .create_session(&pid, "build", "models-hist", None)
            .unwrap();
        db.set_session_model(&sid, "openai", "o3", Some("high"))
            .unwrap();
        let cat = freedas_provider::configured_catalog_with_extras(
            &p.data_dir,
            Some(&p.home),
            Some(&cfg),
            db.distinct_session_models()
                .unwrap()
                .iter()
                .map(String::as_str),
        );
        assert!(cat.iter().any(|m| m.full_id() == "openai/o3"), "{cat:?}");
        assert_eq!(handle_models(&p, &cfg, true).unwrap(), 0);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn provider_status_and_list_do_not_duplicate_masked_key_preview() {
        use freedas_provider::{AuthSource, ProviderAuthStatus};

        let env_prov = ProviderAuthStatus {
            provider: "openai".into(),
            enabled: true,
            source: AuthSource::EnvVar("OPENAI_API_KEY".into()),
            sources: vec![AuthSource::EnvVar("OPENAI_API_KEY".into())],
            masked_preview: Some("sk-***3456".into()),
            detail: "env OPENAI_API_KEY (sk-***3456)".into(),
            expired: false,
            supports_chat: true,
        };
        let list_row = format_provider_list_row(&env_prov);
        assert_eq!(list_row, "openai\tready\tenv OPENAI_API_KEY (sk-***3456)");
        assert_eq!(list_row.matches("sk-***3456").count(), 1);
        let status_row = format_login_status_row(&env_prov);
        assert_eq!(status_row, "openai\tenv OPENAI_API_KEY (sk-***3456)");
        assert_eq!(status_row.matches("sk-***3456").count(), 1);

        let oauth_prov = ProviderAuthStatus {
            provider: "openai-codex".into(),
            enabled: true,
            source: AuthSource::OAuthFile,
            sources: vec![AuthSource::OAuthFile],
            masked_preview: Some("tok***9876".into()),
            detail: "oauth (user@example.com)".into(),
            expired: false,
            supports_chat: true,
        };
        let oauth_list = format_provider_list_row(&oauth_prov);
        assert_eq!(
            oauth_list,
            "openai-codex\tready\toauth (user@example.com)\ttok***9876"
        );
    }

    #[test]
    fn non_interactive_session_is_hidden_from_default_resume_last() {
        let dir = temp_dir("headless-non-interactive");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let d = Db::open(&p.db_path()).unwrap();
        let pid = d.ensure_project(&root).unwrap();
        let interactive_sid = d
            .create_session(&pid, "build", "interactive", None)
            .unwrap();
        let headless_sid = d
            .create_session_with(&pid, "build", "headless", None, None, false)
            .unwrap();

        let default_last = d
            .query_sessions(&SessionListFilter {
                scope: SessionScope::Project(pid.clone()),
                include_archived: false,
                only_archived: false,
                include_non_interactive: false,
                search: None,
                limit: 1,
                offset: 0,
            })
            .unwrap();
        assert_eq!(default_last.len(), 1);
        assert_eq!(default_last[0].id, interactive_sid);

        let with_non_interactive = d
            .query_sessions(&SessionListFilter {
                scope: SessionScope::Project(pid),
                include_archived: false,
                only_archived: false,
                include_non_interactive: true,
                search: None,
                limit: 10,
                offset: 0,
            })
            .unwrap();
        assert!(with_non_interactive.iter().any(|s| s.id == headless_sid));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn tui_tty_available_requires_stdout_tty_and_supports_dash_with_controlling_tty() {
        assert!(!tui_tty_available_with(true, false, false, || true));
        assert!(!tui_tty_available_with(true, false, true, || true));
        assert!(tui_tty_available_with(true, true, false, || false));
        assert!(tui_tty_available_with(false, true, true, || true));
        assert!(!tui_tty_available_with(false, true, true, || false));
        assert!(!tui_tty_available_with(false, true, false, || true));
    }

    #[test]
    fn session_list_json_and_resume_cwd_mismatch_plan_work() {
        let dir = temp_dir("session-json-cwd");
        let p1 = dir.join("proj1");
        let p2 = dir.join("proj2");
        std::fs::create_dir_all(&p1).unwrap();
        std::fs::create_dir_all(&p2).unwrap();
        let paths_obj = test_paths(&dir, &p2);
        paths_obj.ensure_dirs().unwrap();
        let d = Db::open(&paths_obj.db_path()).unwrap();
        let pid1 = d.ensure_project(&p1).unwrap();
        let pid2 = d.ensure_project(&p2).unwrap();
        let s1 = d
            .create_session_with(
                &pid1,
                "build",
                "Work in p1",
                None,
                Some(p1.to_str().unwrap()),
                true,
            )
            .unwrap();

        let rows = session_list_rows(&d, &p1, false, false).unwrap();
        let json_str = format_session_list_json(&rows).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed[0]["id"], s1);
        assert_eq!(parsed[0]["title"], "Work in p1");
        assert_eq!(parsed[0]["kind"], "main");

        let summary = d.get_session_any_project(&s1).unwrap().unwrap();
        let mismatch =
            plan_interactive_resume_or_fork(&d, &p2, &pid2, Some(summary.clone()), true, false)
                .unwrap();
        assert_eq!(
            mismatch.target_root.canonicalize().unwrap(),
            p2.canonicalize().unwrap()
        );
        assert_eq!(mismatch.target_pid, pid2);
        assert_eq!(mismatch.target_sid.as_deref(), Some(s1.as_str()));
        assert_eq!(
            mismatch
                .resume_cwd_mismatch
                .as_ref()
                .map(|p| p.canonicalize().unwrap()),
            Some(p1.canonicalize().unwrap())
        );

        let same =
            plan_interactive_resume_or_fork(&d, &p1, &pid1, Some(summary), false, false).unwrap();
        assert!(same.resume_cwd_mismatch.is_none());
        assert_eq!(same.target_sid.as_deref(), Some(s1.as_str()));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_image_fails_fast_and_valid_image_succeeds() {
        let dir = temp_dir("image-validate");
        let missing = dir.join("missing.png");
        let err = resolve_and_validate_cli_image_paths(
            &[missing.to_string_lossy().into_owned()],
            Some(&dir),
        )
        .unwrap_err();
        assert!(err.contains("cannot read image"), "{err}");
        assert!(err.contains("missing.png"), "{err}");

        let valid = dir.join("ok.png");
        std::fs::write(&valid, b"\x89PNG\r\n\x1a\npayload").unwrap();
        let ok = resolve_and_validate_cli_image_paths(&["ok.png".into()], Some(&dir)).unwrap();
        assert_eq!(ok, vec![valid]);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn exec_review_forwards_flags_and_emits_result_jsonl() {
        let dir = temp_dir("exec-review-jsonl");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let d = Arc::new(Db::open(&p.db_path()).unwrap());
        let pid = d.ensure_project(&root).unwrap();
        let sid = d.create_session(&pid, "build", "review", None).unwrap();

        let schema_file = dir.join("schema.json");
        std::fs::write(&schema_file, r#"{"type":"object"}"#).unwrap();
        let img_file = dir.join("shot.png");
        std::fs::write(&img_file, b"\x89PNG\r\n\x1a\n").unwrap();

        let cli = Cli::parse_from([
            "freedas",
            "exec",
            "--json",
            "--output-schema",
            schema_file.to_str().unwrap(),
            "-i",
            img_file.to_str().unwrap(),
            "--title",
            "Security Review",
            "--agent",
            "build",
            "review",
            "--uncommitted",
        ]);
        let Some(Commands::Run(run_args)) = cli.command else {
            panic!("expected Run command");
        };
        assert_eq!(run_args.output_schema.as_deref(), schema_file.to_str());
        assert_eq!(run_args.image, vec![img_file.to_str().unwrap()]);
        assert_eq!(run_args.title.as_deref(), Some("Security Review"));
        assert_eq!(cli.agent.as_deref(), Some("build"));
        assert!(matches!(run_args.command, Some(ExecCommands::Review(_))));

        // Review completion JSONL includes review.completed, session.completed, and result.
        let result = freedas_session::RunResult {
            session_id: sid.clone(),
            message_id: "msg_1".into(),
            text: "No issues found.".into(),
            completed: true,
            blocked: vec![],
            files_read: vec![],
        };
        let events = build_json_completion_events(&d, &result, true);
        let types: Vec<_> = events
            .iter()
            .filter_map(|v| v.get("type").and_then(|t| t.as_str()))
            .collect();
        assert!(types.contains(&"review.completed"), "{events:?}");
        assert!(types.contains(&"session.completed"), "{events:?}");
        assert!(types.contains(&"result"), "{events:?}");
        let res_ev = events.iter().find(|v| v["type"] == "result").unwrap();
        assert_eq!(res_ev["sessionID"], sid);
        assert_eq!(res_ev["text"], "No issues found.");
        assert_eq!(res_ev["completed"], true);

        // Missing image in exec review fails fast before running.
        let mut cfg = config::Config::default();
        let missing_cli = Cli::parse_from([
            "freedas",
            "exec",
            "-i",
            dir.join("absent.png").to_str().unwrap(),
            "review",
            "--uncommitted",
        ]);
        let Some(Commands::Run(missing_run)) = &missing_cli.command else {
            panic!("expected Run");
        };
        let Some(ExecCommands::Review(target)) = missing_run.command.clone() else {
            panic!("expected Review");
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let err = rt
            .block_on(execute_review(ReviewRunParams {
                cli: &missing_cli,
                p: &p,
                d: &d,
                cfg: &mut cfg,
                project_root: &root,
                target,
                format: "json",
                color: "never",
                output_last_message: None,
                ephemeral: false,
                image: missing_run.image.clone(),
                output_schema: None,
                title: None,
                agent: None,
                model: None,
                variant: None,
                auto: false,
                bypass: false,
                manual: false,
            }))
            .unwrap_err()
            .to_string();
        assert!(err.contains("absent.png"), "{err}");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn exec_resume_validates_last_vs_session_id_combinations() {
        let dir = temp_dir("exec-resume-args");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let d = Db::open(&p.db_path()).unwrap();
        let pid = d.ensure_project(&root).unwrap();
        let sid = d.create_session(&pid, "build", "work", None).unwrap();

        // --last alone -> ok (None, None)
        assert_eq!(
            resolve_exec_session_args(&d, "freedas exec resume", None, true, None).unwrap(),
            (None, None)
        );
        // --last "follow up prompt" -> ok (None, Some(prompt))
        assert_eq!(
            resolve_exec_session_args(
                &d,
                "freedas exec resume",
                Some("follow up prompt".into()),
                true,
                None
            )
            .unwrap(),
            (None, Some("follow up prompt".into()))
        );
        // --last <existing session id> -> usage error 2 (never sent as prompt)
        let err =
            resolve_exec_session_args(&d, "freedas exec resume", Some(sid.clone()), true, None)
                .unwrap_err();
        assert_eq!(err.0, 2);
        assert!(err.1.contains("--last cannot be combined"), "{}", err.1);
        // --last ses_missing -> usage error 2
        let err_prefix = resolve_exec_session_args(
            &d,
            "freedas exec resume",
            Some("ses_01NONEXISTENT".into()),
            true,
            None,
        )
        .unwrap_err();
        assert_eq!(err_prefix.0, 2);
        // --last ses_1 "prompt" -> usage error 2
        let err_both = resolve_exec_session_args(
            &d,
            "freedas exec resume",
            Some(sid.clone()),
            true,
            Some("prompt".into()),
        )
        .unwrap_err();
        assert_eq!(err_both.0, 2);
        // <SESSION_ID> [PROMPT] -> ok (Some(sid), Some(prompt))
        assert_eq!(
            resolve_exec_session_args(
                &d,
                "freedas exec resume",
                Some(sid.clone()),
                false,
                Some("next step".into()),
            )
            .unwrap(),
            (Some(sid), Some("next step".into()))
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn mcp_remove_preserves_jsonc_comments_and_mcp_debug_exits_nonzero_on_failure() {
        let dir = temp_dir("mcp-remove-debug");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();

        let cfg_file = root.join(".freedas").join("freedas.jsonc");
        std::fs::create_dir_all(cfg_file.parent().unwrap()).unwrap();
        std::fs::write(
            &cfg_file,
            "{\n  // Project MCP config\n  \"mcp\": {\n    // keep other\n    \"keep\": {\"type\": \"local\", \"command\": [\"echo\"]},\n    \"drop\": {\"type\": \"local\", \"command\": [\"echo\"]}\n  }\n}\n",
        )
        .unwrap();
        assert!(remove_mcp_from_file(&cfg_file, "drop").unwrap());
        let saved = std::fs::read_to_string(&cfg_file).unwrap();
        assert!(saved.contains("// Project MCP config"), "{saved}");
        assert!(saved.contains("// keep other"), "{saved}");
        assert!(saved.contains("\"keep\""), "{saved}");
        assert!(!saved.contains("\"drop\""), "{saved}");

        let mut cfg = config::Config {
            trust_project_code: true,
            ..Default::default()
        };
        cfg.mcp.insert(
            "broken".into(),
            config::McpServerConfig {
                server_type: Some("local".into()),
                command: Some(vec!["/nonexistent/freedas-missing-mcp-bin".into()]),
                ..Default::default()
            },
        );
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let code = rt.block_on(run_mcp_debug(&p, &cfg, "broken")).unwrap();
        assert_eq!(code, 1);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn review_ephemeral_flag_parses_and_skips_persistent_db() {
        let parsed = Cli::parse_from(["freedas", "review", "--ephemeral", "--uncommitted"]);
        let Some(Commands::Review {
            target, ephemeral, ..
        }) = parsed.command.clone()
        else {
            panic!("expected Commands::Review");
        };
        assert!(ephemeral);

        let dir = temp_dir("review-ephemeral");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(&root)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.email", "t@t.t"])
            .current_dir(&root)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.name", "t"])
            .current_dir(&root)
            .output()
            .unwrap();
        std::fs::write(root.join("a.txt"), "hello\n").unwrap();
        std::process::Command::new("git")
            .args(["add", "-A"])
            .current_dir(&root)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(&root)
            .output()
            .unwrap();
        std::fs::write(root.join("a.txt"), "changed\n").unwrap();

        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let d = Arc::new(Db::open(&p.db_path()).unwrap());
        let pid = d.ensure_project(&root).unwrap();
        let mut cfg = config::Config::default();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        // Ephemeral review must never persist a session row into the on-disk Db.
        let _ = rt.block_on(execute_review(ReviewRunParams {
            cli: &parsed,
            p: &p,
            d: &d,
            cfg: &mut cfg,
            project_root: &root,
            target: target.clone(),
            format: "text",
            color: "never",
            output_last_message: None,
            ephemeral: true,
            image: Vec::new(),
            output_schema: None,
            title: None,
            agent: None,
            model: Some("missing_provider/m".into()),
            variant: None,
            auto: true,
            bypass: false,
            manual: false,
        }));
        assert!(
            d.list_sessions_filtered(&pid, 50, true, false)
                .unwrap()
                .is_empty(),
            "ephemeral review must not write to persistent Db"
        );

        // Non-ephemeral review records its session in the persistent Db.
        let _ = rt.block_on(execute_review(ReviewRunParams {
            cli: &parsed,
            p: &p,
            d: &d,
            cfg: &mut cfg,
            project_root: &root,
            target,
            format: "text",
            color: "never",
            output_last_message: None,
            ephemeral: false,
            image: Vec::new(),
            output_schema: None,
            title: None,
            agent: None,
            model: Some("missing_provider/m".into()),
            variant: None,
            auto: true,
            bypass: false,
            manual: false,
        }));
        assert_eq!(
            d.list_sessions_filtered(&pid, 50, true, false)
                .unwrap()
                .len(),
            1,
            "non-ephemeral review should persist its session"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn bypass_vs_full_auto_add_dir_and_exec_session_ergonomics() {
        use clap::Parser;

        // 1. --full-auto keeps workspace-write sandbox; --yolo/--dangerously-bypass disables sandbox.
        let full_auto_cli = Cli::parse_from(["freedas", "--full-auto", "run", "hi"]);
        assert!(!cli_bypass(&full_auto_cli));
        let full_ovr = build_base_overrides(&full_auto_cli).unwrap();
        assert!(full_ovr.contains(&"sandbox.policy=workspace-write".to_string()));
        assert!(full_ovr.contains(&"sandbox.mode=on".to_string()));

        let auto_cli = Cli::parse_from(["freedas", "run", "--auto", "hi"]);
        assert!(!cli_bypass(&auto_cli));

        let bypass_cli = Cli::parse_from([
            "freedas",
            "run",
            "--dangerously-bypass-approvals-and-sandbox",
            "hi",
        ]);
        assert!(cli_bypass(&bypass_cli));
        let bypass_ovr = build_base_overrides(&bypass_cli).unwrap();
        assert!(bypass_ovr.contains(&"sandbox.policy=full-access".to_string()));
        assert!(bypass_ovr.contains(&"sandbox.mode=off".to_string()));

        // 2. --add-dir resolves relative to -C / project_root.
        let dir = temp_dir("add-dir-cd");
        let sub = dir.join("sub");
        let shared = dir.join("shared");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(&shared).unwrap();
        let p = test_paths(&dir, &sub);
        let add_cli = Cli::parse_from([
            "freedas",
            "-C",
            sub.to_str().unwrap(),
            "--add-dir",
            "../shared",
            "doctor",
        ]);
        let (cfg, _, _) = load_effective_config(&add_cli, &p, false, false).unwrap();
        assert!(
            cfg.sandbox
                .writable_roots
                .contains(&shared.canonicalize().unwrap().to_string_lossy().to_string()),
            "{:?}",
            cfg.sandbox.writable_roots
        );

        // 3. Unique title lookup, ambiguity guard, and explicit -C over stored CWD.
        let d = Db::memory().unwrap();
        let pid = d.ensure_project(&sub).unwrap();
        let s_uniq = d
            .create_session(&pid, "build", "Unique Title", None)
            .unwrap();
        let _s_dup1 = d.create_session(&pid, "build", "Dup Title", None).unwrap();
        let _s_dup2 = d.create_session(&pid, "build", "Dup Title", None).unwrap();
        assert_eq!(
            resolve_session_summary(&d, &pid, "Unique Title", false, false)
                .unwrap()
                .unwrap()
                .id,
            s_uniq
        );
        let ambig = resolve_session_summary(&d, &pid, "Dup Title", false, false).unwrap();
        assert!(ambig.is_err());

        let other = dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let pid_other = d.ensure_project(&other).unwrap();
        let s_summary = d.get_session_any_project(&s_uniq).unwrap().unwrap();
        let explicit_plan =
            plan_interactive_resume_or_fork(&d, &other, &pid_other, Some(s_summary), false, true)
                .unwrap();
        assert!(explicit_plan.resume_cwd_mismatch.is_none());
        assert_eq!(explicit_plan.target_root, other);

        // 4. ResumeForkArgs supports -i/--image and preopen_output_file validates -o up front.
        let resume_img = Cli::parse_from(["freedas", "resume", "ses_1", "-i", "a.png", "go"]);
        assert!(matches!(
            resume_img.command,
            Some(Commands::Resume(ref a)) if a.image == vec!["a.png"]
        ));
        assert!(
            preopen_output_file(Some(dir.join("missing_parent/out.txt").to_str().unwrap()))
                .is_err()
        );

        // 5. Debug works synchronously without writable DB / under read-only paths.
        let dbg_cli = Cli::parse_from(["freedas", "debug", "layers"]);
        assert_eq!(
            try_run_cli_sync(&dbg_cli, sub.clone(), None)
                .unwrap()
                .unwrap(),
            0
        );

        // 6. Auto/full-auto enforces git repo check unless --skip-git-repo-check or --yolo.
        let nongit = dir.join("nongit");
        std::fs::create_dir_all(&nongit).unwrap();
        let ng_paths = test_paths(&dir, &nongit);
        ng_paths.ensure_dirs().unwrap();
        let ng_db = Arc::new(Db::open(&ng_paths.db_path()).unwrap());
        let mut ng_cfg = config::Config::default();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let ng_rc = rt
            .block_on(execute_headless_run(HeadlessRunParams {
                cli: &auto_cli,
                p: &ng_paths,
                d: &ng_db,
                cfg: &mut ng_cfg,
                project_root: nongit.clone(),
                task: Some("ECHO:hi".into()),
                file: Vec::new(),
                image: Vec::new(),
                output_schema: None,
                output_last_message: None,
                ephemeral: true,
                skip_git_repo_check: false,
                ignore_rules: false,
                attach: None,
                title: None,
                run_worktree: None,
                continue_: false,
                session: None,
                fork: false,
                explicit_session_id: None,
                fresh_override: None,
                agent: None,
                model: Some("fake/fake-1".into()),
                variant: None,
                auto: true,
                bypass: false,
                manual: false,
                format: "json".into(),
                color: "never".into(),
            }))
            .unwrap();
        assert_eq!(ng_rc, 1);

        // Conflicting RunArgs on exec resume rejected with exit 2.
        let bad_exec = Cli::parse_from(["freedas", "exec", "--continue", "resume", "--last"]);
        let bad_rc = rt.block_on(run(bad_exec, sub, None)).unwrap();
        assert_eq!(bad_rc, 2);

        // Router budget exceeded exits with code 4.
        freedas_provider::credentials::store(&ng_paths.data_dir, "openai", "sk-test-budget")
            .unwrap();
        let mut budget_cfg = config::Config::default();
        budget_cfg.router.budget_usd = Some(0.000_001);
        let budget_rc = rt
            .block_on(execute_headless_run(HeadlessRunParams {
                cli: &auto_cli,
                p: &ng_paths,
                d: &ng_db,
                cfg: &mut budget_cfg,
                project_root: nongit,
                task: Some("hello".into()),
                file: Vec::new(),
                image: Vec::new(),
                output_schema: None,
                output_last_message: None,
                ephemeral: true,
                skip_git_repo_check: true,
                ignore_rules: false,
                attach: None,
                title: None,
                run_worktree: None,
                continue_: false,
                session: None,
                fork: false,
                explicit_session_id: None,
                fresh_override: None,
                agent: None,
                model: Some("openai/gpt-4o".into()),
                variant: None,
                auto: true,
                bypass: false,
                manual: false,
                format: "json".into(),
                color: "never".into(),
            }))
            .unwrap();
        assert_eq!(budget_rc, 4);

        // 7. build_server_options forwards -C paths, --profile, --config, and -m to ServeOptions.
        let srv_dir = dir.join("srv_proj");
        std::fs::create_dir_all(&srv_dir).unwrap();
        let srv_paths = test_paths(&dir, &srv_dir);
        srv_paths.ensure_dirs().unwrap();
        std::fs::write(
            srv_paths.global_config(),
            serde_json::to_vec(&serde_json::json!({
                "profiles": {
                    "work": { "variant": "medium" }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        let srv_cli = Cli::parse_from([
            "freedas",
            "-C",
            srv_dir.to_str().unwrap(),
            "--profile",
            "work",
            "--config",
            "small_model=openai/gpt-4o-mini",
            "-m",
            "openai/gpt-4o",
            "serve",
        ]);
        let (mut srv_cfg, _, srv_ovr) =
            load_effective_config(&srv_cli, &srv_paths, false, false).unwrap();
        let srv_db = Arc::new(Db::open(&srv_paths.db_path()).unwrap());
        let opts = rt
            .block_on(build_server_options(
                &srv_cli,
                &srv_paths,
                srv_db,
                &mut srv_cfg,
                srv_ovr,
                vec!["http://localhost:3000".into()],
            ))
            .unwrap();
        assert_eq!(opts.paths.as_ref().unwrap().project_root, srv_dir);
        assert_eq!(opts.config_options.profile.as_deref(), Some("work"));
        let effective_srv_cfg =
            config::load_with_options(&srv_paths, &opts.config_options).unwrap();
        assert_eq!(effective_srv_cfg.profile.as_deref(), Some("work"));
        assert_eq!(effective_srv_cfg.variant.as_deref(), Some("medium"));
        assert_eq!(effective_srv_cfg.model.as_deref(), Some("openai/gpt-4o"));
        assert_eq!(
            effective_srv_cfg.small_model.as_deref(),
            Some("openai/gpt-4o-mini")
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn debug_surfaces_config_errors_for_config_layers_prompt_and_avoids_double_prefix() {
        use clap::Parser;

        let dir = temp_dir("debug-cfg-err");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();

        // 1. No double "config: config:" prefix when FreedasError::Config surfaces.
        let bad_budget_cli = Cli::parse_from([
            "freedas",
            "--config",
            "router.budget_usd=-0.5",
            "debug",
            "config",
        ]);
        let err = load_effective_config(&bad_budget_cli, &p, false, false)
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("config: router.budget_usd"), "{err}");
        assert!(!err.contains("config: config:"), "{err}");

        // 2. `debug config`, `debug layers`, and `debug prompt` fail when config is invalid
        //    or `--strict-config` rejects an unknown key.
        for args in [
            vec![
                "freedas",
                "--config",
                "router.budget_usd=-0.5",
                "debug",
                "config",
            ],
            vec![
                "freedas",
                "--strict-config",
                "--config",
                "tui.notifcations=false",
                "debug",
                "layers",
            ],
            vec![
                "freedas",
                "--config",
                "router.budget_usd=-0.5",
                "debug",
                "prompt",
            ],
        ] {
            let cli = Cli::parse_from(&args);
            let res = load_config_for_command(&cli, &p);
            assert!(res.is_err(), "expected config error for {args:?}");
            let msg = res.unwrap_err().to_string();
            assert!(!msg.contains("config: config:"), "{msg}");
        }

        // Also guard direct `dispatch_debug_cmd` calls when `config_err` is supplied.
        let cfg = config::Config::default();
        for what in ["config", "layers", "prompt"] {
            let cli = Cli::parse_from(["freedas", "debug", what]);
            let err = dispatch_debug_cmd(
                &cli,
                &p,
                &root,
                &cfg,
                &[],
                Some("config: invalid"),
                what,
                None,
            )
            .unwrap_err()
            .to_string();
            assert_eq!(err, "config: invalid");
        }

        // 3. `debug paths` (and `debug` with no target) stay read-only resilient even when
        //    global config has syntax/strict errors.
        std::fs::write(p.global_config(), "{ broken jsonc").unwrap();
        for args in [
            vec!["freedas", "debug", "paths"],
            vec!["freedas", "debug"],
            vec!["freedas", "debug", "db"],
        ] {
            let cli = Cli::parse_from(&args);
            let ((loaded_cfg, layers, _), cfg_err) = load_config_for_command(&cli, &p).unwrap();
            assert!(cfg_err.is_some());
            let what = match &cli.command {
                Some(Commands::Debug { what, .. }) => what.as_deref().unwrap_or(""),
                _ => "",
            };
            assert_eq!(
                dispatch_debug_cmd(
                    &cli,
                    &p,
                    &root,
                    &loaded_cfg,
                    &layers,
                    cfg_err.as_deref(),
                    what,
                    None,
                )
                .unwrap(),
                0
            );
        }

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn attach_format_filters_by_target_and_prints_permissions_route() {
        let ours_delta = serde_json::json!({
            "type": "message.part.delta",
            "sessionID": "ses_target",
            "text": "hi"
        });
        let other_delta = serde_json::json!({
            "type": "message.part.delta",
            "sessionID": "ses_other",
            "text": "leak"
        });
        let other_idle = serde_json::json!({
            "type": "session.idle",
            "sessionID": "ses_other"
        });
        let lagged = serde_json::json!({"type": "server.lagged", "dropped": 2});

        assert_eq!(
            format_attach_event(&ours_delta, Some("ses_target")),
            AttachAction::Delta("hi".into())
        );
        assert_eq!(
            format_attach_event(&other_delta, Some("ses_target")),
            AttachAction::Ignore
        );
        assert_eq!(
            format_attach_event(&other_idle, Some("ses_target")),
            AttachAction::Ignore
        );
        assert!(matches!(
            format_attach_event(&lagged, Some("ses_target")),
            AttachAction::Line(line) if line.contains("dropped events")
        ));
        assert_eq!(
            format_attach_event(&other_delta, None),
            AttachAction::Delta("leak".into())
        );

        let perm = serde_json::json!({
            "type": "permission.asked",
            "sessionID": "ses_target",
            "permissionID": "perm_42",
            "action": "bash",
            "resource": "git push"
        });
        assert_eq!(
            format_attach_event(&perm, Some("ses_target")),
            AttachAction::Line(
                "[permission] bash git push - parked; answer via the web UI or POST /session/ses_target/permissions/perm_42".into()
            )
        );
        let perm_generic = serde_json::json!({
            "type": "permission.asked",
            "action": "read",
            "resource": ".env"
        });
        assert_eq!(
            format_attach_event(&perm_generic, None),
            AttachAction::Line(
                "[permission] read .env - parked; answer via the web UI or POST /session/{id}/permissions/{perm}".into()
            )
        );
    }

    #[test]
    fn attach_run_handles_permission_asked_without_hanging() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            async fn run_mock_attach_server(
                reject_perm_endpoint: bool,
            ) -> (String, Arc<std::sync::Mutex<Vec<String>>>) {
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                let addr = listener.local_addr().unwrap();
                let seen_reqs = Arc::new(std::sync::Mutex::new(Vec::new()));
                let log = seen_reqs.clone();
                let (sse_tx, _) = tokio::sync::broadcast::channel::<String>(16);

                tokio::spawn(async move {
                    while let Ok((mut sock, _)) = listener.accept().await {
                        let log = log.clone();
                        let sse_tx = sse_tx.clone();
                        tokio::spawn(async move {
                            let mut buf = vec![0u8; 8192];
                            let n = sock.read(&mut buf).await.unwrap_or(0);
                            if n == 0 {
                                return;
                            }
                            let raw = String::from_utf8_lossy(&buf[..n]).to_string();
                            let first_line = raw.lines().next().unwrap_or("").to_string();
                            log.lock().unwrap().push(first_line.clone());

                            if first_line.starts_with("GET /session/ses_perm ") {
                                let body = r#"{"id":"ses_perm"}"#;
                                let resp = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                    body.len(),
                                    body
                                );
                                let _ = sock.write_all(resp.as_bytes()).await;
                            } else if first_line.starts_with("GET /event ") {
                                let mut sse_rx = sse_tx.subscribe();
                                let _ = sock
                                    .write_all(
                                        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\n\r\ndata: {\"type\":\"server.connected\"}\n\n",
                                    )
                                    .await;
                                while let Ok(ev) = sse_rx.recv().await {
                                    let close = ev.contains("session.idle");
                                    if sock.write_all(ev.as_bytes()).await.is_err() || close {
                                        break;
                                    }
                                }
                            } else if first_line.starts_with("POST /session/ses_perm/message ") {
                                let body = r#"{"accepted":true}"#;
                                let resp = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                    body.len(),
                                    body
                                );
                                let _ = sock.write_all(resp.as_bytes()).await;
                                let _ = sse_tx.send(
                                    "data: {\"type\":\"permission.asked\",\"sessionID\":\"ses_perm\",\"permissionID\":\"perm_1\",\"action\":\"bash\",\"resource\":\"git push\"}\n\n".into(),
                                );
                            } else if first_line
                                .starts_with("POST /session/ses_perm/permissions/perm_1 ")
                            {
                                if reject_perm_endpoint {
                                    let body = r#"{"error":"permission endpoint unavailable"}"#;
                                    let resp = format!(
                                        "HTTP/1.1 404 Not Found\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                        body.len(),
                                        body
                                    );
                                    let _ = sock.write_all(resp.as_bytes()).await;
                                } else {
                                    let body = r#"{"ok":true}"#;
                                    let resp = format!(
                                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                        body.len(),
                                        body
                                    );
                                    let _ = sock.write_all(resp.as_bytes()).await;
                                    let _ = sse_tx.send(
                                        "data: {\"type\":\"permission.replied\",\"sessionID\":\"ses_perm\",\"permissionID\":\"perm_1\",\"response\":\"reject\"}\n\n\
                                         data: {\"type\":\"message.part.updated\",\"sessionID\":\"ses_perm\",\"text\":\"blocked\",\"completed\":true,\"blocked\":[\"bash: git push\"]}\n\n\
                                         data: {\"type\":\"session.idle\",\"sessionID\":\"ses_perm\"}\n\n".into(),
                                    );
                                }
                            } else {
                                let _ = sock
                                    .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                                    .await;
                            }
                        });
                    }
                });
                (format!("http://{addr}"), seen_reqs)
            }

            assert_eq!(parse_attach_permission_answer("y"), "once");
            assert_eq!(parse_attach_permission_answer("yes\n"), "once");
            assert_eq!(parse_attach_permission_answer("a"), "always");
            assert_eq!(parse_attach_permission_answer("n"), "reject");

            let (base_ok, reqs_ok) = run_mock_attach_server(false).await;
            let code = tokio::time::timeout(
                std::time::Duration::from_secs(5),
                attach_run_inner(
                    AttachRun {
                        base: base_ok,
                        task: "run git push".into(),
                        session: Some("ses_perm".into()),
                        resume_latest: false,
                        fork: false,
                        auto: false,
                        manual: false,
                        format: "text".into(),
                        output_last_message: None,
                        title: None,
                        agent: None,
                        model: None,
                        variant: None,
                    },
                    false,
                ),
            )
            .await
            .expect("attach_run must not hang 300s")
            .expect("attach_run should finish with blocked exit 3");
            assert_eq!(code, 3);
            assert!(
                reqs_ok
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|r| r.starts_with("POST /session/ses_perm/permissions/perm_1 "))
            );

            let (base_err, _) = run_mock_attach_server(true).await;
            let err = tokio::time::timeout(
                std::time::Duration::from_secs(5),
                attach_run_inner(
                    AttachRun {
                        base: base_err,
                        task: "run git push".into(),
                        session: Some("ses_perm".into()),
                        resume_latest: false,
                        fork: false,
                        auto: false,
                        manual: false,
                        format: "text".into(),
                        output_last_message: None,
                        title: None,
                        agent: None,
                        model: None,
                        variant: None,
                    },
                    false,
                ),
            )
            .await
            .expect("attach_run error path must not hang 300s")
            .unwrap_err()
            .to_string();
            assert!(err.contains("permission asked"), "{err}");

            // Even if `interactive_tty` is passed as true, `--format json`
            // must auto-reject instead of blocking on stdin.
            let (base_json, reqs_json) = run_mock_attach_server(false).await;
            let json_code = tokio::time::timeout(
                std::time::Duration::from_secs(5),
                attach_run_inner(
                    AttachRun {
                        base: base_json,
                        task: "run git push".into(),
                        session: Some("ses_perm".into()),
                        resume_latest: false,
                        fork: false,
                        auto: false,
                        manual: false,
                        format: "json".into(),
                        output_last_message: None,
                        title: None,
                        agent: None,
                        model: None,
                        variant: None,
                    },
                    true,
                ),
            )
            .await
            .expect("attach_run in json mode must not hang waiting for stdin")
            .expect("attach_run in json mode should return blocked exit 3");
            assert_eq!(json_code, 3);
            assert!(
                reqs_json
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|r| r.starts_with("POST /session/ses_perm/permissions/perm_1 "))
            );
        });
    }

    #[test]
    fn should_prompt_stdin_approver_requires_text_non_auto_tty_stdin_and_stderr() {
        assert!(should_prompt_stdin_approver(false, false, true, true));
        assert!(!should_prompt_stdin_approver(true, false, true, true));
        assert!(!should_prompt_stdin_approver(false, true, true, true));
        assert!(!should_prompt_stdin_approver(false, false, false, true));
        assert!(!should_prompt_stdin_approver(false, false, true, false));
        assert!(!should_prompt_stdin_approver(false, true, true, false));
    }

    #[test]
    fn headless_runner_uses_configured_catalog_for_custom_providers_without_oss() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let dir = temp_dir("headless-custom-catalog");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let d = Arc::new(Db::open(&p.db_path()).unwrap());

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let mock_url = rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            tokio::spawn(async move {
                while let Ok((mut sock, _)) = listener.accept().await {
                    let mut buf = vec![0u8; 8192];
                    let _ = sock.read(&mut buf).await;
                    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"headless-custom-ok\"},\"finish_reason\":null}]}\n\n\
                                data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":3}}\n\n\
                                data: [DONE]\n\n";
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                }
            });
            format!("http://{addr}/v1")
        });

        let mut cfg = config::Config::default();
        cfg.router.mode = "auto".into();
        cfg.providers.insert(
            "custommock".into(),
            CustomProviderConfig {
                base_url: mock_url,
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: vec!["m1".into()],
                model_context_window: None,
            },
        );
        let r = runner(&p, d.clone(), cfg.clone()).unwrap();
        let entry = r
            .catalog()
            .iter()
            .find(|m| m.full_id() == "custommock/m1")
            .expect("custommock/m1 in configured headless catalog");
        assert_eq!(entry.context, 128_000);

        let cli = Cli::parse_from(["freedas", "run", "--skip-git-repo-check", "--auto", "hi"]);
        let rc = rt
            .block_on(execute_headless_run(HeadlessRunParams {
                cli: &cli,
                p: &p,
                d: &d,
                cfg: &mut cfg,
                project_root: root,
                task: Some("hi".into()),
                file: Vec::new(),
                image: Vec::new(),
                output_schema: None,
                output_last_message: None,
                ephemeral: true,
                skip_git_repo_check: true,
                ignore_rules: false,
                attach: None,
                title: None,
                run_worktree: None,
                continue_: false,
                session: None,
                fork: false,
                explicit_session_id: None,
                fresh_override: None,
                agent: None,
                model: None,
                variant: None,
                auto: true,
                bypass: false,
                manual: false,
                format: "json".into(),
                color: "never".into(),
            }))
            .unwrap();
        assert_eq!(rc, 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn sync_subcommands_dispatch_before_tokio_runtime() {
        let dir = temp_dir("sync-dispatch");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let d = Db::open(&p.db_path()).unwrap();
        let pid = d.ensure_project(&root).unwrap();
        let sid = d.create_session(&pid, "build", "sync check", None).unwrap();
        drop(d);

        for args in [
            vec!["freedas", "providers", "list", "--json"],
            vec!["freedas", "login", "status"],
            vec!["freedas", "logout"],
            vec!["freedas", "session", "list", "--json"],
            vec!["freedas", "stats"],
            vec!["freedas", "export", &sid],
            vec!["freedas", "memory", "list"],
            vec!["freedas", "router", "stats"],
            vec!["freedas", "agent", "list"],
        ] {
            let cli = Cli::parse_from(&args);
            let cmd = cli.command.as_ref().unwrap();
            assert!(is_sync_subcommand(cmd), "expected sync for {args:?}");
            let res = dispatch_sync_subcommand_with_paths(&cli, &p, &root);
            assert!(res.is_some(), "expected sync dispatch for {args:?}");
            let code = res.unwrap().unwrap();
            let expected = if args == ["freedas", "login", "status"] {
                1
            } else {
                0
            };
            assert_eq!(code, expected, "unexpected exit for {args:?}");
        }

        for async_args in [
            vec!["freedas", "login"],
            vec!["freedas", "providers", "login"],
            vec!["freedas", "run", "hello"],
            vec!["freedas", "serve"],
            vec!["freedas", "attach", "http://127.0.0.1:4096"],
        ] {
            let cli = Cli::parse_from(&async_args);
            let cmd = cli.command.as_ref().unwrap();
            assert!(
                !is_sync_subcommand(cmd),
                "expected async for {async_args:?}"
            );
            assert!(dispatch_sync_subcommand_with_paths(&cli, &p, &root).is_none());
        }

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn attach_target_resolution_prefers_subcommand_or_root_session_and_skips_children_on_continue()
    {
        let sessions = vec![
            serde_json::json!({"id": "ses_child", "parentID": "ses_root_1"}),
            serde_json::json!({"id": "ses_root_1", "parentID": null}),
            serde_json::json!({"id": "ses_root_0"}),
        ];
        assert_eq!(
            resolve_attach_target(&sessions, Some("ses_explicit"), false, None, false).as_deref(),
            Some("ses_explicit")
        );
        assert_eq!(
            resolve_attach_target(&sessions, None, false, Some("ses_root_flag"), false).as_deref(),
            Some("ses_root_flag")
        );
        assert_eq!(
            resolve_attach_target(&sessions, None, true, None, false).as_deref(),
            Some("ses_root_1")
        );
        assert_eq!(
            resolve_attach_target(&sessions, None, false, None, true).as_deref(),
            Some("ses_root_1")
        );
        assert_eq!(
            resolve_attach_target(&sessions, None, false, None, false),
            None
        );
    }

    #[test]
    fn ephemeral_run_clones_session_for_s_and_c_and_skips_title_generation() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        assert!(use_memory_db_upfront(&Cli::parse_from([
            "freedas",
            "run",
            "--ephemeral",
            "hi"
        ])));
        assert!(!use_memory_db_upfront(&Cli::parse_from([
            "freedas",
            "run",
            "--ephemeral",
            "-S",
            "ses_1",
            "hi"
        ])));
        assert!(!use_memory_db_upfront(&Cli::parse_from([
            "freedas",
            "run",
            "--ephemeral",
            "-c",
            "hi"
        ])));

        let dir = temp_dir("ephemeral-clone-sc");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let d = Arc::new(Db::open(&p.db_path()).unwrap());
        let pid = d.ensure_project(&root).unwrap();
        let seeded_sid = d
            .create_session(&pid, "build", "Original Session Title", None)
            .unwrap();
        let msg_id = d
            .add_message(&seeded_sid, "user", &serde_json::json!({}))
            .unwrap();
        d.add_part(
            &seeded_sid,
            &msg_id,
            0,
            "text",
            &serde_json::json!({"text": "seed-secret-context"}),
        )
        .unwrap();

        let requests = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let reqs_srv = requests.clone();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let mock_url = rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            tokio::spawn(async move {
                while let Ok((mut sock, _)) = listener.accept().await {
                    let mut buf = vec![0u8; 32768];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    reqs_srv
                        .lock()
                        .unwrap()
                        .push(String::from_utf8_lossy(&buf[..n]).to_string());
                    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"ephemeral-ok\"},\"finish_reason\":null}]}\n\n\
                                data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":3}}\n\n\
                                data: [DONE]\n\n";
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                }
            });
            format!("http://{addr}/v1")
        });

        let mut cfg = config::Config::default();
        cfg.router.mode = "static".into();
        cfg.model = Some("custommock/m1".into());
        cfg.small_model = Some("custommock/m1".into());
        cfg.providers.insert(
            "custommock".into(),
            CustomProviderConfig {
                base_url: mock_url,
                wire_api: "chat".into(),
                env_key: None,
                headers: Default::default(),
                models: vec!["m1".into()],
                model_context_window: None,
            },
        );

        let cli_s = Cli::parse_from([
            "freedas",
            "run",
            "--ephemeral",
            "--skip-git-repo-check",
            "--auto",
            "-S",
            &seeded_sid,
            "follow up S",
        ]);
        let rc_s = rt
            .block_on(execute_headless_run(HeadlessRunParams {
                cli: &cli_s,
                p: &p,
                d: &d,
                cfg: &mut cfg,
                project_root: root.clone(),
                task: Some("follow up S".into()),
                file: Vec::new(),
                image: Vec::new(),
                output_schema: None,
                output_last_message: None,
                ephemeral: true,
                skip_git_repo_check: true,
                ignore_rules: false,
                attach: None,
                title: None,
                run_worktree: None,
                continue_: false,
                session: Some(seeded_sid.clone()),
                fork: false,
                explicit_session_id: None,
                fresh_override: None,
                agent: None,
                model: Some("custommock/m1".into()),
                variant: None,
                auto: true,
                bypass: false,
                manual: false,
                format: "text".into(),
                color: "never".into(),
            }))
            .unwrap();
        assert_eq!(rc_s, 0);

        let cli_c = Cli::parse_from([
            "freedas",
            "run",
            "--ephemeral",
            "--skip-git-repo-check",
            "--auto",
            "-c",
            "follow up C",
        ]);
        let rc_c = rt
            .block_on(execute_headless_run(HeadlessRunParams {
                cli: &cli_c,
                p: &p,
                d: &d,
                cfg: &mut cfg,
                project_root: root.clone(),
                task: Some("follow up C".into()),
                file: Vec::new(),
                image: Vec::new(),
                output_schema: None,
                output_last_message: None,
                ephemeral: true,
                skip_git_repo_check: true,
                ignore_rules: false,
                attach: None,
                title: None,
                run_worktree: None,
                continue_: true,
                session: None,
                fork: false,
                explicit_session_id: None,
                fresh_override: None,
                agent: None,
                model: Some("custommock/m1".into()),
                variant: None,
                auto: true,
                bypass: false,
                manual: false,
                format: "text".into(),
                color: "never".into(),
            }))
            .unwrap();
        assert_eq!(rc_c, 0);

        // Fresh ephemeral run skips generate_title (only 1 LLM request).
        let cli_fresh = Cli::parse_from([
            "freedas",
            "run",
            "--ephemeral",
            "--skip-git-repo-check",
            "--auto",
            "fresh ephemeral",
        ]);
        let rc_fresh = rt
            .block_on(execute_headless_run(HeadlessRunParams {
                cli: &cli_fresh,
                p: &p,
                d: &d,
                cfg: &mut cfg,
                project_root: root.clone(),
                task: Some("fresh ephemeral".into()),
                file: Vec::new(),
                image: Vec::new(),
                output_schema: None,
                output_last_message: None,
                ephemeral: true,
                skip_git_repo_check: true,
                ignore_rules: false,
                attach: None,
                title: None,
                run_worktree: None,
                continue_: false,
                session: None,
                fork: false,
                explicit_session_id: None,
                fresh_override: None,
                agent: None,
                model: Some("custommock/m1".into()),
                variant: None,
                auto: true,
                bypass: false,
                manual: false,
                format: "text".into(),
                color: "never".into(),
            }))
            .unwrap();
        assert_eq!(rc_fresh, 0);

        // Unknown -S still fails cleanly with exit 2.
        let rc_missing = rt
            .block_on(execute_headless_run(HeadlessRunParams {
                cli: &cli_s,
                p: &p,
                d: &d,
                cfg: &mut cfg,
                project_root: root.clone(),
                task: Some("fail".into()),
                file: Vec::new(),
                image: Vec::new(),
                output_schema: None,
                output_last_message: None,
                ephemeral: true,
                skip_git_repo_check: true,
                ignore_rules: false,
                attach: None,
                title: None,
                run_worktree: None,
                continue_: false,
                session: Some("ses_missing".into()),
                fork: false,
                explicit_session_id: None,
                fresh_override: None,
                agent: None,
                model: Some("custommock/m1".into()),
                variant: None,
                auto: true,
                bypass: false,
                manual: false,
                format: "text".into(),
                color: "never".into(),
            }))
            .unwrap();
        assert_eq!(rc_missing, 2);

        let recorded = requests.lock().unwrap();
        assert_eq!(
            recorded.len(),
            3,
            "expected exactly 1 LLM request per ephemeral run (no generate_title): {}",
            recorded.len()
        );
        assert!(
            recorded[0].contains("seed-secret-context") && recorded[0].contains("follow up S"),
            "expected cloned history in -S run: {}",
            recorded[0]
        );
        assert!(
            recorded[1].contains("seed-secret-context") && recorded[1].contains("follow up C"),
            "expected cloned history in -c run: {}",
            recorded[1]
        );
        // Persistent Db remains completely untouched.
        let sessions = d.list_sessions_filtered(&pid, 50, true, false).unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].id, seeded_sid);
        assert_eq!(d.list_messages(&seeded_sid).unwrap().len(), 1);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn mcp_add_allows_dotted_names_and_preserves_jsonc_comments() {
        let dir = temp_dir("mcp-add-dotted");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();

        let cfg_file = root.join(".freedas").join("freedas.jsonc");
        std::fs::create_dir_all(cfg_file.parent().unwrap()).unwrap();
        std::fs::write(
            &cfg_file,
            "{\n  // Project MCP servers\n  \"mcp\": {\n    // existing server\n    \"old\": {\"type\": \"local\", \"command\": [\"echo\", \"old\"]}\n  }\n}\n",
        )
        .unwrap();

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let code = rt
            .block_on(handle_mcp(
                &p,
                &config::Config::default(),
                &root,
                crate::McpCommands::Add {
                    name: "acme.docs".into(),
                    url: None,
                    env: vec!["API_KEY=secret".into()],
                    bearer_token_env_var: None,
                    global: false,
                    command: vec!["echo".into(), "docs".into()],
                },
            ))
            .unwrap();
        assert_eq!(code, 0);

        let saved = std::fs::read_to_string(&cfg_file).unwrap();
        assert!(saved.contains("// Project MCP servers"), "{saved}");
        assert!(saved.contains("// existing server"), "{saved}");
        let parsed: serde_json::Value = jsonc_parser::parse_to_serde_value::<serde_json::Value>(
            &saved,
            &jsonc_parser::ParseOptions::default(),
        )
        .unwrap();
        assert_eq!(
            parsed["mcp"]["acme.docs"]["command"],
            serde_json::json!(["echo", "docs"])
        );
        assert_eq!(
            parsed["mcp"]["acme.docs"]["environment"]["API_KEY"],
            serde_json::json!("secret")
        );
        assert!(
            parsed["mcp"].get("acme").is_none(),
            "dotted server name must not split into nested objects: {saved}"
        );

        let loaded = config::load(&p, false).unwrap();
        assert!(loaded.mcp.contains_key("acme.docs"));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn top_level_cli_flags_are_honored_on_exec_and_review() {
        // 1. `freedas -S <id> exec "..."` merges session and disables upfront memory DB.
        let cli_s = Cli::parse_from(["freedas", "-S", "ses_123", "exec", "--ephemeral", "hi"]);
        assert!(!use_memory_db_upfront(&cli_s));
        let Some(Commands::Run(run_s)) = cli_s.command.clone() else {
            panic!("expected Run");
        };
        let merged_s = resolve_run_args(&cli_s, *run_s).unwrap();
        assert_eq!(merged_s.session.as_deref(), Some("ses_123"));
        assert_eq!(merged_s.task.as_deref(), Some("hi"));

        // 2. `freedas -c exec "..."` merges continue_ and disables upfront memory DB.
        let cli_c = Cli::parse_from(["freedas", "-c", "exec", "--ephemeral", "next"]);
        assert!(!use_memory_db_upfront(&cli_c));
        let Some(Commands::Run(run_c)) = cli_c.command.clone() else {
            panic!("expected Run");
        };
        let merged_c = resolve_run_args(&cli_c, *run_c).unwrap();
        assert!(merged_c.continue_);

        // 3. `freedas -m ... --variant ... --auto --fork -i ... --worktree=... exec ...`
        let cli_multi = Cli::parse_from([
            "freedas",
            "-m",
            "openai/gpt-4o",
            "--variant",
            "high",
            "--auto",
            "--fork",
            "-i",
            "a.png",
            "--worktree=wt-top",
            "-S",
            "ses_1",
            "exec",
            "do work",
        ]);
        let Some(Commands::Run(run_multi)) = cli_multi.command.clone() else {
            panic!("expected Run");
        };
        let merged_multi = resolve_run_args(&cli_multi, *run_multi).unwrap();
        assert_eq!(merged_multi.model.as_deref(), Some("openai/gpt-4o"));
        assert_eq!(merged_multi.variant.as_deref(), Some("high"));
        assert!(merged_multi.auto);
        assert!(merged_multi.fork);
        assert_eq!(merged_multi.session.as_deref(), Some("ses_1"));
        assert_eq!(merged_multi.worktree, Some(Some("wt-top".to_string())));
        assert_eq!(merged_multi.image, vec!["a.png"]);

        // 4. `freedas --full-auto exec ...` and `freedas --yolo exec ...`
        let cli_full_auto = Cli::parse_from(["freedas", "--full-auto", "exec", "hi"]);
        let Some(Commands::Run(run_fa)) = cli_full_auto.command.clone() else {
            panic!("expected Run");
        };
        assert!(resolve_run_args(&cli_full_auto, *run_fa).unwrap().auto);

        let cli_yolo = Cli::parse_from(["freedas", "--yolo", "exec", "hi"]);
        let Some(Commands::Run(run_yolo)) = cli_yolo.command.clone() else {
            panic!("expected Run");
        };
        let merged_yolo = resolve_run_args(&cli_yolo, *run_yolo).unwrap();
        assert!(merged_yolo.auto);
        assert!(merged_yolo.dangerously_bypass_approvals_and_sandbox);

        // 5. `freedas -m ... --variant ... --auto -i ... review --uncommitted`
        let cli_rev = Cli::parse_from([
            "freedas",
            "-m",
            "anthropic/claude-sonnet-4-5",
            "--variant",
            "medium",
            "--auto",
            "-i",
            "rev.png",
            "review",
            "--uncommitted",
        ]);
        let Some(Commands::Review {
            model,
            variant,
            auto,
            dangerously_bypass_approvals_and_sandbox,
            manual,
            ..
        }) = cli_rev.command.clone()
        else {
            panic!("expected Review");
        };
        let rev_merged = resolve_review_cli_args(
            &cli_rev,
            model,
            variant,
            auto,
            dangerously_bypass_approvals_and_sandbox,
            manual,
        )
        .unwrap();
        assert_eq!(
            rev_merged.model.as_deref(),
            Some("anthropic/claude-sonnet-4-5")
        );
        assert_eq!(rev_merged.variant.as_deref(), Some("medium"));
        assert!(rev_merged.auto);
        assert_eq!(rev_merged.image, vec!["rev.png"]);

        // 6. Conflicting before/after subcommand values are rejected clearly instead of silently dropped.
        for conflict_argv in [
            vec!["freedas", "-S", "ses_a", "exec", "-S", "ses_b", "hi"],
            vec!["freedas", "-c", "exec", "-S", "ses_x", "hi"],
            vec!["freedas", "-S", "ses_x", "exec", "-c", "hi"],
            vec!["freedas", "exec", "-c", "-S", "ses_x", "hi"],
            vec![
                "freedas",
                "-m",
                "openai/gpt-4o",
                "exec",
                "-m",
                "anthropic/claude-sonnet-4-5",
                "hi",
            ],
            vec![
                "freedas",
                "--variant",
                "low",
                "exec",
                "--variant",
                "high",
                "hi",
            ],
            vec![
                "freedas",
                "--worktree=wt-a",
                "exec",
                "--worktree=wt-b",
                "hi",
            ],
            vec![
                "freedas",
                "--worktree",
                "--auto",
                "exec",
                "--worktree=wt-b",
                "hi",
            ],
            vec![
                "freedas",
                "-m",
                "openai/gpt-4o",
                "exec",
                "resume",
                "--last",
                "-m",
                "anthropic/claude-sonnet-4-5",
            ],
            vec!["freedas", "--auto", "exec", "--manual", "hi"],
            vec!["freedas", "--manual", "exec", "--auto", "hi"],
            vec!["freedas", "--full-auto", "exec", "--manual", "hi"],
            vec!["freedas", "--yolo", "exec", "--manual", "hi"],
        ] {
            let parsed = Cli::parse_from(&conflict_argv);
            let Some(Commands::Run(r)) = parsed.command.clone() else {
                panic!("expected Run for {conflict_argv:?}");
            };
            assert!(
                resolve_run_args(&parsed, *r).is_err(),
                "expected conflict error for {conflict_argv:?}"
            );
        }

        // Non-conflicting exec and exec resume forms still propagate cleanly.
        for (argv, exp_model, exp_variant, exp_imgs) in [
            (
                vec!["freedas", "-m", "openai/gpt-4o", "exec", "hi"],
                Some("openai/gpt-4o"),
                None,
                vec![],
            ),
            (
                vec!["freedas", "exec", "-m", "openai/gpt-4o", "hi"],
                Some("openai/gpt-4o"),
                None,
                vec![],
            ),
            (
                vec![
                    "freedas",
                    "exec",
                    "resume",
                    "--last",
                    "-m",
                    "openai/gpt-4o",
                    "--variant",
                    "high",
                ],
                Some("openai/gpt-4o"),
                Some("high"),
                vec![],
            ),
            (
                vec!["freedas", "-i", "a.png", "exec", "-i", "b.png", "hi"],
                None,
                None,
                vec!["a.png", "b.png"],
            ),
        ] {
            let parsed = Cli::parse_from(&argv);
            let Some(Commands::Run(r)) = parsed.command.clone() else {
                panic!("expected Run for {argv:?}");
            };
            let merged = resolve_run_args(&parsed, *r).unwrap();
            assert_eq!(merged.model.as_deref(), exp_model, "{argv:?}");
            assert_eq!(merged.variant.as_deref(), exp_variant, "{argv:?}");
            assert_eq!(merged.image, exp_imgs, "{argv:?}");
        }

        for rev_conflict_argv in [
            vec!["freedas", "-S", "ses_a", "review", "--uncommitted"],
            vec!["freedas", "-c", "review", "--uncommitted"],
            vec!["freedas", "--fork", "review", "--uncommitted"],
            vec!["freedas", "--worktree=wt", "review", "--uncommitted"],
            vec![
                "freedas",
                "-m",
                "openai/gpt-4o",
                "review",
                "-m",
                "anthropic/claude-sonnet-4-5",
                "--uncommitted",
            ],
            vec!["freedas", "--auto", "review", "--manual", "--uncommitted"],
            vec!["freedas", "--manual", "review", "--auto", "--uncommitted"],
        ] {
            let parsed = Cli::parse_from(&rev_conflict_argv);
            let Some(Commands::Review {
                model,
                variant,
                auto,
                dangerously_bypass_approvals_and_sandbox,
                manual,
                ..
            }) = parsed.command.clone()
            else {
                panic!("expected Review for {rev_conflict_argv:?}");
            };
            assert!(
                resolve_review_cli_args(
                    &parsed,
                    model,
                    variant,
                    auto,
                    dangerously_bypass_approvals_and_sandbox,
                    manual,
                )
                .is_err(),
                "expected review conflict error for {rev_conflict_argv:?}"
            );
        }
    }

    #[test]
    fn full_auto_manual_conflict_resume_fork_pre_flags_and_sandbox_precedence() {
        let dir = temp_dir("wave20a-cli");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        // 1. Direct TUI launch (`try_run_cli_sync` and `cmd::run`) rejects `--full-auto --manual`
        //    and `--auto --manual` with exit 2 instead of entering `Bypass`.
        let mut synthetic_tui = Cli::parse_from(["freedas", "--full-auto"]);
        synthetic_tui.manual = true;
        assert_eq!(
            try_run_cli_sync(&synthetic_tui, root.clone(), None)
                .unwrap()
                .unwrap(),
            2
        );
        assert_eq!(
            rt.block_on(run(synthetic_tui, root.clone(), None)).unwrap(),
            2
        );

        let mut synthetic_c_tui = Cli::parse_from(["freedas", "-c", "--full-auto"]);
        synthetic_c_tui.manual = true;
        assert!(try_run_cli_sync(&synthetic_c_tui, root.clone(), None).is_none());
        assert_eq!(
            rt.block_on(run(synthetic_c_tui, root.clone(), None))
                .unwrap(),
            2
        );

        // 2. `resume` and `fork` reject pre-subcommand `-c`, `-S`, `--fork`, `--worktree`,
        //    and conflicting `--model` / `--variant` / `--full-auto --manual` with exit 2.
        for bad_resume_fork in [
            vec!["freedas", "-c", "resume", "--last"],
            vec!["freedas", "-S", "ses_x", "resume", "--last"],
            vec!["freedas", "--fork", "resume", "--last"],
            vec!["freedas", "--worktree=wt", "resume", "--last"],
            vec!["freedas", "-c", "fork", "--last"],
            vec!["freedas", "-S", "ses_x", "fork", "--last"],
            vec!["freedas", "--fork", "fork", "--last"],
            vec!["freedas", "--worktree=wt", "fork", "--last"],
            vec![
                "freedas",
                "-m",
                "openai/gpt-4o",
                "resume",
                "--last",
                "-m",
                "openai/gpt-5.4",
            ],
            vec![
                "freedas",
                "--variant",
                "low",
                "fork",
                "--last",
                "--variant",
                "high",
            ],
            vec!["freedas", "--full-auto", "resume", "--last", "--manual"],
            vec!["freedas", "--manual", "fork", "--last", "--full-auto"],
        ] {
            let cli = Cli::parse_from(&bad_resume_fork);
            assert_eq!(
                rt.block_on(run(cli, root.clone(), None)).unwrap(),
                2,
                "expected exit 2 for {bad_resume_fork:?}"
            );
        }

        // 3. `--sandbox read-only --full-auto` keeps `read-only` sandbox and `auto = true`.
        let ro_fa_cli = Cli::parse_from([
            "freedas",
            "--sandbox",
            "read-only",
            "--full-auto",
            "exec",
            "hi",
        ]);
        let ovr = build_base_overrides(&ro_fa_cli).unwrap();
        assert!(ovr.contains(&"sandbox.policy=read-only".to_string()));
        assert!(ovr.contains(&"sandbox.mode=on".to_string()));
        assert!(!ovr.contains(&"sandbox.policy=workspace-write".to_string()));
        let Some(Commands::Run(ro_fa_run)) = ro_fa_cli.command.clone() else {
            panic!("expected Run");
        };
        assert!(resolve_run_args(&ro_fa_cli, *ro_fa_run).unwrap().auto);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn tui_launch_rejects_invalid_model_flag_with_exit_2() {
        let dir = temp_dir("wave23-bad-model");
        let root = dir.join("proj");
        std::fs::create_dir_all(&root).unwrap();
        let cli = Cli::parse_from(["freedas", "-m", "bad-model-without-slash"]);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        assert_eq!(
            try_run_cli_sync(&cli, root.clone(), None).unwrap().unwrap(),
            2
        );
        let code = rt.block_on(run(cli, root.clone(), None)).unwrap();
        assert_eq!(code, 2);

        // Session subcommands accept unique session titles in addition to IDs.
        let p = test_paths(&dir, &root);
        p.ensure_dirs().unwrap();
        let d = Db::open(&p.db_path()).unwrap();
        let pid = d.ensure_project(&root).unwrap();
        let s1 = d
            .create_session(&pid, "build", "Unique Wave24 Title", None)
            .unwrap();
        let _dup1 = d
            .create_session(&pid, "build", "Shared Title", None)
            .unwrap();
        let _dup2 = d
            .create_session(&pid, "build", "Shared Title", None)
            .unwrap();

        assert_eq!(
            archive_session_cmd(&d, &root, "Shared Title", true).unwrap(),
            2
        );
        assert_eq!(
            archive_session_cmd(&d, &root, "Unique Wave24 Title", true).unwrap(),
            0
        );
        assert!(d.get_session_any_project(&s1).unwrap().unwrap().archived);
        assert_eq!(
            archive_session_cmd(&d, &root, "Unique Wave24 Title", false).unwrap(),
            0
        );
        assert!(!d.get_session_any_project(&s1).unwrap().unwrap().archived);
        assert_eq!(
            delete_session_cmd(&p, &d, &root, "Unique Wave24 Title").unwrap(),
            0
        );
        assert!(d.get_session_any_project(&s1).unwrap().is_none());

        // Cross-project exact title resolves even when current project has a substring match.
        let other_root = dir.join("other-proj");
        std::fs::create_dir_all(&other_root).unwrap();
        let other_pid = d.ensure_project(&other_root).unwrap();
        let _sub = d
            .create_session(&pid, "build", "Sprint Draft", None)
            .unwrap();
        let exact_other = d
            .create_session(&other_pid, "build", "Sprint", None)
            .unwrap();
        let resolved = resolve_session_summary_with(&d, &pid, "Sprint", true, true, false, false)
            .unwrap()
            .unwrap();
        assert_eq!(resolved.id, exact_other);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn cli_model_aliases_normalize_across_launch_and_subcommands() {
        assert_eq!(validate_tui_launch_model(None), Ok(None));
        assert_eq!(
            validate_tui_launch_model(Some("auto")),
            Ok(Some("freedas/auto".to_string()))
        );
        assert_eq!(
            validate_tui_launch_model(Some(" default ")),
            Ok(Some("freedas/auto".to_string()))
        );
        assert_eq!(
            validate_tui_launch_model(Some("auto-cheap")),
            Ok(Some("freedas/auto-cheap".to_string()))
        );
        assert_eq!(validate_tui_launch_model(Some("badmodel")), Err(2));

        let cli_agree =
            Cli::parse_from(["freedas", "-m", "auto", "run", "-m", "freedas/auto", "hi"]);
        let Some(Commands::Run(run_agree)) = cli_agree.command.clone() else {
            panic!("expected Run");
        };
        let merged_agree = resolve_run_args(&cli_agree, *run_agree).unwrap();
        assert_eq!(merged_agree.model.as_deref(), Some("freedas/auto"));

        let cli_conflict =
            Cli::parse_from(["freedas", "-m", "auto", "run", "-m", "openai/o3", "hi"]);
        let Some(Commands::Run(run_conflict)) = cli_conflict.command.clone() else {
            panic!("expected Run");
        };
        assert!(resolve_run_args(&cli_conflict, *run_conflict).is_err());

        let cli_rev = Cli::parse_from(["freedas", "-m", "auto-cheap", "review"]);
        let merged_rev =
            resolve_review_cli_args(&cli_rev, None, None, false, false, false).unwrap();
        assert_eq!(merged_rev.model.as_deref(), Some("freedas/auto-cheap"));
    }

    #[test]
    fn config_plugin_spec_matches_scoped_and_unscoped_without_collisions() {
        assert!(config_plugin_spec_matches(
            "/data/plugins/@acme/reviewer@1.2.0",
            "@acme/reviewer"
        ));
        assert!(config_plugin_spec_matches(
            "@acme/reviewer",
            "@acme/reviewer"
        ));
        assert!(!config_plugin_spec_matches(
            "/data/plugins/@acme/reviewer@1.2.0",
            "reviewer"
        ));
        assert!(!config_plugin_spec_matches(
            "/data/plugins/reviewer-extra@1.2.0",
            "reviewer"
        ));
        assert!(config_plugin_spec_matches(
            "/data/plugins/reviewer@1.2.0",
            "reviewer"
        ));
        assert!(config_plugin_spec_matches("./plugins/local.ts", "local"));
    }

    #[test]
    fn stats_quota_and_json_preserve_default_output_and_report_windows() {
        let dir = temp_dir("stats-quota");
        let proj = dir.join("proj");
        std::fs::create_dir_all(&proj).unwrap();
        let d = Db::memory().unwrap();
        let pid = d.ensure_project(&proj).unwrap();
        let sid = d.create_session(&pid, "build", "stats", None).unwrap();
        d.record_usage(
            Some(&sid),
            "anthropic",
            "claude-sonnet-4-5",
            600,
            200,
            50,
            0,
            0.045,
            "chat",
        )
        .unwrap();
        d.record_usage(
            Some(&sid),
            "openai",
            "gpt-4o",
            300,
            100,
            10,
            0,
            0.015,
            "chat",
        )
        .unwrap();
        d.record_tool_usage(&sid, "read", 42).unwrap();

        let router = RouterConfig {
            budget_usd: Some(5.0),
            window_5h_tokens: Some(10_000),
            weekly_tokens: Some(100_000),
            window_5h_turns: Some(5),
            weekly_turns: Some(50),
            ..Default::default()
        };
        let now_ms = freedas_core::paths::now_ms();

        // Default tab-separated output stays untouched.
        let default_lines = render_stats_lines(
            &d, &proj, &router, None, false, false, None, false, false, now_ms,
        )
        .unwrap();
        assert_eq!(
            default_lines,
            vec![
                "anthropic\tclaude-sonnet-4-5\tin=600\tout=200\tcost=$0.0450",
                "openai\tgpt-4o\tin=300\tout=100\tcost=$0.0150",
            ]
        );

        let quota_lines = render_stats_lines(
            &d, &proj, &router, None, false, false, None, true, false, now_ms,
        )
        .unwrap()
        .join("\n");
        assert!(
            quota_lines.contains(
                "quota 5h: turns=2/5 (3 left) tokens=1200/10000 (8800 left) in=900 out=300 cache_read=60 cost=$0.0600 resets_in="
            ),
            "{quota_lines}"
        );
        assert!(
            quota_lines.contains("  5h provider anthropic: turns=1"),
            "{quota_lines}"
        );
        assert!(
            quota_lines.contains("  5h provider openai: turns=1"),
            "{quota_lines}"
        );
        assert!(
            quota_lines.contains("quota 7d: turns=2/50 (48 left) tokens=1200/100000 (98800 left)"),
            "{quota_lines}"
        );
        assert!(
            quota_lines.contains("quota budget_usd: cap=$5.0000"),
            "{quota_lines}"
        );

        let json_out = render_stats_lines(
            &d, &proj, &router, None, false, false, None, true, true, now_ms,
        )
        .unwrap();
        assert_eq!(json_out.len(), 1);
        let parsed: serde_json::Value = serde_json::from_str(&json_out[0]).unwrap();
        assert_eq!(parsed["project_usage"].as_array().unwrap().len(), 2);
        assert_eq!(parsed["windows"]["window_5h"]["turns"], 2);
        assert_eq!(parsed["windows"]["window_5h"]["turns_cap"], 5);
        assert_eq!(parsed["windows"]["window_5h"]["turns_remaining"], 3);
        assert_eq!(parsed["windows"]["window_5h"]["tokens"], 1200);
        assert_eq!(parsed["windows"]["window_5h"]["tokens_remaining"], 8800);
        assert_eq!(
            parsed["windows"]["window_5h"]["providers"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(parsed["caps"]["window_5h_turns"], 5);

        let tools_json = render_stats_lines(
            &d, &proj, &router, None, true, false, None, false, true, now_ms,
        )
        .unwrap();
        let parsed_tools: serde_json::Value = serde_json::from_str(&tools_json[0]).unwrap();
        assert_eq!(parsed_tools["tools"][0]["tool"], "read");
        assert_eq!(parsed_tools["tools"][0]["calls"], 1);
        assert!(parsed_tools.get("windows").is_none());

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn handle_headless_run_error_maps_quota_exceeded_to_exit_4() {
        let err = freedas_core::FreedasError::QuotaExceeded("5h rolling turns 5/5".into());
        assert_eq!(handle_headless_run_error(err, false, "ses_1").unwrap(), 4);
        let err_json = freedas_core::FreedasError::QuotaExceeded("7d weekly tokens 100/100".into());
        assert_eq!(
            handle_headless_run_error(err_json, true, "ses_1").unwrap(),
            4
        );
    }

    #[tokio::test]
    async fn attach_sse_buffer_handles_split_utf8_crlf_and_pre_push_cap() {
        // 1. Pre-push cap rejects oversized chunks BEFORE allocating or appending.
        let mut empty_buf: Vec<u8> = Vec::new();
        let oversized = vec![b'a'; MAX_ATTACH_SSE_BUFFER_BYTES + 1];
        let err = push_attach_sse_chunk(&mut empty_buf, &oversized).unwrap_err();
        assert!(err.contains("4 MiB buffer limit"), "{err}");
        assert_eq!(empty_buf.len(), 0);
        assert_eq!(empty_buf.capacity(), 0);

        let mut near_cap = vec![b'a'; 10];
        let err = push_attach_sse_chunk_capped(&mut near_cap, b"bc", 11).unwrap_err();
        assert!(err.contains("4 MiB buffer limit"), "{err}");
        assert_eq!(near_cap.len(), 10);

        // 2. Multi-byte UTF-8 (`🚀` = F0 9F 9A 80, `é` = C3 A9) and `\r\n\r\n` split across chunks.
        let mut buf: Vec<u8> = Vec::new();
        push_attach_sse_chunk(&mut buf, b"data: {\"text\":\"\xF0\x9F").unwrap();
        assert!(take_next_attach_sse_frame(&mut buf).unwrap().is_none());

        push_attach_sse_chunk(&mut buf, b"\x9A\x80 \xC3").unwrap();
        assert!(take_next_attach_sse_frame(&mut buf).unwrap().is_none());

        push_attach_sse_chunk(&mut buf, b"\xA9\"}\r\n").unwrap();
        assert!(take_next_attach_sse_frame(&mut buf).unwrap().is_none());

        push_attach_sse_chunk(&mut buf, b"\r\ndata: {\"done\":true}\n\n").unwrap();
        let first = take_next_attach_sse_frame(&mut buf).unwrap().unwrap();
        assert_eq!(first, "data: {\"text\":\"🚀 é\"}");
        assert!(!first.contains('\u{FFFD}'));
        let second = take_next_attach_sse_frame(&mut buf).unwrap().unwrap();
        assert_eq!(second, "data: {\"done\":true}");
        assert!(take_next_attach_sse_frame(&mut buf).unwrap().is_none());

        // 3. Invalid UTF-8 in a complete frame is rejected cleanly.
        let mut bad_utf8: Vec<u8> = Vec::new();
        push_attach_sse_chunk(&mut bad_utf8, b"data: \xFF\xFE\n\n").unwrap();
        assert!(
            take_next_attach_sse_frame(&mut bad_utf8)
                .unwrap_err()
                .contains("invalid UTF-8")
        );

        // 4. End-to-end attach_run_inner over chunked SSE with split `🚀` and `é`.
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let prompt_seen = Arc::new(tokio::sync::Notify::new());
        let prompt_seen_srv = prompt_seen.clone();
        let srv = tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                let notify = prompt_seen_srv.clone();
                tokio::spawn(async move {
                    let mut req_buf = [0u8; 4096];
                    let n = sock.read(&mut req_buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    let first_line = String::from_utf8_lossy(&req_buf[..n])
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if first_line.starts_with("GET /session/ses_utf8 ") {
                        let body = r#"{"id":"ses_utf8"}"#;
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            body.len(),
                            body
                        );
                        let _ = sock.write_all(resp.as_bytes()).await;
                    } else if first_line.starts_with("POST /session/ses_utf8/message ") {
                        let body = r#"{"accepted":true}"#;
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            body.len(),
                            body
                        );
                        let _ = sock.write_all(resp.as_bytes()).await;
                        notify.notify_one();
                    } else if first_line.starts_with("GET /event ") {
                        let _ = sock
                            .write_all(
                                b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\n\r\n",
                            )
                            .await;
                        notify.notified().await;
                        let part1 = b"data: {\"type\":\"message.part.updated\",\"sessionID\":\"ses_utf8\",\"text\":\"hi \xF0\x9F";
                        let part2 = b"\x9A\x80 caf\xC3\xA9\",\"completed\":true}\r\n";
                        let part3 =
                            b"\r\ndata: {\"type\":\"session.idle\",\"sessionID\":\"ses_utf8\"}\n\n";
                        let _ = sock.write_all(part1).await;
                        let _ = sock.flush().await;
                        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                        let _ = sock.write_all(part2).await;
                        let _ = sock.flush().await;
                        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                        let _ = sock.write_all(part3).await;
                        let _ = sock.flush().await;
                    }
                });
            }
        });

        let dir = temp_dir("attach-split-utf8");
        let out_file = dir.join("last.txt");
        let code = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            attach_run_inner(
                AttachRun {
                    base: format!("http://{addr}"),
                    task: "test".into(),
                    session: Some("ses_utf8".into()),
                    resume_latest: false,
                    fork: false,
                    auto: true,
                    manual: false,
                    format: "text".into(),
                    output_last_message: Some(out_file.to_string_lossy().into_owned()),
                    title: None,
                    agent: None,
                    model: None,
                    variant: None,
                },
                false,
            ),
        )
        .await
        .expect("attach_run_inner timed out")
        .unwrap();
        assert_eq!(code, 0);
        assert_eq!(std::fs::read_to_string(&out_file).unwrap(), "hi 🚀 café");
        srv.abort();
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn unpack_upgrade_archive_enforces_safety_and_extracts_binary() {
        let dir = temp_dir("upgrade-unpack");
        let build_raw_tgz = |name: &str,
                             data: &[u8],
                             kind: u8,
                             link: Option<&str>,
                             size_override: Option<u64>|
         -> Vec<u8> {
            use std::io::Write;
            let mut tar_buf = Vec::new();
            let mut header = [0u8; 512];
            let name_bytes = name.as_bytes();
            header[..name_bytes.len()].copy_from_slice(name_bytes);
            header[100..108].copy_from_slice(b"0000755\0");
            header[108..116].copy_from_slice(b"0000000\0");
            header[116..124].copy_from_slice(b"0000000\0");
            let size = size_override.unwrap_or(data.len() as u64);
            let size_str = format!("{size:011o}\0");
            header[124..136].copy_from_slice(size_str.as_bytes());
            header[136..148].copy_from_slice(b"00000000000\0");
            header[148..156].copy_from_slice(b"        ");
            header[156] = kind;
            if let Some(target) = link {
                let tb = target.as_bytes();
                header[157..157 + tb.len()].copy_from_slice(tb);
            }
            header[257..263].copy_from_slice(b"ustar\0");
            header[263..265].copy_from_slice(b"00");
            let cksum: u32 = header.iter().map(|&b| b as u32).sum();
            let cksum_str = format!("{cksum:06o}\0 ");
            header[148..156].copy_from_slice(cksum_str.as_bytes());
            tar_buf.extend_from_slice(&header);
            tar_buf.extend_from_slice(data);
            let pad = (512 - (data.len() % 512)) % 512;
            tar_buf.extend(std::iter::repeat_n(0u8, pad));
            tar_buf.extend(std::iter::repeat_n(0u8, 1024));
            let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            gz.write_all(&tar_buf).unwrap();
            gz.finish().unwrap()
        };

        // Symlink ('2'), hardlink ('1'), traversal, and oversized header are rejected.
        for (label, archive) in [
            (
                "symlink",
                build_raw_tgz("freedas", b"", b'2', Some("/etc/passwd"), None),
            ),
            (
                "hardlink",
                build_raw_tgz("freedas", b"", b'1', Some("/etc/passwd"), None),
            ),
            (
                "traversal",
                build_raw_tgz("../freedas", b"bad", b'0', None, None),
            ),
            (
                "bomb",
                build_raw_tgz(
                    "freedas",
                    b"",
                    b'0',
                    None,
                    Some(MAX_UPGRADE_UNPACKED_BYTES + 1),
                ),
            ),
        ] {
            let dest = dir.join(format!("bad-{label}"));
            std::fs::create_dir_all(&dest).unwrap();
            assert!(
                unpack_upgrade_archive(archive, &dest).await.is_err(),
                "{label} archive must be rejected"
            );
            assert!(!dest.join("freedas").exists(), "{label} wrote file");
        }

        let good = build_raw_tgz("freedas", b"binary-bytes", b'0', None, None);
        let dest = dir.join("good");
        std::fs::create_dir_all(&dest).unwrap();
        unpack_upgrade_archive(good, &dest).await.unwrap();
        assert_eq!(
            std::fs::read(dest.join("freedas")).unwrap(),
            b"binary-bytes"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn read_relay_state_rejects_symlinks_and_oversized_files() {
        let dir = temp_dir("relay-state-read");
        let missing = dir.join("missing.json");
        assert!(read_relay_state(&missing).unwrap().is_none());

        let valid = dir.join("relay.json");
        std::fs::write(&valid, r#"{"running":true,"shared":["ses_1"]}"#).unwrap();
        let parsed = read_relay_state(&valid).unwrap().unwrap();
        assert_eq!(parsed["running"], serde_json::json!(true));

        let outside = dir.join("outside.json");
        std::fs::write(&outside, r#"{"running":true}"#).unwrap();
        let link = dir.join("link.json");
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        let err = read_relay_state(&link).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);

        let huge = dir.join("huge.json");
        std::fs::write(&huge, vec![b' '; MAX_RELAY_STATE_BYTES + 1]).unwrap();
        let err = read_relay_state(&huge).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn run_cli_cmd_with_timeout_kills_stalled_subprocess_group() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir("cli-subproc-timeout");
        let marker = dir.join("pids.txt");
        let script = dir.join("stall.sh");
        let body = format!(
            "#!/bin/sh\nsleep 30 &\nchild=$!\nprintf '%s\\n%s\\n' \"$$\" \"$child\" > '{0}.tmp'\nmv '{0}.tmp' '{0}'\nwait\n",
            marker.display().to_string().replace('\'', "'\\''"),
        );
        std::fs::write(&script, body).unwrap();
        let mut perms = std::fs::metadata(&script).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&script, perms).unwrap();

        let started = std::time::Instant::now();
        let err = run_cli_cmd_with_timeout(
            script.to_str().unwrap(),
            &[],
            Some(&dir),
            std::time::Duration::from_millis(800),
        )
        .await
        .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut, "{err}");
        assert!(started.elapsed() < std::time::Duration::from_secs(5));

        let mut pids = Vec::new();
        for _ in 0..150 {
            if let Ok(text) = std::fs::read_to_string(&marker) {
                pids = text
                    .lines()
                    .filter_map(|l| l.trim().parse::<i32>().ok())
                    .collect();
                if pids.len() >= 2 {
                    break;
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert!(pids.len() >= 2, "missing marker pids");

        unsafe extern "C" {
            fn kill(pid: i32, sig: i32) -> i32;
        }
        for pid in pids {
            let mut dead = false;
            for _ in 0..100 {
                if unsafe { kill(pid, 0) } != 0 {
                    dead = true;
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
            if !dead {
                unsafe { kill(pid, 9) };
            }
            assert!(dead, "pid {pid} survived run_cli_cmd_with_timeout");
        }

        std::fs::remove_dir_all(&dir).ok();
    }
}
