//! Codex-parity CLI commands: `doctor`, `sandbox`, `completion`, `execpolicy`,
//! `hooks`, `apply`, `features`, stdin/color helpers, and `review` diff assembly.

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use clap::CommandFactory;
use freedas_core::config::{Config, ConfigLayerInfo};
use freedas_core::paths::Paths;
use freedas_db::{Db, SessionListFilter, SessionScope, SessionSummary};

#[derive(Debug, Clone, serde::Serialize)]
pub struct DoctorCheck {
    pub category: String,
    pub name: String,
    pub status: String,
    pub detail: String,
}

/// Read-only local health report (`freedas doctor`).
pub fn run_doctor(
    paths: &Paths,
    cfg: &Config,
    layers: &[ConfigLayerInfo],
    config_err: Option<&str>,
    json_out: bool,
    summary_only: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    let checks = collect_doctor_checks(paths, cfg, layers, config_err);

    let fails = checks.iter().filter(|c| c.status == "fail").count();
    let warns = checks.iter().filter(|c| c.status == "warn").count();
    let oks = checks.iter().filter(|c| c.status == "ok").count();

    if json_out {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "summary": { "ok": oks, "warn": warns, "fail": fails },
                "checks": checks,
            }))?
        );
    } else {
        for c in &checks {
            if summary_only {
                println!("[{:4}] {}.{}", c.status, c.category, c.name);
            } else {
                println!("[{:4}] {}.{}: {}", c.status, c.category, c.name, c.detail);
            }
        }
        println!("summary: {oks} ok, {warns} warning(s), {fails} failure(s)");
    }

    Ok(if fails > 0 { 1 } else { 0 })
}

fn is_secret_env_name(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    upper.contains("TOKEN")
        || upper.contains("SECRET")
        || upper.contains("KEY")
        || upper.contains("PASSWORD")
        || upper.contains("AUTH")
}

fn config_has_inline_secrets(cfg: &Config, raw: Option<&str>) -> bool {
    if cfg.providers.values().any(|p| {
        p.headers
            .iter()
            .any(|(k, v)| !v.trim().is_empty() && is_secret_env_name(k))
    }) {
        return true;
    }
    if cfg.mcp.values().any(|m| {
        m.headers
            .iter()
            .any(|(k, v)| !v.trim().is_empty() && is_secret_env_name(k))
            || m.environment
                .iter()
                .any(|(k, v)| !v.trim().is_empty() && is_secret_env_name(k))
    }) {
        return true;
    }
    raw.is_some_and(|text| {
        let lower = text.to_ascii_lowercase();
        lower.contains("\"api_key\"")
            || lower.contains("\"token\"")
            || lower.contains("\"secret\"")
            || lower.contains("\"password\"")
            || lower.contains("\"authorization\"")
    })
}

fn check_config_permissions(paths: &Paths, cfg: &Config) -> DoctorCheck {
    let mut candidates = Vec::new();
    let jsonc = paths.config_dir.join("freedas.jsonc");
    if jsonc.exists() {
        candidates.push(("freedas.jsonc", jsonc));
    }
    let json = paths.global_config();
    if json.exists() && !candidates.iter().any(|(_, p)| p == &json) {
        candidates.push(("freedas.json", json));
    }
    if candidates.is_empty() {
        return DoctorCheck {
            category: "config".into(),
            name: "permissions".into(),
            status: "ok".into(),
            detail: "no global config file present".into(),
        };
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut issues = Vec::new();
        let mut ok_files = Vec::new();
        for (label, path) in candidates {
            if let Ok(meta) = std::fs::metadata(&path) {
                let mode = meta.permissions().mode() & 0o777;
                if mode & 0o077 != 0 {
                    let raw = std::fs::read_to_string(&path).ok();
                    let secrets_note = if config_has_inline_secrets(cfg, raw.as_deref()) {
                        "; contains inline secrets/tokens"
                    } else {
                        ""
                    };
                    issues.push(format!(
                        "{label} mode {mode:04o} (expected 0600{secrets_note})"
                    ));
                } else {
                    ok_files.push(format!("{label} ({mode:04o})"));
                }
            }
        }
        if !issues.is_empty() {
            return DoctorCheck {
                category: "config".into(),
                name: "permissions".into(),
                status: "warn".into(),
                detail: issues.join("; "),
            };
        }
        DoctorCheck {
            category: "config".into(),
            name: "permissions".into(),
            status: "ok".into(),
            detail: ok_files.join(", "),
        }
    }

    #[cfg(not(unix))]
    {
        let _ = cfg;
        DoctorCheck {
            category: "config".into(),
            name: "permissions".into(),
            status: "ok".into(),
            detail: "global config present".into(),
        }
    }
}

fn check_pinned_model_auth(
    cfg: &Config,
    auth_status: &freedas_provider::ActiveAuthStatus,
) -> DoctorCheck {
    let Some(model_ref) = cfg.model.as_deref() else {
        return DoctorCheck {
            category: "auth".into(),
            name: "model".into(),
            status: "ok".into(),
            detail: "freedas/auto (router selects from ready providers)".into(),
        };
    };
    if model_ref == "freedas/auto" || model_ref == "freedas/auto-cheap" {
        return DoctorCheck {
            category: "auth".into(),
            name: "model".into(),
            status: "ok".into(),
            detail: format!("{model_ref} (router selects from ready providers)"),
        };
    }
    let Some((raw_provider, _)) = model_ref.split_once('/') else {
        return DoctorCheck {
            category: "auth".into(),
            name: "model".into(),
            status: "warn".into(),
            detail: format!("pinned model `{model_ref}` does not match provider/model"),
        };
    };
    let canonical = if cfg.providers.contains_key(raw_provider) {
        raw_provider
    } else {
        freedas_provider::normalize_provider_id(raw_provider)
    };
    if cfg
        .disabled_providers
        .iter()
        .any(|d| d == raw_provider || d == canonical)
    {
        return DoctorCheck {
            category: "auth".into(),
            name: "model".into(),
            status: "warn".into(),
            detail: format!("pinned model {model_ref}: provider `{canonical}` is disabled"),
        };
    }
    match auth_status
        .providers
        .iter()
        .find(|p| p.provider == canonical)
    {
        Some(p) if p.enabled && !p.expired => DoctorCheck {
            category: "auth".into(),
            name: "model".into(),
            status: "ok".into(),
            detail: format!("pinned model {model_ref} ready ({})", p.detail),
        },
        Some(p) if p.expired => DoctorCheck {
            category: "auth".into(),
            name: "model".into(),
            status: "warn".into(),
            detail: format!(
                "pinned model {model_ref}: provider `{canonical}` credential expired (run `freedas login {canonical}`)"
            ),
        },
        _ => DoctorCheck {
            category: "auth".into(),
            name: "model".into(),
            status: "warn".into(),
            detail: format!(
                "pinned model {model_ref}: provider `{canonical}` has no active credential (run `freedas login {canonical}`)"
            ),
        },
    }
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn resolve_executable(
    bin: &str,
    cwd: Option<&Path>,
    project_root: &Path,
    path_env: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    if bin.is_empty() {
        return None;
    }
    let candidate = Path::new(bin);
    if bin.contains('/') || (cfg!(windows) && bin.contains('\\')) {
        if candidate.is_absolute() {
            return is_executable_file(candidate).then(|| candidate.to_path_buf());
        }
        if let Some(dir) = cwd {
            let p = dir.join(candidate);
            if is_executable_file(&p) {
                return Some(p);
            }
        }
        let p = project_root.join(candidate);
        return is_executable_file(&p).then_some(p);
    }
    let path_var = path_env?;
    for dir in std::env::split_paths(path_var) {
        let p = dir.join(bin);
        if is_executable_file(&p) {
            return Some(p);
        }
    }
    None
}

fn check_mcp_servers(
    cfg: &Config,
    project_root: &Path,
    path_env: Option<&std::ffi::OsStr>,
) -> DoctorCheck {
    if cfg.mcp.is_empty() {
        return DoctorCheck {
            category: "extensions".into(),
            name: "mcp".into(),
            status: "ok".into(),
            detail: "no MCP servers configured".into(),
        };
    }
    let mut ready = Vec::new();
    let mut disabled = Vec::new();
    let mut missing = Vec::new();
    for (name, sc) in &cfg.mcp {
        if sc.disabled {
            disabled.push(name.clone());
            continue;
        }
        if let Some(cmd) = &sc.command {
            let bin = cmd.first().map(String::as_str).unwrap_or("").trim();
            let cwd = sc.cwd.as_deref().map(Path::new);
            if resolve_executable(bin, cwd, project_root, path_env).is_some() {
                ready.push(format!("{name} ({bin})"));
            } else {
                missing.push(format!(
                    "{name} (command `{}` not found on $PATH)",
                    if bin.is_empty() { "<empty>" } else { bin }
                ));
            }
        } else if sc.url.is_some() {
            ready.push(format!("{name} (remote)"));
        } else {
            missing.push(format!("{name} (missing command or url)"));
        }
    }
    if !missing.is_empty() {
        return DoctorCheck {
            category: "extensions".into(),
            name: "mcp".into(),
            status: "warn".into(),
            detail: missing.join("; "),
        };
    }
    let mut parts = Vec::new();
    if !ready.is_empty() {
        parts.push(format!("ready: {}", ready.join(", ")));
    }
    if !disabled.is_empty() {
        parts.push(format!("disabled: {}", disabled.join(", ")));
    }
    DoctorCheck {
        category: "extensions".into(),
        name: "mcp".into(),
        status: "ok".into(),
        detail: parts.join("; "),
    }
}

pub fn collect_doctor_checks(
    paths: &Paths,
    cfg: &Config,
    layers: &[ConfigLayerInfo],
    config_err: Option<&str>,
) -> Vec<DoctorCheck> {
    let path_env = std::env::var_os("PATH");
    collect_doctor_checks_with_path(paths, cfg, layers, config_err, path_env.as_deref())
}

pub fn collect_doctor_checks_with_path(
    paths: &Paths,
    cfg: &Config,
    layers: &[ConfigLayerInfo],
    config_err: Option<&str>,
    path_env: Option<&std::ffi::OsStr>,
) -> Vec<DoctorCheck> {
    let mut checks: Vec<DoctorCheck> = Vec::new();

    checks.push(DoctorCheck {
        category: "runtime".into(),
        name: "binary".into(),
        status: "ok".into(),
        detail: format!(
            "freedas v{} ({}/{})",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
    });

    checks.push(DoctorCheck {
        category: "runtime".into(),
        name: "terminal".into(),
        status: "ok".into(),
        detail: format!(
            "tty={} term={} colorterm={}",
            std::io::IsTerminal::is_terminal(&std::io::stdout()),
            std::env::var("TERM").unwrap_or_else(|_| "unset".into()),
            std::env::var("COLORTERM").unwrap_or_else(|_| "unset".into()),
        ),
    });

    if let Some(err) = config_err {
        checks.push(DoctorCheck {
            category: "config".into(),
            name: "parse".into(),
            status: "fail".into(),
            detail: err.to_string(),
        });
    } else {
        let loaded = layers
            .iter()
            .filter(|l| l.status.starts_with("loaded"))
            .count();
        checks.push(DoctorCheck {
            category: "config".into(),
            name: "layers".into(),
            status: "ok".into(),
            detail: format!(
                "{loaded} file layer(s), profile={}, model={}, permission_mode={}, sandbox={}/{}",
                cfg.profile.as_deref().unwrap_or("default"),
                cfg.model.as_deref().unwrap_or("freedas/auto"),
                cfg.permission_mode.as_str(),
                cfg.sandbox.mode,
                cfg.sandbox.policy,
            ),
        });
    }
    checks.push(check_config_permissions(paths, cfg));

    // Credentials file and env key availability (never prints key values).
    let cred_path = paths.data_dir.join("credentials.json");
    let mut cred_status = "ok";
    let mut cred_notes: Vec<String> = Vec::new();
    #[cfg(unix)]
    if cred_path.exists()
        && let Ok(meta) = std::fs::metadata(&cred_path)
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            cred_status = "warn";
            cred_notes.push(format!(
                "credentials.json mode {:04o} (expected 0600)",
                mode
            ));
        }
    }
    let auth_status = freedas_provider::active_auth_status(&paths.data_dir, Some(cfg));
    let ready: Vec<String> = auth_status
        .providers
        .iter()
        .filter(|p| p.enabled && !p.expired)
        .map(|p| {
            if let Some(preview) = &p.masked_preview {
                format!("{} ({preview})", p.provider)
            } else {
                p.provider.clone()
            }
        })
        .collect();
    if ready.is_empty() {
        cred_status = "warn";
        cred_notes.push(
            "no provider credentials configured (run `freedas login` or set an env var such as OPENAI_API_KEY)"
                .into(),
        );
    } else {
        cred_notes.push(format!("providers ready: {}", ready.join(", ")));
    }
    checks.push(DoctorCheck {
        category: "auth".into(),
        name: "credentials".into(),
        status: cred_status.into(),
        detail: cred_notes.join("; "),
    });
    checks.push(check_pinned_model_auth(cfg, &auth_status));

    // Sandbox backend status.
    let sbx = freedas_sandbox::status();
    let sbx_status = if sbx == "unavailable" {
        if cfg.sandbox.mode == "on" {
            "fail"
        } else {
            "warn"
        }
    } else {
        "ok"
    };
    checks.push(DoctorCheck {
        category: "security".into(),
        name: "sandbox".into(),
        status: sbx_status.into(),
        detail: format!(
            "backend={sbx} policy={} network={}",
            cfg.sandbox.policy, cfg.sandbox.network
        ),
    });

    // SQLite DB check.
    let db_path = paths.db_path();
    if db_path.exists() {
        let size_kb = std::fs::metadata(&db_path)
            .map(|m| m.len() / 1024)
            .unwrap_or(0);
        match freedas_db::Db::open(&db_path).and_then(|d| d.quick_check()) {
            Ok((true, sessions, memories)) => checks.push(DoctorCheck {
                category: "storage".into(),
                name: "sqlite".into(),
                status: "ok".into(),
                detail: format!(
                    "{size_kb} KiB, integrity ok, {sessions} session(s), {memories} memory row(s)"
                ),
            }),
            Ok((false, _, _)) => checks.push(DoctorCheck {
                category: "storage".into(),
                name: "sqlite".into(),
                status: "fail".into(),
                detail: format!("{size_kb} KiB, PRAGMA quick_check failed"),
            }),
            Err(e) => checks.push(DoctorCheck {
                category: "storage".into(),
                name: "sqlite".into(),
                status: "fail".into(),
                detail: format!("cannot open db: {e}"),
            }),
        }
    } else {
        checks.push(DoctorCheck {
            category: "storage".into(),
            name: "sqlite".into(),
            status: "ok".into(),
            detail: "not created yet (will initialize on first session)".into(),
        });
    }

    // Git repository status.
    let branch = read_git_branch(&paths.project_root);
    checks.push(DoctorCheck {
        category: "workspace".into(),
        name: "git".into(),
        status: if branch.is_empty() { "warn" } else { "ok" }.into(),
        detail: if branch.is_empty() {
            "not inside a git repository".into()
        } else {
            format!("branch={branch}")
        },
    });

    // Extensions: hooks, execpolicy rules, skills, MCP servers.
    let hooks = freedas_session::hooks::HookRegistry::load(
        &paths.config_dir,
        &paths.project_root,
        cfg.trust_project_code,
        cfg.hooks_enabled,
    );
    let active_hooks = hooks.entries().iter().filter(|e| e.active).count();
    let blocked_hooks = hooks.entries().len().saturating_sub(active_hooks);
    let rules_count =
        freedas_tools::execpolicy::load_for_project(&paths.config_dir, &paths.project_root)
            .map(|p| p.rules.len())
            .unwrap_or(0);
    let skills_count =
        freedas_skill::discover_with(&paths.project_root, &cfg.skills, cfg.trust_project_code)
            .len();
    checks.push(DoctorCheck {
        category: "extensions".into(),
        name: "surface".into(),
        status: "ok".into(),
        detail: format!(
            "mcp={} skills={} rules={} hooks={} active/{} blocked",
            cfg.mcp.len(),
            skills_count,
            rules_count,
            active_hooks,
            blocked_hooks
        ),
    });
    checks.push(check_mcp_servers(cfg, &paths.project_root, path_env));

    checks
}

/// Run an arbitrary command inside Freedas's OS sandbox (`freedas sandbox`).
pub fn run_sandbox(
    project_root: &Path,
    cfg: &Config,
    mode: Option<&str>,
    network: Option<&str>,
    extra_dirs: &[PathBuf],
    print_profile: bool,
    command: &[String],
) -> Result<i32, Box<dyn std::error::Error>> {
    let policy_mode = mode.unwrap_or(&cfg.sandbox.policy);
    let normalized_mode = freedas_core::config::normalize_sandbox_policy(policy_mode)?;
    let net = network.unwrap_or(&cfg.sandbox.network);
    if net != "allow" && net != "deny" {
        return Err(format!("invalid --network `{net}`: expected allow or deny").into());
    }
    let mut writable: Vec<PathBuf> = cfg
        .sandbox
        .writable_roots
        .iter()
        .map(PathBuf::from)
        .collect();
    for dir in extra_dirs {
        if !writable.contains(dir) {
            writable.push(dir.clone());
        }
    }

    let Some(policy) = freedas_sandbox::SandboxPolicy::for_mode(
        &normalized_mode,
        project_root,
        &writable,
        net,
        120_000,
    ) else {
        if print_profile {
            println!("policy: full-access (unsandboxed)");
            return Ok(0);
        }
        let (prog, args) = command
            .split_first()
            .ok_or("freedas sandbox: command required after `--`")?;
        let status = Command::new(prog)
            .args(args)
            .current_dir(project_root)
            .status()?;
        return Ok(status.code().unwrap_or(1));
    };

    if print_profile {
        if cfg!(target_os = "macos") {
            println!("{}", freedas_sandbox::macos_profile(&policy));
        } else {
            let preview = freedas_sandbox::wrap_command(&policy, "/bin/sh", &["-c", "true"])
                .unwrap_or_default();
            println!("{}", preview.join(" "));
        }
        return Ok(0);
    }

    let (prog, args) = command
        .split_first()
        .ok_or("freedas sandbox: command required after `--`")?;
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(wrapped) = freedas_sandbox::wrap_command(&policy, prog, &arg_refs) else {
        eprintln!("freedas: no sandbox backend available (sandbox-exec / bwrap)");
        return Ok(5);
    };
    let (wprog, wargs) = wrapped.split_first().expect("non-empty wrapped command");
    let status = Command::new(wprog)
        .args(wargs)
        .current_dir(project_root)
        .status()?;
    Ok(status.code().unwrap_or(1))
}

/// Evaluate a command against user/project `.rules` or explicit `--rules` files.
pub fn run_execpolicy_check(
    paths: &Paths,
    trust_project: bool,
    rule_files: &[String],
    json_out: bool,
    command: &[String],
) -> Result<i32, Box<dyn std::error::Error>> {
    if command.is_empty() {
        eprintln!("freedas execpolicy check: provide a command after `--`");
        return Ok(2);
    }
    let policy = if rule_files.is_empty() {
        freedas_tools::execpolicy::load_for_project(&paths.config_dir, &paths.project_root)?
    } else {
        let mut combined = freedas_tools::execpolicy::ExecPolicy::default();
        for file in rule_files {
            let text = std::fs::read_to_string(file)
                .map_err(|e| format!("cannot read rules file `{file}`: {e}"))?;
            let parsed = freedas_tools::execpolicy::parse_rules(&text, file, false)?;
            combined.rules.extend(parsed);
        }
        combined
    };
    let hit = policy.check(command, trust_project || !rule_files.is_empty());
    if json_out {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "command": command,
                "rules_loaded": policy.rules.len(),
                "matched": hit.is_some(),
                "decision": hit.as_ref().map(|m| m.decision),
                "match": hit,
            }))?
        );
    } else if let Some(m) = hit {
        let reason = m
            .justification
            .as_deref()
            .map(|j| format!(" ({j})"))
            .unwrap_or_default();
        println!("decision: {:?}{reason}\nsource: {}", m.decision, m.source);
    } else {
        println!(
            "decision: default (no matching prefix_rule across {} loaded rule(s))",
            policy.rules.len()
        );
    }
    Ok(0)
}

/// Synchronous `freedas hooks` path for non-`test` actions (list / invalid action).
pub fn run_hooks_sync(
    paths: &Paths,
    cfg: &Config,
    action: &str,
    json_out: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    let reg = freedas_session::hooks::HookRegistry::load(
        &paths.config_dir,
        &paths.project_root,
        cfg.trust_project_code,
        cfg.hooks_enabled,
    );
    match action {
        "" | "list" => {
            if json_out {
                println!("{}", serde_json::to_string_pretty(reg.entries())?);
                return Ok(0);
            }
            if reg.is_empty() {
                println!(
                    "no hooks configured (add {} or {})",
                    paths.config_dir.join("hooks.json").display(),
                    freedas_session::hooks::project_hooks_path(&paths.project_root).display()
                );
                return Ok(0);
            }
            for e in reg.entries() {
                let state = if e.active {
                    "active"
                } else if e.from_project {
                    "blocked (untrusted project)"
                } else {
                    "disabled"
                };
                let matcher = e.matcher.as_deref().unwrap_or("*");
                println!(
                    "{}\t{}\t{}\t{}s\t{}",
                    e.event, matcher, state, e.timeout_secs, e.command
                );
            }
            Ok(0)
        }
        other => {
            eprintln!("freedas hooks: unknown action `{other}` (expected list or test)");
            Ok(2)
        }
    }
}

/// Inspect or dry-run configured lifecycle hooks (`freedas hooks`).
pub async fn run_hooks_cmd(
    paths: &Paths,
    cfg: &Config,
    action: &str,
    event: Option<&str>,
    target: Option<&str>,
    json_out: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    if action != "test" {
        return run_hooks_sync(paths, cfg, action, json_out);
    }
    let reg = freedas_session::hooks::HookRegistry::load(
        &paths.config_dir,
        &paths.project_root,
        cfg.trust_project_code,
        cfg.hooks_enabled,
    );
    let ev = event.ok_or("freedas hooks test <EVENT> requires an event name")?;
    let out = reg
        .run(
            ev,
            target,
            "ses_hook_test",
            &paths.project_root,
            serde_json::json!({"dry_run": true, "target": target}),
        )
        .await;
    println!(
        "event={ev} blocked={} stop={} reason={} context={}",
        out.blocked,
        out.stop,
        out.reason.as_deref().unwrap_or("none"),
        out.additional_context.join(" | ")
    );
    Ok(if out.blocked { 3 } else { 0 })
}

/// Resolve a shell completion script for tests.
#[cfg(test)]
pub(crate) fn resolve_completion_script(
    shell: &str,
    bin_names: &[String],
) -> Result<String, String> {
    let custom: Vec<&str> = bin_names
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let bins = if custom.is_empty() {
        vec!["freedas"]
    } else {
        custom
    };
    if bins.as_slice() == ["freedas"]
        && let Some(script) = crate::static_completion_for(shell)
    {
        return Ok(script);
    }
    let cmd = crate::Cli::command();
    crate::completion::generate(&cmd, shell, &bins)
}

/// Generate shell completion scripts (streaming static gzipped bytes directly
/// for default `freedas` and generating dynamically for custom `--bin-name`).
pub fn run_completion(
    shell: &str,
    bin_names: &[String],
) -> Result<i32, Box<dyn std::error::Error>> {
    let custom: Vec<&str> = bin_names
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let bins = if custom.is_empty() {
        vec!["freedas"]
    } else {
        custom
    };
    if bins.as_slice() == ["freedas"]
        && let Some(gz) = crate::static_completion_gz_for(shell)
    {
        crate::write_static_completion(gz)?;
        return Ok(0);
    }
    let cmd = crate::Cli::command();
    match crate::completion::generate(&cmd, shell, &bins) {
        Ok(script) => {
            use std::io::Write;
            let stdout = std::io::stdout();
            let mut writer = std::io::BufWriter::new(stdout.lock());
            writer.write_all(script.as_bytes())?;
            writer.flush()?;
            Ok(0)
        }
        Err(msg) => {
            eprintln!("freedas completion: {msg}");
            Ok(2)
        }
    }
}

/// Maximum bytes stored from a single stdin/file prompt source before truncation.
pub const PROMPT_SOURCE_CAP: usize = 200_000;
/// Maximum raw bytes read from stdin or a `-f/--file` input.
pub const PROMPT_SOURCE_READ_CAP: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdinPromptMode {
    /// Fail with exit 2 if stdin is a TTY or empty (`-` explicit stdin).
    Required,
    /// Return `Ok(None)` when stdin is a TTY or empty.
    OptionalAppend,
}

/// Cap a prompt source at `PROMPT_SOURCE_CAP` on a UTF-8 boundary with a clear notice.
pub fn cap_prompt_source(text: &str) -> String {
    if text.len() <= PROMPT_SOURCE_CAP {
        return text.to_string();
    }
    let mut end = PROMPT_SOURCE_CAP;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n[truncated {} bytes]", &text[..end], text.len() - end)
}

/// Decode UTF-8 (with optional BOM) or UTF-16 LE/BE (with BOM) prompt bytes
/// and normalize CRLF/CR line endings to LF.
pub fn decode_prompt_bytes(bytes: &[u8]) -> Result<String, String> {
    let decoded = if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        std::str::from_utf8(rest)
            .map(str::to_string)
            .map_err(|e| format!("stdin is not valid UTF-8: {e}"))?
    } else if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        decode_utf16_bytes(rest, false, "UTF-16LE")?
    } else if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        decode_utf16_bytes(rest, true, "UTF-16BE")?
    } else {
        std::str::from_utf8(bytes)
            .map(str::to_string)
            .map_err(|e| format!("stdin is not valid UTF-8: {e}"))?
    };
    Ok(decoded.replace("\r\n", "\n").replace('\r', "\n"))
}

fn decode_utf16_bytes(bytes: &[u8], big_endian: bool, label: &str) -> Result<String, String> {
    if !bytes.len().is_multiple_of(2) {
        return Err(format!("stdin contains truncated {label} data"));
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| {
            if big_endian {
                u16::from_be_bytes(pair)
            } else {
                u16::from_le_bytes(pair)
            }
        })
        .collect();
    String::from_utf16(&units).map_err(|_| format!("stdin contains invalid {label} sequence"))
}

/// Read and decode prompt input from a byte reader with bounded memory and truncation notice.
pub fn read_prompt_from_reader(
    reader: &mut impl Read,
    is_tty: bool,
    mode: StdinPromptMode,
) -> Result<Option<String>, (i32, String)> {
    if is_tty {
        return match mode {
            StdinPromptMode::Required => Err((
                2,
                "'-' requires prompt text piped via stdin (stdin is a terminal)".to_string(),
            )),
            StdinPromptMode::OptionalAppend => Ok(None),
        };
    }
    let mut bytes = Vec::new();
    reader
        .take(PROMPT_SOURCE_READ_CAP + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| (1, format!("failed to read stdin: {e}")))?;
    let read_truncated = bytes.len() as u64 > PROMPT_SOURCE_READ_CAP;
    if read_truncated {
        bytes.truncate(PROMPT_SOURCE_READ_CAP as usize);
        if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
            if !(bytes.len() - 2).is_multiple_of(2) {
                bytes.pop();
            }
        } else {
            // Avoid splitting a trailing multi-byte UTF-8 sequence when truncating at 1 MiB.
            let mut trim = 0usize;
            while trim < 3 && bytes.len() > trim && (bytes[bytes.len() - 1 - trim] & 0xC0) == 0x80 {
                trim += 1;
            }
            if trim > 0 && bytes.len() > trim {
                let lead = bytes[bytes.len() - 1 - trim];
                let expected = if lead & 0xE0 == 0xC0 {
                    2
                } else if lead & 0xF0 == 0xE0 {
                    3
                } else if lead & 0xF8 == 0xF0 {
                    4
                } else {
                    1
                };
                if trim + 1 < expected {
                    bytes.truncate(bytes.len() - 1 - trim);
                }
            }
        }
    }
    let mut text = decode_prompt_bytes(&bytes).map_err(|e| (2, e))?;
    if read_truncated {
        text.push_str(&format!(
            "\n[stdin truncated at {PROMPT_SOURCE_READ_CAP} bytes]"
        ));
    }
    if text.trim().is_empty() {
        return match mode {
            StdinPromptMode::Required => Err((2, "no prompt provided via stdin".to_string())),
            StdinPromptMode::OptionalAppend => Ok(None),
        };
    }
    Ok(Some(text))
}

/// Read prompt input from process stdin.
pub fn read_stdin_prompt(mode: StdinPromptMode) -> Result<Option<String>, (i32, String)> {
    let stdin = std::io::stdin();
    let is_tty = stdin.is_terminal();
    let mut lock = stdin.lock();
    read_prompt_from_reader(&mut lock, is_tty, mode)
}

/// Format positional prompt + optional piped stdin as `<stdin>...</stdin>`.
pub fn combine_prompt_with_stdin(positional: Option<&str>, stdin_text: Option<&str>) -> String {
    match (positional, stdin_text) {
        (Some(pos), Some(extra)) if !pos.trim().is_empty() => {
            let capped = cap_prompt_source(extra);
            let sep = if capped.ends_with('\n') { "" } else { "\n" };
            format!("{pos}\n\n<stdin>\n{capped}{sep}</stdin>")
        }
        (Some(pos), _) => pos.to_string(),
        (None, Some(extra)) => cap_prompt_source(extra.trim()),
        (None, None) => String::new(),
    }
}

/// Fast check for whether `dir` is inside a git repository (including unborn HEAD repos).
pub fn is_inside_git_repo(dir: &Path) -> bool {
    let canonical = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    if canonical.ancestors().any(|a| a.join(".git").exists()) {
        return true;
    }
    if std::env::var_os("GIT_DIR").is_some() {
        return Command::new("git")
            .args(["rev-parse", "--git-dir"])
            .current_dir(dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
    }
    false
}

/// Zero-subprocess `.git/HEAD` reader supporting nested dirs and worktree `.git` gitdir files.
pub fn read_git_branch(dir: &Path) -> String {
    let canonical = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    for ancestor in canonical.ancestors() {
        let dotgit = ancestor.join(".git");
        let head_path = if dotgit.is_file() {
            let Ok(body) = std::fs::read_to_string(&dotgit) else {
                continue;
            };
            let Some(gitdir) = body.trim().strip_prefix("gitdir:").map(str::trim) else {
                continue;
            };
            let gitdir_path = Path::new(gitdir);
            if gitdir_path.is_absolute() {
                gitdir_path.join("HEAD")
            } else {
                ancestor.join(gitdir_path).join("HEAD")
            }
        } else if dotgit.is_dir() {
            dotgit.join("HEAD")
        } else {
            continue;
        };
        let Ok(raw) = std::fs::read_to_string(&head_path) else {
            continue;
        };
        let head = raw.trim();
        if let Some(branch) = head.strip_prefix("ref: refs/heads/") {
            if !branch.is_empty() {
                return branch.to_string();
            }
        } else if let Some(rest) = head.strip_prefix("ref: ") {
            if !rest.is_empty() {
                return rest.strip_prefix("refs/").unwrap_or(rest).to_string();
            }
        } else if !head.is_empty() && head.chars().all(|c| c.is_ascii_hexdigit()) {
            return "HEAD".to_string();
        }
        return String::new();
    }
    String::new()
}

/// Resolve whether ANSI color escapes should be used for `--color <auto|always|never>`.
pub fn should_color(mode: &str, stream_is_tty: bool) -> bool {
    match mode {
        "always" => true,
        "never" => false,
        _ => stream_is_tty && std::env::var_os("NO_COLOR").is_none(),
    }
}

#[derive(Clone, Copy)]
struct FeatureDef {
    name: &'static str,
    path: &'static str,
    stage: &'static str,
    description: &'static str,
    enabled_val: fn() -> serde_json::Value,
    disabled_val: fn() -> serde_json::Value,
    is_enabled: fn(&Config) -> bool,
}

fn json_true() -> serde_json::Value {
    serde_json::Value::Bool(true)
}

fn json_false() -> serde_json::Value {
    serde_json::Value::Bool(false)
}

fn json_sandbox_auto() -> serde_json::Value {
    serde_json::Value::String("auto".into())
}

fn json_sandbox_off() -> serde_json::Value {
    serde_json::Value::String("off".into())
}

const FEATURES: &[FeatureDef] = &[
    FeatureDef {
        name: "hooks",
        path: "hooks_enabled",
        stage: "stable",
        description: "Run lifecycle hooks from hooks.json",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.hooks_enabled,
    },
    FeatureDef {
        name: "snapshots",
        path: "snapshots",
        stage: "stable",
        description: "Capture shadow-git snapshots before file mutations",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.snapshots,
    },
    FeatureDef {
        name: "sandbox",
        path: "sandbox.mode",
        stage: "stable",
        description: "Isolate shell execution inside OS sandbox",
        enabled_val: json_sandbox_auto,
        disabled_val: json_sandbox_off,
        is_enabled: |c| !matches!(c.sandbox.mode.as_str(), "off" | "false" | "disabled"),
    },
    FeatureDef {
        name: "memory",
        path: "memory.enabled",
        stage: "stable",
        description: "Enable persistent project and global memory",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.memory.enabled,
    },
    FeatureDef {
        name: "memory_profile",
        path: "memory.profile",
        stage: "stable",
        description: "Include user profile facts in memory recall",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.memory.profile,
    },
    FeatureDef {
        name: "memory_distill",
        path: "memory.distill.enabled",
        stage: "stable",
        description: "Distill session learnings into memory at turn end",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.memory.distill.enabled,
    },
    FeatureDef {
        name: "router_learn",
        path: "router.learn",
        stage: "stable",
        description: "Record outcome statistics for learned routing",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.router.learn,
    },
    FeatureDef {
        name: "standards",
        path: "standards.enabled",
        stage: "stable",
        description: "Run configured standards gate commands",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.standards.enabled,
    },
    FeatureDef {
        name: "standards_block",
        path: "standards.block_on_failure",
        stage: "stable",
        description: "Require standards gate success before finishing",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.standards.block_on_failure,
    },
    FeatureDef {
        name: "standards_review",
        path: "standards.review",
        stage: "experimental",
        description: "Run automated review check in standards gate",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.standards.review,
    },
    FeatureDef {
        name: "vim_mode",
        path: "vim_mode",
        stage: "experimental",
        description: "Enable modal vim keybindings in the TUI composer",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.vim_mode,
    },
    FeatureDef {
        name: "no_alt_screen",
        path: "tui.no_alt_screen",
        stage: "experimental",
        description: "Render TUI inline without entering alternate screen",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.tui.no_alt_screen,
    },
    FeatureDef {
        name: "telemetry",
        path: "telemetry",
        stage: "stable",
        description: "Emit anonymous usage telemetry",
        enabled_val: json_true,
        disabled_val: json_false,
        is_enabled: |c| c.telemetry,
    },
];

fn lookup_feature(key: &str) -> Option<&'static FeatureDef> {
    let norm = key.trim().to_ascii_lowercase();
    FEATURES
        .iter()
        .find(|f| f.name == norm || f.path == norm || f.name.replace('_', "-") == norm)
}

pub enum FeaturesAction<'a> {
    List {
        json: bool,
    },
    Set {
        feature: &'a str,
        enable: bool,
        project: bool,
    },
}

/// Inspect or toggle known configuration feature flags (`freedas features`).
pub fn run_features(
    paths: &Paths,
    cfg: &Config,
    action: FeaturesAction<'_>,
) -> Result<i32, Box<dyn std::error::Error>> {
    match action {
        FeaturesAction::List { json } => {
            let mut rows: Vec<_> = FEATURES
                .iter()
                .map(|f| (f.name, f.path, f.stage, (f.is_enabled)(cfg), f.description))
                .collect();
            rows.sort_unstable_by_key(|r| r.0);
            if json {
                let items: Vec<_> = rows
                    .iter()
                    .map(|(name, key, stage, enabled, desc)| {
                        serde_json::json!({
                            "name": name,
                            "configKey": key,
                            "stage": stage,
                            "enabled": enabled,
                            "description": desc,
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                let name_w = rows.iter().map(|r| r.0.len()).max().unwrap_or(8);
                let stage_w = rows.iter().map(|r| r.2.len()).max().unwrap_or(6);
                for (name, _key, stage, enabled, _desc) in rows {
                    println!("{name:<name_w$}  {stage:<stage_w$}  {enabled}");
                }
            }
            Ok(0)
        }
        FeaturesAction::Set {
            feature,
            enable,
            project,
        } => {
            let Some(def) = lookup_feature(feature) else {
                let valid: Vec<_> = FEATURES.iter().map(|f| f.name).collect();
                eprintln!(
                    "freedas features: unknown feature `{feature}` (valid: {})",
                    valid.join(", ")
                );
                return Ok(2);
            };
            let value = if enable {
                (def.enabled_val)()
            } else {
                (def.disabled_val)()
            };
            let target = if project {
                let jsonc = paths.project_root.join(".freedas").join("freedas.jsonc");
                let json = paths.project_config();
                let file = if jsonc.exists() { jsonc } else { json };
                freedas_core::config::save_config_key_to_file(&file, def.path, &value)?;
                file
            } else {
                let (file, _) = freedas_core::config::save_config_key(paths, def.path, &value)?;
                file
            };
            println!(
                "{} {} ({}={}) in {}",
                if enable { "enabled" } else { "disabled" },
                def.name,
                def.path,
                value,
                target.display()
            );
            Ok(0)
        }
    }
}

fn unquote_git_path(token: &str) -> String {
    if !(token.starts_with('"') && token.ends_with('"') && token.len() >= 2) {
        return token.to_string();
    }
    let inner = &token.as_bytes()[1..token.len() - 1];
    let mut out = Vec::with_capacity(inner.len());
    let mut i = 0;
    while i < inner.len() {
        if inner[i] != b'\\' || i + 1 >= inner.len() {
            out.push(inner[i]);
            i += 1;
            continue;
        }
        i += 1;
        match inner[i] {
            b'\\' => out.push(b'\\'),
            b'"' => out.push(b'"'),
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'r' => out.push(b'\r'),
            b'a' => out.push(0x07),
            b'b' => out.push(0x08),
            b'f' => out.push(0x0c),
            b'v' => out.push(0x0b),
            b'0'..=b'7' => {
                let mut val = inner[i] - b'0';
                let mut consumed = 1;
                while consumed < 3 && i + consumed < inner.len() {
                    let b = inner[i + consumed];
                    if (b'0'..=b'7').contains(&b) {
                        val = val.wrapping_mul(8).wrapping_add(b - b'0');
                        consumed += 1;
                    } else {
                        break;
                    }
                }
                out.push(val);
                i += consumed;
                continue;
            }
            other => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn take_quoted_git_token(s: &str) -> Option<(&str, &str)> {
    if !s.starts_with('"') {
        return None;
    }
    let bytes = s.as_bytes();
    let mut i = 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == b'"' {
            return Some((&s[..=i], s[i + 1..].trim_start()));
        }
        i += 1;
    }
    None
}

fn strip_diff_prefix(raw: &str, prefix: &str) -> String {
    let unquoted = unquote_git_path(raw.trim());
    if unquoted == "/dev/null" {
        return unquoted;
    }
    unquoted
        .strip_prefix(prefix)
        .unwrap_or(&unquoted)
        .to_string()
}

fn parse_diff_git_b_path(rest: &str) -> Option<String> {
    let trimmed = rest.trim();
    if let Some((_first, after)) = take_quoted_git_token(trimmed) {
        let second = if let Some((tok, _)) = take_quoted_git_token(after) {
            tok
        } else {
            after
        };
        if second.is_empty() {
            return None;
        }
        return Some(strip_diff_prefix(second, "b/"));
    }
    if trimmed.starts_with("a/") {
        if let Some(pos) = trimmed.find(" \"b/") {
            let quoted = trimmed[pos + 1..].trim();
            return Some(strip_diff_prefix(quoted, "b/"));
        }
        // Prefer the split where a/<X> == b/<X> so paths containing " b/" or spaces parse cleanly.
        for (idx, _) in trimmed.match_indices(" b/") {
            let left = &trimmed[2..idx];
            let right = &trimmed[idx + 3..];
            if left == right {
                return Some(right.to_string());
            }
        }
        if let Some((_, right)) = trimmed.split_once(" b/") {
            return Some(right.to_string());
        }
    }
    None
}

fn parse_diff_header_path(rest: &str, prefix: &str) -> String {
    let raw = if rest.starts_with('"') {
        take_quoted_git_token(rest)
            .map(|(tok, _)| tok)
            .unwrap_or(rest)
    } else {
        rest.split('\t').next().unwrap_or(rest).trim()
    };
    strip_diff_prefix(raw, prefix)
}

/// Summarize unified diff file additions and deletions.
pub fn summarize_diff(diff: &str) -> Vec<(String, u32, u32)> {
    let mut files = Vec::new();
    let mut current: Option<(String, u32, u32)> = None;
    let mut pending_old: Option<String> = None;
    let mut header_from_diff_git = false;
    for line in diff.lines() {
        if let Some(rest) = line.strip_prefix("diff --git ") {
            if let Some(done) = current.take() {
                files.push(done);
            }
            pending_old = None;
            current = parse_diff_git_b_path(rest).map(|p| (p, 0, 0));
            header_from_diff_git = current.is_some();
        } else if let Some(rest) = line.strip_prefix("rename to ") {
            let path = strip_diff_prefix(rest, "");
            if !path.is_empty() {
                if header_from_diff_git && let Some((cur_path, 0, 0)) = current.as_mut() {
                    *cur_path = path;
                } else {
                    if let Some(done) = current.take() {
                        files.push(done);
                    }
                    current = Some((path, 0, 0));
                }
                header_from_diff_git = false;
            }
        } else if let Some(rest) = line.strip_prefix("--- ") {
            let path = parse_diff_header_path(rest, "a/");
            pending_old = (path != "/dev/null" && !path.is_empty()).then_some(path);
        } else if let Some(rest) = line.strip_prefix("+++ ") {
            let path = parse_diff_header_path(rest, "b/");
            let resolved = if path != "/dev/null" {
                Some(path)
            } else {
                pending_old.take()
            };
            if let Some(resolved_path) = resolved {
                match current.as_mut() {
                    Some((cur_path, 0, 0)) if *cur_path == resolved_path => {
                        header_from_diff_git = false;
                    }
                    Some((cur_path, 0, 0)) if header_from_diff_git => {
                        *cur_path = resolved_path;
                        header_from_diff_git = false;
                    }
                    _ => {
                        if let Some(done) = current.take() {
                            files.push(done);
                        }
                        current = Some((resolved_path, 0, 0));
                        header_from_diff_git = false;
                    }
                }
            }
        } else if let Some(file) = current.as_mut() {
            if line.starts_with('+') && !line.starts_with("+++") {
                header_from_diff_git = false;
                file.1 += 1;
            } else if line.starts_with('-') && !line.starts_with("---") {
                header_from_diff_git = false;
                file.2 += 1;
            }
        }
    }
    if let Some(done) = current {
        files.push(done);
    }
    files
}

struct TempIndexDir(PathBuf);

impl TempIndexDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("freedas-apply-idx-{}", ulid::Ulid::new()));
        let _ = std::fs::create_dir_all(&dir);
        Self(dir)
    }

    fn index_path(&self) -> PathBuf {
        self.0.join("index")
    }
}

impl Drop for TempIndexDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn is_valid_git_rev(rev: &str) -> bool {
    !rev.is_empty()
        && !rev.starts_with('-')
        && !rev.chars().any(|c| c.is_control() || c.is_whitespace())
}

fn shadow_diff_against_worktree(
    repo_git: &Path,
    excludes: &Path,
    commit: &str,
    work_tree: &Path,
) -> Result<String, Box<dyn std::error::Error>> {
    if !is_valid_git_rev(commit) || !work_tree.is_dir() {
        return Ok(String::new());
    }
    let tmp = TempIndexDir::new();
    let idx = tmp.index_path();
    let run_shadow = |args: &[&str]| -> Result<std::process::Output, std::io::Error> {
        let mut cmd = Command::new("git");
        if excludes.is_file() {
            cmd.args(["-c", &format!("core.excludesFile={}", excludes.display())]);
        }
        cmd.args(args)
            .current_dir(work_tree)
            .env("GIT_DIR", repo_git)
            .env("GIT_WORK_TREE", work_tree)
            .env("GIT_INDEX_FILE", &idx)
            .output()
    };

    if !run_shadow(&["read-tree", "--", commit])?.status.success() {
        return Ok(String::new());
    }
    if !run_shadow(&["add", "-N", "-A"])?.status.success() {
        return Ok(String::new());
    }
    let out = run_shadow(&["diff", "--no-color", "--no-ext-diff", commit, "--"])?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).to_string());
    }
    Ok(String::new())
}

fn format_diff_git_path(prefix: &str, rel: &str) -> String {
    let full = format!("{prefix}{rel}");
    let needs_quote = full
        .bytes()
        .any(|b| b == b'"' || b == b'\\' || b < 0x20 || b == 0x7f || b >= 0x80);
    if !needs_quote {
        return full;
    }
    let mut out = String::with_capacity(full.len() + 4);
    out.push('"');
    for b in full.bytes() {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'\r' => out.push_str("\\r"),
            b if b < 0x20 || b == 0x7f || b >= 0x80 => {
                out.push_str(&format!("\\{b:03o}"));
            }
            b => out.push(b as char),
        }
    }
    out.push('"');
    out
}

fn resolve_git_blob_sha(
    target_root: &Path,
    repo_git: Option<&Path>,
    snapshot_commit: Option<&str>,
    rel_path: &str,
) -> Option<String> {
    if let (Some(rg), Some(commit)) = (repo_git, snapshot_commit)
        && is_valid_git_rev(commit)
        && let Ok(out) = Command::new("git")
            .args([
                "--git-dir",
                rg.to_string_lossy().as_ref(),
                "rev-parse",
                "--verify",
                "-q",
                &format!("{commit}:{rel_path}"),
            ])
            .current_dir(target_root)
            .output()
        && out.status.success()
    {
        let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !sha.is_empty() {
            return Some(sha);
        }
    }
    if let Ok(out) = Command::new("git")
        .args(["rev-parse", "--verify", "-q", &format!("HEAD:{rel_path}")])
        .current_dir(target_root)
        .output()
        && out.status.success()
    {
        let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !sha.is_empty() {
            return Some(sha);
        }
    }
    None
}

fn enrich_tool_diffs(
    raw: &str,
    target_root: &Path,
    repo_git: Option<&Path>,
    snapshot_commit: Option<&str>,
) -> String {
    let lines: Vec<&str> = raw.lines().collect();
    let mut out = String::with_capacity(raw.len() + 256);
    let mut saw_diff_git = false;
    let mut saw_index = false;
    let mut seen_paths = std::collections::HashSet::new();

    for (idx, line) in lines.iter().enumerate() {
        if line.starts_with("diff --git ") {
            saw_diff_git = true;
            saw_index = false;
        } else if line.starts_with("index ") {
            saw_index = true;
        } else if let Some(old_rest) = line.strip_prefix("--- ")
            && let Some(next_line) = lines.get(idx + 1)
            && let Some(new_rest) = next_line.strip_prefix("+++ ")
            && !saw_diff_git
            && !saw_index
        {
            let old_path = parse_diff_header_path(old_rest, "a/");
            let new_path = parse_diff_header_path(new_rest, "b/");
            let rel = if new_path != "/dev/null" {
                new_path.as_str()
            } else {
                old_path.as_str()
            };
            if !rel.is_empty() && seen_paths.insert(rel.to_string()) {
                let a_tok = format_diff_git_path("a/", rel);
                let b_tok = format_diff_git_path("b/", rel);
                if old_path == "/dev/null" {
                    out.push_str(&format!(
                        "diff --git {a_tok} {b_tok}\nnew file mode 100644\nindex 0000000000000000000000000000000000000000..1111111111111111111111111111111111111111\n"
                    ));
                } else if let Some(sha) =
                    resolve_git_blob_sha(target_root, repo_git, snapshot_commit, &old_path)
                {
                    out.push_str(&format!("diff --git {a_tok} {b_tok}\n"));
                    if new_path == "/dev/null" {
                        out.push_str(&format!(
                            "deleted file mode 100644\nindex {sha}..0000000000000000000000000000000000000000\n"
                        ));
                    } else {
                        out.push_str(&format!(
                            "index {sha}..1111111111111111111111111111111111111111 100644\n"
                        ));
                    }
                }
            }
        } else if line.starts_with("+++ ") {
            saw_diff_git = false;
            saw_index = false;
        }
        out.push_str(line);
        out.push('\n');
    }
    if out.is_empty() && !raw.is_empty() {
        return raw.to_string();
    }
    out
}

#[cfg(test)]
fn collect_diff_from_session(
    paths: &Paths,
    db: &Db,
    target_root: &Path,
    summary: &SessionSummary,
) -> Result<String, Box<dyn std::error::Error>> {
    Ok(collect_diff_from_session_with_alt(paths, db, target_root, summary)?.0)
}

fn collect_diff_from_session_with_alt(
    paths: &Paths,
    db: &Db,
    target_root: &Path,
    summary: &SessionSummary,
) -> Result<(String, Option<PathBuf>), Box<dyn std::error::Error>> {
    // 1. If the session ran in a separate directory (e.g. a git worktree), inspect its git diff.
    let session_dir = PathBuf::from(if summary.cwd.is_empty() {
        &summary.project_root
    } else {
        &summary.cwd
    });
    let target_canon = target_root
        .canonicalize()
        .unwrap_or_else(|_| target_root.to_path_buf());
    let session_canon = session_dir
        .canonicalize()
        .unwrap_or_else(|_| session_dir.clone());
    if session_canon != target_canon && session_dir.is_dir() && is_inside_git_repo(&session_dir) {
        let out = Command::new("git")
            .args(["diff", "--no-color", "--no-ext-diff", "HEAD", "--"])
            .current_dir(&session_dir)
            .output()?;
        let mut combined = if out.status.success() {
            String::from_utf8_lossy(&out.stdout).to_string()
        } else {
            let fallback = Command::new("git")
                .args(["diff", "--no-color", "--no-ext-diff", "--"])
                .current_dir(&session_dir)
                .output()?;
            String::from_utf8_lossy(&fallback.stdout).to_string()
        };
        collect_untracked_diffs(&session_dir, &mut combined);
        if !combined.trim().is_empty() {
            let sess_git_objs = session_dir.join(".git/objects");
            let alt = sess_git_objs.is_dir().then_some(sess_git_objs);
            return Ok((combined, alt));
        }
    }

    // 2. Shadow-git snapshot diff: works for both single-turn sessions (1
    // pre-write snapshot vs session working tree, including newly created
    // files via intent-to-add in a temp index) and multi-turn sessions
    // (falling back to first..last snapshot if the worktree matches first).
    let snapshots = db.list_snapshot_rows(&summary.id)?;
    let snap_dir = paths.snapshot_dir(&summary.project_id);
    let repo_git = snap_dir.join("repo.git");
    let excludes = snap_dir.join("excludes");
    let snap_objects = repo_git.join("objects");
    let alt_objects = snap_objects.is_dir().then_some(snap_objects);
    if !snapshots.is_empty() && repo_git.exists() {
        let first = &snapshots[0].commit_sha;
        let work_tree = if session_dir.is_dir() {
            session_dir.as_path()
        } else {
            target_root
        };
        let wt_diff = shadow_diff_against_worktree(&repo_git, &excludes, first, work_tree)?;
        if !wt_diff.trim().is_empty() {
            return Ok((wt_diff, alt_objects));
        }
        if snapshots.len() >= 2 {
            let last = &snapshots[snapshots.len() - 1].commit_sha;
            let out = Command::new("git")
                .args([
                    "--git-dir",
                    repo_git.to_string_lossy().as_ref(),
                    "diff",
                    "--no-color",
                    "--no-ext-diff",
                    first,
                    last,
                ])
                .current_dir(target_root)
                .output()?;
            if out.status.success() {
                let diff = String::from_utf8_lossy(&out.stdout).to_string();
                if !diff.trim().is_empty() {
                    return Ok((diff, alt_objects));
                }
            }
        }
    }

    // 3. Fallback: aggregate tool diff metadata recorded on this session's turns.
    let mut tool_diffs = String::new();
    let parts_by_msg = db.list_parts_for_session(&summary.id)?;
    for msg in db.list_messages(&summary.id)? {
        for part in parts_by_msg.get(&msg.id).map(Vec::as_slice).unwrap_or(&[]) {
            if part.kind != "tool" && part.kind != "tool_result" {
                continue;
            }
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&part.data)
                && let Some(d) = v["metadata"]["diff"]
                    .as_str()
                    .or_else(|| v["diff"].as_str())
                && !d.trim().is_empty()
            {
                if !tool_diffs.is_empty() && !tool_diffs.ends_with('\n') {
                    tool_diffs.push('\n');
                }
                tool_diffs.push_str(d);
            }
        }
    }
    if tool_diffs.is_empty() {
        return Ok((tool_diffs, alt_objects));
    }
    let first_sha = snapshots.first().map(|s| s.commit_sha.as_str());
    let rg_opt = repo_git.exists().then_some(repo_git.as_path());
    let enriched = enrich_tool_diffs(&tool_diffs, target_root, rg_opt, first_sha);
    Ok((enriched, alt_objects))
}

fn run_git_apply(
    root: &Path,
    diff: &str,
    extra_args: &[&str],
    alt_objects: Option<&Path>,
) -> Result<std::process::Output, Box<dyn std::error::Error>> {
    use std::io::Write;
    let mut cmd = Command::new("git");
    cmd.arg("apply")
        .args(extra_args)
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(obj_dir) = alt_objects
        && obj_dir.is_dir()
    {
        let joined = match std::env::var_os("GIT_ALTERNATE_OBJECT_DIRECTORIES") {
            Some(existing) if !existing.is_empty() => {
                let mut paths = std::env::split_paths(&existing).collect::<Vec<_>>();
                paths.push(obj_dir.to_path_buf());
                std::env::join_paths(paths)?
            }
            _ => obj_dir.as_os_str().to_os_string(),
        };
        cmd.env("GIT_ALTERNATE_OBJECT_DIRECTORIES", joined);
    }
    let mut child = cmd.spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(diff.as_bytes())?;
        if !diff.is_empty() && !diff.ends_with('\n') {
            stdin.write_all(b"\n")?;
        }
    }
    Ok(child.wait_with_output()?)
}

/// Apply the latest session or worktree diff to `project_root` (`freedas apply`).
pub fn run_apply(
    paths: &Paths,
    db: &Db,
    project_root: &Path,
    session_id: Option<&str>,
    check_only: bool,
    three_way: bool,
) -> Result<i32, Box<dyn std::error::Error>> {
    if !is_inside_git_repo(project_root) {
        eprintln!(
            "freedas apply: {} is not inside a git repository",
            project_root.display()
        );
        return Ok(1);
    }

    let summary = if let Some(sid) = session_id {
        match db.get_session_any_project(sid)? {
            Some(s) => s,
            None => {
                eprintln!("freedas: session {sid} not found");
                return Ok(2);
            }
        }
    } else {
        let pid = db.ensure_project(project_root)?;
        let wt_prefix = paths.worktree_dir(&pid).to_string_lossy().to_string();
        let mut candidates = db.query_sessions(&SessionListFilter {
            scope: SessionScope::Project(pid.clone()),
            include_archived: false,
            only_archived: false,
            include_non_interactive: true,
            search: None,
            limit: 15,
            offset: 0,
        })?;
        for (row, root) in db.list_all_sessions(30, false)? {
            if root.starts_with(&wt_prefix)
                && !candidates.iter().any(|c| c.id == row.id)
                && let Some(full) = db.get_session_any_project(&row.id)?
            {
                candidates.push(full);
            }
        }
        candidates.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
        let mut chosen = None;
        for cand in &candidates {
            if let Ok((d, alt)) = collect_diff_from_session_with_alt(paths, db, project_root, cand)
                && !d.trim().is_empty()
            {
                chosen = Some((cand.clone(), d, alt));
                break;
            }
        }
        match chosen {
            Some((s, diff, alt)) => {
                return apply_resolved_diff(
                    project_root,
                    &s.id,
                    &diff,
                    check_only,
                    three_way,
                    alt.as_deref(),
                );
            }
            None => {
                eprintln!("freedas apply: no session diff found for this project");
                return Ok(1);
            }
        }
    };

    let (diff, alt) = collect_diff_from_session_with_alt(paths, db, project_root, &summary)?;
    if diff.trim().is_empty() {
        eprintln!("freedas apply: no diff found for session {}", summary.id);
        return Ok(1);
    }
    apply_resolved_diff(
        project_root,
        &summary.id,
        &diff,
        check_only,
        three_way,
        alt.as_deref(),
    )
}

fn apply_resolved_diff(
    project_root: &Path,
    session_id: &str,
    diff: &str,
    check_only: bool,
    three_way: bool,
    alt_objects: Option<&Path>,
) -> Result<i32, Box<dyn std::error::Error>> {
    let files = summarize_diff(diff);
    for (path, added, removed) in &files {
        println!("  {path} (+{added}, -{removed})");
    }

    let check = run_git_apply(project_root, diff, &["--check"], alt_objects)?;
    if check.status.success() {
        if check_only {
            println!(
                "session {session_id}: diff applies cleanly ({} file(s))",
                files.len()
            );
            return Ok(0);
        }
        let applied = run_git_apply(project_root, diff, &[], alt_objects)?;
        if !applied.status.success() {
            let err = String::from_utf8_lossy(&applied.stderr);
            eprintln!("freedas apply: git apply failed:\n{}", err.trim());
            return Ok(1);
        }
        println!(
            "applied diff from session {session_id} ({} file(s))",
            files.len()
        );
        return Ok(0);
    }

    let rev = run_git_apply(project_root, diff, &["--reverse", "--check"], alt_objects)?;
    if rev.status.success() {
        println!("session {session_id}: changes are already applied in the working tree");
        return Ok(0);
    }

    if three_way {
        if check_only {
            let merged_check =
                run_git_apply(project_root, diff, &["--check", "--3way"], alt_objects)?;
            let stderr = String::from_utf8_lossy(&merged_check.stderr);
            let stdout = String::from_utf8_lossy(&merged_check.stdout);
            let has_conflicts =
                stderr.contains("with conflicts") || stdout.contains("with conflicts");
            if merged_check.status.success() && !has_conflicts {
                println!(
                    "session {session_id}: diff applies with 3-way merge ({} file(s))",
                    files.len()
                );
                return Ok(0);
            }
            let detail = if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                stderr.trim()
            };
            eprintln!("freedas apply: 3-way merge check hit conflicts:\n{detail}");
            return Ok(1);
        }
        let merged = run_git_apply(project_root, diff, &["--3way"], alt_objects)?;
        let stderr = String::from_utf8_lossy(&merged.stderr);
        if merged.status.success() {
            println!(
                "applied diff from session {session_id} with 3-way merge ({} file(s))",
                files.len()
            );
            return Ok(0);
        }
        eprintln!(
            "freedas apply: 3-way merge hit conflicts:\n{}",
            stderr.trim()
        );
        return Ok(1);
    }

    let stderr = String::from_utf8_lossy(&check.stderr);
    eprintln!(
        "freedas apply: patch does not apply cleanly (pass --3way to attempt merge):\n{}",
        stderr.trim()
    );
    Ok(1)
}

fn collect_untracked_diffs(project_root: &Path, combined: &mut String) {
    const MAX_UNTRACKED_BYTES: u64 = 64 * 1024;
    let untracked = Command::new("git")
        .args(["ls-files", "-z", "--others", "--exclude-standard"])
        .current_dir(project_root)
        .output();
    if let Ok(out) = untracked
        && out.status.success()
    {
        for raw in out
            .stdout
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .take(200)
        {
            let file = String::from_utf8_lossy(raw).to_string();
            let rel = Path::new(&file);
            if rel.is_absolute()
                || rel
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                continue;
            }
            let path = project_root.join(rel);
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let mut bytes = Vec::new();
            let Ok(file_handle) = std::fs::File::open(&path) else {
                continue;
            };
            if std::io::Read::take(file_handle, MAX_UNTRACKED_BYTES + 1)
                .read_to_end(&mut bytes)
                .is_err()
            {
                continue;
            }
            if bytes.iter().take(8192).any(|b| *b == 0) {
                continue;
            }
            let truncated = bytes.len() as u64 > MAX_UNTRACKED_BYTES;
            bytes.truncate(MAX_UNTRACKED_BYTES as usize);
            let text = String::from_utf8_lossy(&bytes);
            let lines: Vec<&str> = text.lines().collect();
            combined.push_str(&format!(
                "diff --git a/{file} b/{file}
new file mode 100644
--- /dev/null
+++ b/{file}
@@ -0,0 +1,{} @@
",
                lines.len()
            ));
            for line in lines {
                combined.push('+');
                combined.push_str(line);
                combined.push('\n');
            }
            if truncated {
                combined.push_str("# [untracked file truncated]\n");
            }
        }
    }
}

/// Build a structured review prompt and diff payload for `freedas review`.
pub fn build_review_prompt(
    project_root: &Path,
    uncommitted: bool,
    base: Option<&str>,
    commit: Option<&str>,
    commit_title: Option<&str>,
    custom_prompt: Option<&str>,
) -> Result<String, Box<dyn std::error::Error>> {
    const MAX_DIFF_BYTES: usize = 180_000;
    let git_out = |args: &[&str]| -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git")
            .args(args)
            .current_dir(project_root)
            .output()?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("git {} failed: {}", args.join(" "), err.trim()).into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    };
    let validate_revision = |value: &str, kind: &str| -> Result<(), Box<dyn std::error::Error>> {
        if value.is_empty()
            || value.starts_with('-')
            || value.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(format!("invalid {kind} revision `{value}`").into());
        }
        Ok(())
    };

    if let Some(sha) = commit {
        validate_revision(sha, "commit")?;
    } else if let Some(branch) = base {
        validate_revision(branch, "base")?;
    }
    if !is_inside_git_repo(project_root) {
        return Err(format!("{} is not inside a git repository", project_root.display()).into());
    }

    let (scope_desc, mut diff) = if let Some(sha) = commit {
        let label = match commit_title {
            Some(t) => format!("commit {sha} ({t})"),
            None => format!("commit {sha}"),
        };
        // The trailing `--` terminates revision parsing even for unusual but
        // valid revision expressions; leading dashes are rejected above.
        (
            label,
            git_out(&["show", "--no-color", "--patch", sha, "--"])?,
        )
    } else if let Some(branch) = base {
        let range = format!("{branch}...HEAD");
        (
            format!("changes against base branch `{branch}`"),
            git_out(&["diff", "--no-color", &range, "--"])?,
        )
    } else {
        let _ = uncommitted;
        let mut combined = git_out(&["diff", "--no-color", "HEAD", "--"])
            .unwrap_or_else(|_| git_out(&["diff", "--no-color", "--"]).unwrap_or_default());
        collect_untracked_diffs(project_root, &mut combined);
        ("uncommitted working tree changes".into(), combined)
    };

    if diff.trim().is_empty() {
        return Err(format!("no diff found for {scope_desc}").into());
    }
    if diff.len() > MAX_DIFF_BYTES {
        let mut cut = MAX_DIFF_BYTES;
        while cut > 0 && !diff.is_char_boundary(cut) {
            cut -= 1;
        }
        diff.truncate(cut);
        diff.push_str("\n[diff truncated]");
    }

    let focus = custom_prompt
        .map(|p| format!("\nAdditional focus: {p}\n"))
        .unwrap_or_default();
    Ok(format!(
        "Perform a thorough, concrete code review of {scope_desc}. Report real bugs, security issues, regressions, and edge cases with file paths and line references. Skip praise and style nitpicks.{focus}\n\n```diff\n{diff}\n```"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(dir: &Path, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {:?}", out.stderr);
    }

    #[test]
    fn review_prompt_includes_untracked_file_contents() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        git(root, &["init"]);
        std::fs::write(root.join("new.rs"), "fn dangerous() { panic!() }\n").unwrap();
        let prompt = build_review_prompt(root, true, None, None, None, None).unwrap();
        assert!(prompt.contains("diff --git a/new.rs b/new.rs"), "{prompt}");
        assert!(prompt.contains("+fn dangerous() { panic!() }"), "{prompt}");
        assert!(!prompt.contains("--- Untracked files ---"), "{prompt}");
    }

    #[test]
    fn review_revisions_cannot_be_git_options() {
        let dir = tempfile::tempdir().unwrap();
        let err = build_review_prompt(dir.path(), false, None, Some("--output=pwn"), None, None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("invalid commit revision"), "{err}");
        let err = build_review_prompt(dir.path(), false, Some("--exec"), None, None, None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("invalid base revision"), "{err}");
    }

    #[test]
    fn decode_prompt_bytes_handles_utf8_and_utf16_boms() {
        let mut utf8_bom = vec![0xEF, 0xBB, 0xBF];
        utf8_bom.extend_from_slice(b"hello\r\nworld");
        assert_eq!(decode_prompt_bytes(&utf8_bom).unwrap(), "hello\nworld");

        let mut utf16le = vec![0xFF, 0xFE];
        for u in "hi\r\n".encode_utf16() {
            utf16le.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(decode_prompt_bytes(&utf16le).unwrap(), "hi\n");

        let mut utf16be = vec![0xFE, 0xFF];
        for u in "ok".encode_utf16() {
            utf16be.extend_from_slice(&u.to_be_bytes());
        }
        assert_eq!(decode_prompt_bytes(&utf16be).unwrap(), "ok");

        assert!(decode_prompt_bytes(&[0xFF, 0xFE, 0x61]).is_err());
    }

    #[test]
    fn read_prompt_from_reader_caps_and_combines_stdin() {
        let mut empty = std::io::Cursor::new(Vec::<u8>::new());
        assert_eq!(
            read_prompt_from_reader(&mut empty, false, StdinPromptMode::OptionalAppend).unwrap(),
            None
        );
        let mut empty_req = std::io::Cursor::new(b"   \n".as_slice());
        assert_eq!(
            read_prompt_from_reader(&mut empty_req, false, StdinPromptMode::Required)
                .unwrap_err()
                .0,
            2
        );
        let mut tty_req = std::io::Cursor::new(b"x".as_slice());
        assert_eq!(
            read_prompt_from_reader(&mut tty_req, true, StdinPromptMode::Required)
                .unwrap_err()
                .0,
            2
        );

        let huge = vec![b'a'; (PROMPT_SOURCE_READ_CAP as usize) + 64];
        let mut huge_reader = std::io::Cursor::new(huge);
        let read = read_prompt_from_reader(&mut huge_reader, false, StdinPromptMode::Required)
            .unwrap()
            .unwrap();
        assert!(read.contains("stdin truncated"), "{read}");

        let combined = combine_prompt_with_stdin(Some("review"), Some("diff text"));
        assert_eq!(combined, "review\n\n<stdin>\ndiff text\n</stdin>");
    }

    #[test]
    fn features_toggle_preserves_jsonc_and_passes_strict_config() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        std::fs::create_dir_all(&root).unwrap();
        let p = Paths {
            home: dir.path().join("home"),
            config_dir: dir.path().join("cfg"),
            data_dir: dir.path().join("data"),
            state_dir: dir.path().join("state"),
            cache_dir: dir.path().join("cache"),
            bin_dir: dir.path().join("bin"),
            project_root: root.clone(),
        };
        p.ensure_dirs().unwrap();
        let jsonc = p.config_dir.join("freedas.jsonc");
        std::fs::write(
            &jsonc,
            "{\n  // keep comment\n  \"hooks_enabled\": true\n}\n",
        )
        .unwrap();

        let cfg = Config::default();
        assert_eq!(
            run_features(
                &p,
                &cfg,
                FeaturesAction::Set {
                    feature: "vim_mode",
                    enable: true,
                    project: false
                }
            )
            .unwrap(),
            0
        );
        assert_eq!(
            run_features(
                &p,
                &cfg,
                FeaturesAction::Set {
                    feature: "hooks",
                    enable: false,
                    project: false
                }
            )
            .unwrap(),
            0
        );
        let saved = std::fs::read_to_string(&jsonc).unwrap();
        assert!(saved.contains("// keep comment"), "{saved}");
        let (reloaded, _) = freedas_core::config::load_detailed_strict(
            &p,
            &freedas_core::config::LoadOptions::default(),
        )
        .unwrap();
        assert!(reloaded.vim_mode);
        assert!(!reloaded.hooks_enabled);
    }

    #[test]
    fn apply_applies_worktree_diff_and_reports_conflicts() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        let wt = dir.path().join("wt");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init"]);
        std::fs::write(repo.join("a.txt"), "one\ntwo\n").unwrap();
        git(&repo, &["add", "a.txt"]);
        git(
            &repo,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "init",
            ],
        );
        git(
            &repo,
            &["worktree", "add", "-b", "wt1", wt.to_str().unwrap()],
        );
        std::fs::write(wt.join("a.txt"), "one\nchanged\n").unwrap();
        std::fs::write(wt.join("b.txt"), "brand new\n").unwrap();

        let p = Paths {
            home: dir.path().join("home"),
            config_dir: dir.path().join("cfg"),
            data_dir: dir.path().join("data"),
            state_dir: dir.path().join("state"),
            cache_dir: dir.path().join("cache"),
            bin_dir: dir.path().join("bin"),
            project_root: repo.clone(),
        };
        p.ensure_dirs().unwrap();
        let db = Db::open(&p.db_path()).unwrap();
        let pid_wt = db.ensure_project(&wt).unwrap();
        let sid = db
            .create_session_with(
                &pid_wt,
                "build",
                "wt work",
                None,
                Some(wt.to_str().unwrap()),
                true,
            )
            .unwrap();

        // Check-only leaves tree untouched.
        assert_eq!(
            run_apply(&p, &db, &repo, Some(&sid), true, false).unwrap(),
            0
        );
        assert_eq!(
            std::fs::read_to_string(repo.join("a.txt")).unwrap(),
            "one\ntwo\n"
        );
        assert!(!repo.join("b.txt").exists());

        // Real apply writes both changes.
        assert_eq!(
            run_apply(&p, &db, &repo, Some(&sid), false, false).unwrap(),
            0
        );
        assert_eq!(
            std::fs::read_to_string(repo.join("a.txt")).unwrap(),
            "one\nchanged\n"
        );
        assert_eq!(
            std::fs::read_to_string(repo.join("b.txt")).unwrap(),
            "brand new\n"
        );

        // Re-running detects already-applied changes cleanly.
        assert_eq!(
            run_apply(&p, &db, &repo, Some(&sid), false, false).unwrap(),
            0
        );

        // Conflicting working tree returns exit 1 cleanly.
        std::fs::write(repo.join("a.txt"), "one\nconflict\n").unwrap();
        assert_eq!(
            run_apply(&p, &db, &repo, Some(&sid), false, false).unwrap(),
            1
        );
    }

    #[test]
    fn apply_supports_single_turn_shadow_snapshot_for_modified_and_new_files() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        let target = dir.path().join("target");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init"]);
        std::fs::write(repo.join("existing.txt"), "one\n").unwrap();
        git(&repo, &["add", "existing.txt"]);
        git(
            &repo,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "init",
            ],
        );
        git(
            dir.path(),
            &[
                "clone",
                "-q",
                repo.to_str().unwrap(),
                target.to_str().unwrap(),
            ],
        );

        let p = Paths {
            home: dir.path().join("home"),
            config_dir: dir.path().join("cfg"),
            data_dir: dir.path().join("data"),
            state_dir: dir.path().join("state"),
            cache_dir: dir.path().join("cache"),
            bin_dir: dir.path().join("bin"),
            project_root: repo.clone(),
        };
        p.ensure_dirs().unwrap();
        let db = Db::open(&p.db_path()).unwrap();
        let pid = db.ensure_project(&repo).unwrap();
        let sid = db
            .create_session_with(
                &pid,
                "build",
                "single-turn edit",
                None,
                Some(repo.to_str().unwrap()),
                false,
            )
            .unwrap();
        let msg_id = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();

        // Capture the single pre-write shadow-git snapshot just like a single-turn session.
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let sha = rt.block_on(async {
            let store = freedas_git::SnapshotStore::open(&p.data_dir, &pid)
                .await
                .unwrap();
            store
                .snapshot(&repo, &tokio_util::sync::CancellationToken::new())
                .await
                .unwrap()
        });
        db.record_snapshot(&sid, &msg_id, &sha).unwrap();

        // Single-turn edits: modify a tracked file and create a brand-new untracked file.
        std::fs::write(repo.join("existing.txt"), "one\ntwo\n").unwrap();
        std::fs::write(repo.join("hello.txt"), "world\n").unwrap();

        // Check and apply in the same repo detect that changes are already present (exit 0).
        assert_eq!(run_apply(&p, &db, &repo, None, true, false).unwrap(), 0);
        assert_eq!(
            run_apply(&p, &db, &repo, Some(&sid), false, false).unwrap(),
            0
        );

        // Apply the single-turn session diff cleanly onto a clean target repo.
        assert_eq!(
            run_apply(&p, &db, &target, Some(&sid), true, false).unwrap(),
            0
        );
        assert_eq!(
            std::fs::read_to_string(target.join("existing.txt")).unwrap(),
            "one\n"
        );
        assert!(!target.join("hello.txt").exists());

        assert_eq!(
            run_apply(&p, &db, &target, Some(&sid), false, false).unwrap(),
            0
        );
        assert_eq!(
            std::fs::read_to_string(target.join("existing.txt")).unwrap(),
            "one\ntwo\n"
        );
        assert_eq!(
            std::fs::read_to_string(target.join("hello.txt")).unwrap(),
            "world\n"
        );
    }

    #[test]
    fn apply_recovers_reverted_single_turn_same_repo_diffs_from_tool_results() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init"]);
        std::fs::write(repo.join("existing.txt"), "one\n").unwrap();
        std::fs::write(repo.join("gone.txt"), "bye\n").unwrap();
        git(&repo, &["add", "existing.txt", "gone.txt"]);
        git(
            &repo,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "init",
            ],
        );

        let p = Paths {
            home: dir.path().join("home"),
            config_dir: dir.path().join("cfg"),
            data_dir: dir.path().join("data"),
            state_dir: dir.path().join("state"),
            cache_dir: dir.path().join("cache"),
            bin_dir: dir.path().join("bin"),
            project_root: repo.clone(),
        };
        p.ensure_dirs().unwrap();
        let db = Db::open(&p.db_path()).unwrap();
        let pid = db.ensure_project(&repo).unwrap();
        let sid = db
            .create_session_with(
                &pid,
                "build",
                "single-turn reverted",
                None,
                Some(repo.to_str().unwrap()),
                true,
            )
            .unwrap();
        let user_msg = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let sha = rt.block_on(async {
            let store = freedas_git::SnapshotStore::open(&p.data_dir, &pid)
                .await
                .unwrap();
            store
                .snapshot(&repo, &tokio_util::sync::CancellationToken::new())
                .await
                .unwrap()
        });
        db.record_snapshot(&sid, &user_msg, &sha).unwrap();

        // Record tool_result diff metadata (created, modified, deleted files)
        // as persisted by freedas-session, while leaving the repo reverted so
        // the single-turn shadow snapshot matches the working tree.
        let d_new = freedas_tools::unified_diff("hello.txt", "", "world\n", 200);
        let d_mod = freedas_tools::unified_diff("existing.txt", "one\n", "one\ntwo\n", 200);
        let d_del = freedas_tools::unified_diff("gone.txt", "bye\n", "", 200);
        for (idx, (call_id, tool, diff)) in [
            ("call_1", "write", d_new),
            ("call_2", "edit", d_mod),
            ("call_3", "apply_patch", d_del),
        ]
        .into_iter()
        .enumerate()
        {
            let tm = db
                .add_message(
                    &sid,
                    "tool",
                    &serde_json::json!({"tool": tool, "call_id": call_id}),
                )
                .unwrap();
            db.add_part(
                &sid,
                &tm,
                idx as i64,
                "tool_result",
                &serde_json::json!({
                    "tool": tool,
                    "call_id": call_id,
                    "output": "ok",
                    "metadata": { "diff": diff },
                }),
            )
            .unwrap();
        }

        // Summarize handles --- /dev/null and +++ /dev/null without diff --git.
        let resolved = collect_diff_from_session(
            &p,
            &db,
            &repo,
            &db.get_session_any_project(&sid).unwrap().unwrap(),
        )
        .unwrap();
        let summary = summarize_diff(&resolved);
        assert_eq!(
            summary,
            vec![
                ("hello.txt".into(), 1, 0),
                ("existing.txt".into(), 1, 0),
                ("gone.txt".into(), 0, 1),
            ]
        );

        // Same-repo --check leaves working tree reverted and exits 0.
        assert_eq!(run_apply(&p, &db, &repo, None, true, false).unwrap(), 0);
        assert!(!repo.join("hello.txt").exists());
        assert_eq!(
            std::fs::read_to_string(repo.join("existing.txt")).unwrap(),
            "one\n"
        );
        assert!(repo.join("gone.txt").exists());

        // Real apply restores the created, modified, and deleted changes.
        assert_eq!(
            run_apply(&p, &db, &repo, Some(&sid), false, false).unwrap(),
            0
        );
        assert_eq!(
            std::fs::read_to_string(repo.join("hello.txt")).unwrap(),
            "world\n"
        );
        assert_eq!(
            std::fs::read_to_string(repo.join("existing.txt")).unwrap(),
            "one\ntwo\n"
        );
        assert!(!repo.join("gone.txt").exists());
    }

    #[test]
    fn git_repo_detection_and_color_mode_work() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!is_inside_git_repo(dir.path()));
        assert_eq!(read_git_branch(dir.path()), "");
        git(dir.path(), &["init"]);
        assert!(is_inside_git_repo(dir.path()));
        let sub = dir.path().join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        assert!(is_inside_git_repo(&sub));
        let branch = read_git_branch(dir.path());
        assert!(!branch.is_empty());
        assert_eq!(read_git_branch(&sub), branch);

        // Worktree `.git` gitdir file (absolute) and detached HEAD.
        std::fs::write(dir.path().join("a.txt"), "a\n").unwrap();
        git(dir.path(), &["add", "a.txt"]);
        git(
            dir.path(),
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "init",
            ],
        );
        let wt = dir.path().join("wt-check");
        git(
            dir.path(),
            &["worktree", "add", "-b", "wt-branch", wt.to_str().unwrap()],
        );
        assert_eq!(read_git_branch(&wt), "wt-branch");

        // Relative gitdir file and detached HEAD.
        let rel_wt = dir.path().join("rel-wt");
        let fake_gitdir = dir.path().join("custom-gitdir");
        std::fs::create_dir_all(&rel_wt).unwrap();
        std::fs::create_dir_all(&fake_gitdir).unwrap();
        std::fs::write(rel_wt.join(".git"), "gitdir: ../custom-gitdir\n").unwrap();
        std::fs::write(fake_gitdir.join("HEAD"), "ref: refs/heads/feat/rel\n").unwrap();
        assert_eq!(read_git_branch(&rel_wt), "feat/rel");
        std::fs::write(
            fake_gitdir.join("HEAD"),
            "0123456789abcdef0123456789abcdef01234567\n",
        )
        .unwrap();
        assert_eq!(read_git_branch(&rel_wt), "HEAD");

        assert!(should_color("always", false));
        assert!(!should_color("never", true));
        assert!(!should_color("auto", false));
    }

    #[test]
    fn real_cli_completion_covers_nested_commands_and_enums() {
        let cmd = crate::Cli::command();
        for sh in ["bash", "zsh", "fish", "powershell", "elvish"] {
            let script = crate::completion::generate(&cmd, sh, &["freedas", "fd"]).unwrap();
            for expected in [
                "exec",
                "resume",
                "login",
                "features",
                "apply",
                "mcp",
                "no-alt-screen",
                "yolo",
                "lmstudio",
                "json",
                "read-only",
                "workspace-write",
                "full-access",
                "paths",
                "config",
                "prompt",
            ] {
                assert!(script.contains(expected), "{sh} missing {expected}");
            }
        }
        let zsh = crate::completion::generate(&cmd, "zsh", &["freedas"]).unwrap();
        for no_file_hint in [
            "--model",
            "--variant",
            "--agent",
            "--session",
            "--title",
            "--worktree",
            "--attach",
        ] {
            for line in zsh.lines().filter(|l| l.contains(no_file_hint)) {
                assert!(
                    !line.contains(":_files"),
                    "zsh completion for {no_file_hint} still suggests _files: {line}"
                );
            }
        }
    }

    #[test]
    fn default_completion_only_targets_freedas_not_fd() {
        let cmd = crate::Cli::command();
        let zsh = crate::completion::generate(&cmd, "zsh", &["freedas"]).unwrap();
        assert!(zsh.starts_with("#compdef freedas\n"), "{zsh}");
        assert!(!zsh.contains("#compdef freedas fd"));

        let bash = crate::completion::generate(&cmd, "bash", &["freedas"]).unwrap();
        assert!(bash.contains("complete -F __freedas_complete 'freedas'"));
        assert!(!bash.contains(" 'fd'"));

        let fish = crate::completion::generate(&cmd, "fish", &["freedas"]).unwrap();
        assert!(fish.contains("complete -c 'freedas'"));
        assert!(!fish.contains("complete -c 'fd'"));

        let pwsh = crate::completion::generate(&cmd, "powershell", &["freedas"]).unwrap();
        assert!(pwsh.contains("-CommandName @('freedas')"));
        assert!(!pwsh.contains("'fd'"));

        let elvish = crate::completion::generate(&cmd, "elvish", &["freedas"]).unwrap();
        assert!(elvish.contains("arg-completer[freedas]"));
        assert!(!elvish.contains("arg-completer[fd]"));
    }

    #[test]
    fn review_prompt_reports_not_inside_git_repo() {
        let dir = tempfile::tempdir().unwrap();
        let err = build_review_prompt(dir.path(), false, None, None, None, None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("not inside a git repository"), "{err}");
    }

    #[test]
    fn summarize_diff_handles_spaces_quoted_paths_and_embedded_b_slash() {
        let diff = concat!(
            "diff --git \"a/dir with spaces/file \\\"one\\\".txt\" \"b/dir with spaces/file \\\"one\\\".txt\"\n",
            "index 1111111..2222222 100644\n",
            "--- \"a/dir with spaces/file \\\"one\\\".txt\"\n",
            "+++ \"b/dir with spaces/file \\\"one\\\".txt\"\n",
            "@@ -1 +1 @@\n",
            "-old\n",
            "+new\n",
            "diff --git a/foo b/bar.txt b/foo b/bar.txt\n",
            "index 3333333..4444444 100644\n",
            "--- a/foo b/bar.txt\n",
            "+++ b/foo b/bar.txt\n",
            "@@ -1 +1,2 @@\n",
            " keep\n",
            "+added\n",
            "diff --git \"a/caf\\303\\251 note.md\" \"b/caf\\303\\251 note.md\"\n",
            "new file mode 100644\n",
            "--- /dev/null\n",
            "+++ \"b/caf\\303\\251 note.md\"\n",
            "@@ -0,0 +1 @@\n",
            "+hola\n",
            "diff --git a/old name.txt b/new name.txt\n",
            "similarity index 100%\n",
            "rename from old name.txt\n",
            "rename to new name.txt\n",
        );
        let summary = summarize_diff(diff);
        assert_eq!(
            summary,
            vec![
                ("dir with spaces/file \"one\".txt".into(), 1, 1),
                ("foo b/bar.txt".into(), 1, 0),
                ("café note.md".into(), 1, 0),
                ("new name.txt".into(), 0, 0),
            ]
        );
    }

    #[test]
    fn apply_supports_check_3way_and_tool_diffs_fallback_3way_merge() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        let target = dir.path().join("target");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init"]);
        std::fs::write(
            repo.join("notes.txt"),
            "line 1\nline 2\nline 3\nline 4\nline 5\n",
        )
        .unwrap();
        git(&repo, &["add", "notes.txt"]);
        git(
            &repo,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "init",
            ],
        );
        git(
            dir.path(),
            &[
                "clone",
                "-q",
                repo.to_str().unwrap(),
                target.to_str().unwrap(),
            ],
        );

        let p = Paths {
            home: dir.path().join("home"),
            config_dir: dir.path().join("cfg"),
            data_dir: dir.path().join("data"),
            state_dir: dir.path().join("state"),
            cache_dir: dir.path().join("cache"),
            bin_dir: dir.path().join("bin"),
            project_root: repo.clone(),
        };
        p.ensure_dirs().unwrap();
        let db = Db::open(&p.db_path()).unwrap();
        let pid = db.ensure_project(&repo).unwrap();
        let sid = db
            .create_session_with(
                &pid,
                "build",
                "tool diff 3way",
                None,
                Some(repo.to_str().unwrap()),
                true,
            )
            .unwrap();
        let user_msg = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let sha = rt.block_on(async {
            let store = freedas_git::SnapshotStore::open(&p.data_dir, &pid)
                .await
                .unwrap();
            store
                .snapshot(&repo, &tokio_util::sync::CancellationToken::new())
                .await
                .unwrap()
        });
        db.record_snapshot(&sid, &user_msg, &sha).unwrap();

        // Tool edited line 5, while target repo moved on line 1 (non-overlapping).
        let tool_diff = freedas_tools::unified_diff(
            "notes.txt",
            "line 1\nline 2\nline 3\nline 4\nline 5\n",
            "line 1\nline 2\nline 3\nline 4\nline 5 updated\n",
            200,
        );
        let tm = db
            .add_message(
                &sid,
                "tool",
                &serde_json::json!({"tool": "edit", "call_id": "call_1"}),
            )
            .unwrap();
        db.add_part(
            &sid,
            &tm,
            0,
            "tool_result",
            &serde_json::json!({
                "tool": "edit",
                "call_id": "call_1",
                "output": "ok",
                "metadata": { "diff": tool_diff },
            }),
        )
        .unwrap();

        // Advance target repo on line 2 (inside the 3-line hunk context, non-overlapping)
        // so direct apply fails and 3-way merge is required.
        std::fs::write(
            target.join("notes.txt"),
            "line 1\nline 2 upstream\nline 3\nline 4\nline 5\n",
        )
        .unwrap();
        git(&target, &["add", "notes.txt"]);
        git(
            &target,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "advance",
            ],
        );

        // Without --3way, check fails.
        assert_eq!(
            run_apply(&p, &db, &target, Some(&sid), true, false).unwrap(),
            1
        );
        // With --check --3way, returns 0 cleanly without mutating working tree.
        assert_eq!(
            run_apply(&p, &db, &target, Some(&sid), true, true).unwrap(),
            0
        );
        assert_eq!(
            std::fs::read_to_string(target.join("notes.txt")).unwrap(),
            "line 1\nline 2 upstream\nline 3\nline 4\nline 5\n"
        );
        // Real --3way applies both changes cleanly.
        assert_eq!(
            run_apply(&p, &db, &target, Some(&sid), false, true).unwrap(),
            0
        );
        assert_eq!(
            std::fs::read_to_string(target.join("notes.txt")).unwrap(),
            "line 1\nline 2 upstream\nline 3\nline 4\nline 5 updated\n"
        );

        // Conflicting --check --3way must exit non-zero and leave working tree untouched.
        std::fs::write(
            target.join("notes.txt"),
            "line 1\nline 2 upstream\nline 3\nline 4\nline 5 conflict\n",
        )
        .unwrap();
        git(&target, &["add", "notes.txt"]);
        git(
            &target,
            &[
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "conflict",
            ],
        );
        assert_eq!(
            run_apply(&p, &db, &target, Some(&sid), true, true).unwrap(),
            1
        );
        assert_eq!(
            std::fs::read_to_string(target.join("notes.txt")).unwrap(),
            "line 1\nline 2 upstream\nline 3\nline 4\nline 5 conflict\n"
        );
    }

    #[test]
    fn doctor_checks_config_perms_pinned_model_and_mcp_binaries() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        let bin_dir = dir.path().join("custom-bin");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&bin_dir).unwrap();
        let p = Paths {
            home: dir.path().join("home"),
            config_dir: dir.path().join("cfg"),
            data_dir: dir.path().join("data"),
            state_dir: dir.path().join("state"),
            cache_dir: dir.path().join("cache"),
            bin_dir: dir.path().join("bin"),
            project_root: root.clone(),
        };
        p.ensure_dirs().unwrap();

        let jsonc = p.config_dir.join("freedas.jsonc");
        std::fs::write(
            &jsonc,
            "{\"providers\":{\"custom\":{\"base_url\":\"https://example.com/v1\",\"headers\":{\"Authorization\":\"Bearer sk-test\"}}}}\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&jsonc, std::fs::Permissions::from_mode(0o644)).unwrap();
        }

        let mcp_exe = bin_dir.join("ok-mcp");
        std::fs::write(&mcp_exe, "#!/bin/sh\nexit 0\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&mcp_exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        let mut cfg = Config {
            model: Some("missing-provider/model-1".into()),
            ..Default::default()
        };
        cfg.mcp.insert(
            "ok_srv".into(),
            freedas_core::config::McpServerConfig {
                command: Some(vec!["ok-mcp".into()]),
                ..Default::default()
            },
        );
        cfg.mcp.insert(
            "bad_srv".into(),
            freedas_core::config::McpServerConfig {
                command: Some(vec!["definitely-missing-mcp-cmd".into()]),
                ..Default::default()
            },
        );

        let path_env = bin_dir.as_os_str();
        let checks = collect_doctor_checks_with_path(&p, &cfg, &[], None, Some(path_env));

        let perm = checks
            .iter()
            .find(|c| c.category == "config" && c.name == "permissions")
            .unwrap();
        #[cfg(unix)]
        {
            assert_eq!(perm.status, "warn", "{perm:?}");
            assert!(perm.detail.contains("0644"), "{perm:?}");
            assert!(perm.detail.contains("secrets/tokens"), "{perm:?}");
        }

        let model_chk = checks
            .iter()
            .find(|c| c.category == "auth" && c.name == "model")
            .unwrap();
        assert_eq!(model_chk.status, "warn", "{model_chk:?}");
        assert!(
            model_chk.detail.contains("missing-provider"),
            "{model_chk:?}"
        );

        let mcp_chk = checks
            .iter()
            .find(|c| c.category == "extensions" && c.name == "mcp")
            .unwrap();
        assert_eq!(mcp_chk.status, "warn", "{mcp_chk:?}");
        assert!(mcp_chk.detail.contains("bad_srv"), "{mcp_chk:?}");
        assert!(!mcp_chk.detail.contains("ok_srv"), "{mcp_chk:?}");

        // Fix permissions, store credential for pinned provider, remove missing MCP server -> all ok.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&jsonc, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        freedas_provider::credentials::store(&p.data_dir, "custom", "sk-1234567890").unwrap();
        cfg.providers.insert(
            "custom".into(),
            freedas_core::config::CustomProviderConfig {
                base_url: "https://example.com/v1".into(),
                ..Default::default()
            },
        );
        cfg.model = Some("custom/my-model".into());
        cfg.mcp.remove("bad_srv");

        let clean_checks = collect_doctor_checks_with_path(&p, &cfg, &[], None, Some(path_env));
        assert_eq!(
            clean_checks
                .iter()
                .find(|c| c.category == "config" && c.name == "permissions")
                .unwrap()
                .status,
            "ok"
        );
        assert_eq!(
            clean_checks
                .iter()
                .find(|c| c.category == "auth" && c.name == "model")
                .unwrap()
                .status,
            "ok"
        );
        let ok_mcp = clean_checks
            .iter()
            .find(|c| c.category == "extensions" && c.name == "mcp")
            .unwrap();
        assert_eq!(ok_mcp.status, "ok", "{ok_mcp:?}");
        assert!(ok_mcp.detail.contains("ok_srv"), "{ok_mcp:?}");
    }
}
