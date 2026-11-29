//! Codex-parity CLI commands: `doctor`, `sandbox`, `completion`, `execpolicy`,
//! `hooks`, and non-interactive `review` diff assembly.

use std::path::{Path, PathBuf};
use std::process::Command;

use clap::CommandFactory;
use freedas_core::config::{Config, ConfigLayerInfo};
use freedas_core::paths::Paths;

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
    let known_providers = [
        "openai",
        "anthropic",
        "google",
        "openrouter",
        "opencode-zen",
        "opencode-go",
        "freedas",
    ];
    let configured_providers: Vec<&str> = known_providers
        .iter()
        .copied()
        .filter(|p| {
            freedas_provider::oauth::credential_key_for(&paths.data_dir, p)
                .is_some_and(|k| !k.trim().is_empty())
        })
        .collect();
    if configured_providers.is_empty() && cfg.providers.is_empty() {
        cred_status = "warn";
        cred_notes
            .push("no provider credentials configured (run `freedas providers login`)".into());
    } else {
        let mut names: Vec<String> = configured_providers.iter().map(|s| (*s).into()).collect();
        for custom in cfg.providers.keys() {
            names.push(format!("{custom} (custom)"));
        }
        cred_notes.push(format!("providers ready: {}", names.join(", ")));
    }
    checks.push(DoctorCheck {
        category: "auth".into(),
        name: "credentials".into(),
        status: cred_status.into(),
        detail: cred_notes.join("; "),
    });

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
    let branch = freedas_git::branch(&paths.project_root);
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
    writable.extend(extra_dirs.iter().cloned());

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

/// Inspect or dry-run configured lifecycle hooks (`freedas hooks`).
pub async fn run_hooks_cmd(
    paths: &Paths,
    cfg: &Config,
    action: &str,
    event: Option<&str>,
    target: Option<&str>,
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
        "test" => {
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
        other => {
            eprintln!("freedas hooks: unknown action `{other}` (expected list or test)");
            Ok(2)
        }
    }
}

/// Generate shell completion scripts dynamically from Clap's command tree.
pub fn run_completion(shell: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let cmd = crate::Cli::command();
    let subs: Vec<(String, String)> = cmd
        .get_subcommands()
        .filter(|s| !s.is_hide_set())
        .map(|s| {
            let about = s
                .get_about()
                .map(|a| a.to_string().replace(['\'', '"', '\n'], " "))
                .unwrap_or_default();
            (s.get_name().to_string(), about)
        })
        .collect();
    let flags: Vec<String> = cmd
        .get_arguments()
        .filter_map(|a| a.get_long().map(|l| format!("--{l}")))
        .collect();

    match shell.trim().to_ascii_lowercase().as_str() {
        "bash" => {
            let sub_names: Vec<&str> = subs.iter().map(|(n, _)| n.as_str()).collect();
            println!(
                "# bash completion for freedas\n\
_freedas_completions() {{\n\
    local cur=\"${{COMP_WORDS[COMP_CWORD]}}\"\n\
    local subs=\"{}\"\n\
    local flags=\"{}\"\n\
    if [[ ${{COMP_CWORD}} -eq 1 ]]; then\n\
        COMPREPLY=( $(compgen -W \"$subs $flags\" -- \"$cur\") )\n\
    else\n\
        COMPREPLY=( $(compgen -W \"$flags\" -- \"$cur\") )\n\
    fi\n\
}}\n\
complete -F _freedas_completions freedas fd",
                sub_names.join(" "),
                flags.join(" ")
            );
            Ok(0)
        }
        "zsh" => {
            println!("#compdef freedas fd\n_freedas() {{\n  local -a commands\n  commands=(");
            for (name, about) in &subs {
                println!("    '{name}:{about}'");
            }
            println!("  )\n  _describe 'command' commands\n}}\ncompdef _freedas freedas fd");
            Ok(0)
        }
        "fish" => {
            println!("# fish completion for freedas");
            for (name, about) in &subs {
                println!("complete -c freedas -n '__fish_use_subcommand' -a '{name}' -d '{about}'");
                println!("complete -c fd -n '__fish_use_subcommand' -a '{name}' -d '{about}'");
            }
            for flag in &flags {
                let bare = flag.trim_start_matches("--");
                println!("complete -c freedas -l '{bare}'");
                println!("complete -c fd -l '{bare}'");
            }
            Ok(0)
        }
        "powershell" | "pwsh" => {
            let quoted: Vec<String> = subs
                .iter()
                .map(|(n, _)| format!("'{n}'"))
                .chain(flags.iter().map(|f| format!("'{f}'")))
                .collect();
            println!(
                "Register-ArgumentCompleter -Native -CommandName freedas,fd -ScriptBlock {{\n\
    param($wordToComplete, $commandAst, $cursorPosition)\n\
    @({}) | Where-Object {{ $_ -like \"$wordToComplete*\" }} | ForEach-Object {{\n\
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)\n\
    }}\n\
}}",
                quoted.join(", ")
            );
            Ok(0)
        }
        other => {
            eprintln!(
                "freedas completion: unsupported shell `{other}` (use bash, zsh, fish, or powershell)"
            );
            Ok(2)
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
    const MAX_UNTRACKED_BYTES: u64 = 64 * 1024;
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

    let (scope_desc, mut diff) = if let Some(sha) = commit {
        validate_revision(sha, "commit")?;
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
        validate_revision(branch, "base")?;
        let range = format!("{branch}...HEAD");
        (
            format!("changes against base branch `{branch}`"),
            git_out(&["diff", "--no-color", &range, "--"])?,
        )
    } else {
        let _ = uncommitted;
        let mut combined = git_out(&["diff", "--no-color", "HEAD", "--"])
            .unwrap_or_else(|_| git_out(&["diff", "--no-color", "--"]).unwrap_or_default());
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
                use std::io::Read as _;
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
}
