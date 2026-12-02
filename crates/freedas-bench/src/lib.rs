//! Benchmark harness: run tasks in sandboxes and measure accuracy/cost.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

const MAX_TASK_YAML_BYTES: usize = 128 * 1024;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Task {
    pub id: String,
    pub prompt: String,
    pub repo: String,
    pub base_branch: String,
    pub timeout_minutes: u32,
}

#[derive(Debug, Serialize)]
pub struct BenchResult {
    pub task_id: String,
    /// Only sandboxed runs count toward the pass total.
    pub verified: bool,
    pub passed: bool,
    pub cost_usd: f64,
    pub tokens: u64,
}

pub fn load_task(dir: &Path) -> Result<Task, String> {
    let path = dir.join("task.yaml");
    let text = read_capped_task_yaml(&path)?;
    parse_task_yaml(&text)
}

fn read_capped_task_yaml(path: &Path) -> Result<String, String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() {
        return Err(format!("refusing symlink task file: {}", path.display()));
    }
    if !meta.is_file() {
        return Err(format!("not a regular task file: {}", path.display()));
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let fmeta = file.metadata().map_err(|e| e.to_string())?;
    if !fmeta.is_file() {
        return Err(format!("not a regular task file: {}", path.display()));
    }
    let mut buf = Vec::with_capacity(fmeta.len().min(MAX_TASK_YAML_BYTES as u64) as usize);
    file.take((MAX_TASK_YAML_BYTES + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() > MAX_TASK_YAML_BYTES {
        return Err(format!(
            "task file exceeds {MAX_TASK_YAML_BYTES} byte limit: {}",
            path.display()
        ));
    }
    String::from_utf8(buf).map_err(|e| e.to_string())
}

/// Minimal YAML reader for flat `task.yaml` files: comments, quoted and plain
/// scalars, plain-scalar continuations, and `|` / `>` block scalars.
pub fn parse_task_yaml(text: &str) -> Result<Task, String> {
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let raw = lines[i];
        let trimmed = raw.trim();
        i += 1;
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = leading_whitespace_chars(raw);
        if indent > 0 {
            // Nested mapping outside a block scalar; task.yaml is flat.
            continue;
        }
        let Some((key, rest)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let rest = rest.trim();
        if rest.starts_with('|') || rest.starts_with('>') {
            let folded = rest.starts_with('>');
            let strip = rest.contains('-');
            let mut body: Vec<&str> = Vec::new();
            let mut body_indent: Option<usize> = None;
            while i < lines.len() {
                let line = lines[i];
                if !line.trim().is_empty() {
                    let line_indent = leading_whitespace_chars(line);
                    if line_indent <= indent {
                        break;
                    }
                    body_indent.get_or_insert(line_indent);
                }
                body.push(line);
                i += 1;
            }
            while body.last().is_some_and(|line| line.trim().is_empty()) {
                body.pop();
            }
            let body_indent = body_indent.unwrap_or(0);
            let dedented: Vec<&str> = body
                .iter()
                .map(|line| strip_leading_whitespace_chars(line, body_indent))
                .collect();
            let mut value = if folded {
                dedented.join(" ")
            } else {
                dedented.join("\n")
            };
            if !strip {
                value.push('\n');
            }
            fields.insert(key.to_string(), value);
            continue;
        }

        let mut value = if let Some((quote, after_open)) = rest
            .strip_prefix('"')
            .map(|s| ('"', s))
            .or_else(|| rest.strip_prefix('\'').map(|s| ('\'', s)))
        {
            match after_open.split_once(quote) {
                Some((quoted, _)) => quoted.to_string(),
                None => after_open.to_string(),
            }
        } else {
            strip_comment(rest).to_string()
        };
        // Plain scalars fold continuation lines indented under the key.
        while i < lines.len() {
            let next = lines[i];
            let next_indent = leading_whitespace_chars(next);
            if next.trim().is_empty() || next_indent <= indent {
                break;
            }
            value.push(' ');
            value.push_str(strip_comment(next.trim()));
            i += 1;
        }
        fields.insert(key.to_string(), value.trim().to_string());
    }

    let id = fields.remove("id").ok_or("task.yaml missing id")?;
    // The id becomes a filesystem component and a log token: a tight charset
    // rejects traversal, absolute paths, and control-character forgery.
    let id_ok = !id.is_empty()
        && id.len() <= 64
        && !id.contains("..")
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
    if !id_ok {
        return Err(format!("task.yaml id {id:?} must match [A-Za-z0-9_-]"));
    }
    for leftover in fields.keys() {
        eprintln!("freedas-bench: ignoring unknown task.yaml key {leftover:?}");
    }
    Ok(Task {
        id,
        prompt: fields.remove("prompt").ok_or("task.yaml missing prompt")?,
        repo: fields.remove("repo").ok_or("task.yaml missing repo")?,
        base_branch: fields
            .remove("base_branch")
            .ok_or("task.yaml missing base_branch")?,
        timeout_minutes: match fields.remove("timeout_minutes") {
            Some(value) => value
                .parse::<u32>()
                .map_err(|e| format!("task.yaml timeout_minutes: {e}"))?,
            None => 30,
        },
    })
}

fn leading_whitespace_chars(line: &str) -> usize {
    line.chars().take_while(|c| c.is_whitespace()).count()
}

fn strip_leading_whitespace_chars(line: &str, max_chars: usize) -> &str {
    for (stripped, (idx, ch)) in line.char_indices().enumerate() {
        if stripped == max_chars || !ch.is_whitespace() {
            return &line[idx..];
        }
    }
    ""
}

fn strip_comment(value: &str) -> &str {
    for (i, ch) in value.char_indices() {
        if ch == '#'
            && value[..i]
                .chars()
                .next_back()
                .is_none_or(|c| c.is_ascii_whitespace())
        {
            return value[..i].trim_end();
        }
    }
    value.trim_end()
}

pub fn list_tasks(suite: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(root) = suite.canonicalize() else {
        return out;
    };
    if let Ok(entries) = std::fs::read_dir(suite) {
        for e in entries.flatten() {
            // Symlinked entries would pull task content from outside the suite.
            if e.file_type().map(|t| t.is_symlink()).unwrap_or(true) {
                continue;
            }
            let p = e.path();
            let yaml_ok = std::fs::symlink_metadata(p.join("task.yaml"))
                .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink());
            if !p.is_dir() || !yaml_ok {
                continue;
            }
            if let Ok(canon) = p.canonicalize()
                && canon.starts_with(&root)
            {
                out.push(canon);
            }
        }
    }
    out.sort();
    out
}

/// Run one task's tests; convenience wrapper that drops the sandbox flag.
/// Test-only: production callers must see `verified`, not just `passed`.
#[cfg(test)]
async fn run_task_tests(repo: &Path, task_dir: &Path) -> bool {
    run_task_tests_verified(repo, task_dir).await.passed
}

/// Outcome of one task's tests: pass/fail plus whether an OS sandbox
/// contained the run. A run without a sandbox backend is unverified; record
/// it as such (benchmark validity gate).
pub struct TaskOutcome {
    pub passed: bool,
    pub verified: bool,
}

enum TaskScript {
    Absent,
    Valid { script: PathBuf, tests_dir: PathBuf },
    Invalid,
}

fn resolve_task_script(task_dir: &Path) -> TaskScript {
    let Ok(task_root) = task_dir.canonicalize() else {
        return TaskScript::Invalid;
    };
    let tests_dir = task_dir.join("tests");
    if std::fs::symlink_metadata(&tests_dir).is_err() {
        return TaskScript::Absent;
    }
    let Ok(tests_canon) = tests_dir.canonicalize() else {
        return TaskScript::Invalid;
    };
    if !tests_canon.starts_with(&task_root) || !tests_canon.is_dir() {
        return TaskScript::Invalid;
    }
    let script = tests_dir.join("run.sh");
    if std::fs::symlink_metadata(&script).is_err() {
        return TaskScript::Absent;
    }
    let Ok(script_canon) = script.canonicalize() else {
        return TaskScript::Invalid;
    };
    if !script_canon.starts_with(&task_root) || !script_canon.is_file() {
        return TaskScript::Invalid;
    }
    TaskScript::Valid {
        script: script_canon,
        tests_dir: tests_canon,
    }
}

/// Run one task's tests in a checked-out repo, bounded by the task's
/// `timeout_minutes` (clamped to 1..=60 so a bad task.yaml cannot hang a
/// bench run). A task with no runner fails: a missing check is not a pass.
pub async fn run_task_tests_verified(repo: &Path, task_dir: &Path) -> TaskOutcome {
    let fail = |verified: bool| TaskOutcome {
        passed: false,
        verified,
    };
    let timeout_minutes = load_task(task_dir)
        .map(|task| task.timeout_minutes)
        .unwrap_or(30)
        .clamp(1, 60);
    // An escaping or dangling tests/run.sh must fail closed instead of
    // falling back to a repo test runner.
    let task_script = match resolve_task_script(task_dir) {
        TaskScript::Absent => None,
        TaskScript::Valid { script, tests_dir } => Some((script, tests_dir)),
        TaskScript::Invalid => return fail(false),
    };
    let (program, args, task_env): (String, Vec<String>, Vec<(String, String)>) =
        if let Some((script_canon, tests_canon)) = task_script {
            (
                "/bin/bash".to_string(),
                vec![script_canon.to_string_lossy().into_owned()],
                vec![(
                    "TASK_DIR".to_string(),
                    tests_canon.to_string_lossy().into_owned(),
                )],
            )
        } else if repo.join("Cargo.toml").exists() {
            ("cargo".to_string(), vec!["test".to_string()], Vec::new())
        } else if repo.join("package.json").exists() {
            ("npm".to_string(), vec!["test".to_string()], Vec::new())
        } else if repo.join("pyproject.toml").exists() {
            ("pytest".to_string(), Vec::new(), Vec::new())
        } else {
            return fail(true);
        };
    let policy = freedas_sandbox::SandboxPolicy {
        read: vec![repo.to_path_buf(), task_dir.to_path_buf()],
        write: vec![repo.to_path_buf()],
        network: "deny".to_string(),
        env_allowlist: Vec::new(),
        timeout_ms: u64::from(timeout_minutes) * 60_000,
        cwd: Some(repo.to_path_buf()),
        allow_all_reads: false,
    };
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let (argv, verified, _mount_guard) = match freedas_sandbox::wrap_command_with_cleanup(
        &policy, &program, &arg_refs,
    ) {
        Some((wrapped, guard)) => (wrapped, true, Some(guard)),
        None => {
            // Untrusted test code without a sandbox is a fail, not a pass —
            // opt in explicitly for trusted suites on bare-metal machines.
            if std::env::var("FREEDAS_BENCH_ALLOW_UNSANDBOXED").as_deref() != Ok("1") {
                eprintln!(
                    "freedas: sandbox: no backend; refusing untrusted bench tests (set FREEDAS_BENCH_ALLOW_UNSANDBOXED=1 to override)"
                );
                return fail(false);
            }
            eprintln!("freedas: sandbox: no backend available; running bench without OS sandbox");
            let mut v = vec![program.clone()];
            v.extend(args.clone());
            (v, false, None)
        }
    };
    let (prog, rest) = argv.split_first().expect("non-empty sandbox argv");
    let mut command = tokio::process::Command::new(prog);
    command
        .args(rest)
        .current_dir(repo)
        .kill_on_drop(true)
        .env_clear()
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    for (k, v) in bench_env(repo) {
        command.env(k, v);
    }
    for (k, v) in task_env {
        command.env(k, v);
    }
    #[cfg(unix)]
    command.process_group(0);
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(_) => return fail(verified),
    };
    let mut pgid_guard = ChildGroupGuard(child.id());
    let limit = Duration::from_secs(u64::from(timeout_minutes) * 60);
    match tokio::time::timeout(limit, child.wait()).await {
        Ok(Ok(status)) => {
            pgid_guard.disarm();
            TaskOutcome {
                passed: status.success(),
                verified,
            }
        }
        Ok(Err(_)) => fail(verified),
        Err(_) => {
            pgid_guard.kill_now();
            let _ = child.start_kill();
            let _ = tokio::time::timeout(Duration::from_millis(200), child.wait()).await;
            fail(verified)
        }
    }
}

/// Minimal environment for bench test subprocesses: PATH/TMP plus locale.
/// Provider keys, tokens, and the user's real HOME never reach the task's
/// tests; HOME is the checked-out repo so writes stay in the workspace.
fn bench_env(repo: &Path) -> Vec<(String, String)> {
    const KEYS: &[&str] = &["PATH", "TMPDIR", "TMP", "TEMP", "LANG"];
    let mut out: Vec<(String, String)> = std::env::vars()
        .filter(|(k, _)| KEYS.contains(&k.as_str()) || k.starts_with("LC_"))
        .collect();
    out.push(("HOME".to_string(), repo.to_string_lossy().into_owned()));
    out.push(("USER".to_string(), "freedas-bench".to_string()));
    out
}

/// Kill the whole process group via killpg; no /bin/kill dependency.
struct ChildGroupGuard(Option<u32>);

impl ChildGroupGuard {
    fn disarm(&mut self) {
        self.0 = None;
    }

    fn kill_now(&mut self) {
        if let Some(pid) = self.0.take() {
            kill_group(Some(pid));
        }
    }
}

impl Drop for ChildGroupGuard {
    fn drop(&mut self) {
        self.kill_now();
    }
}

fn kill_group(pid: Option<u32>) {
    #[cfg(unix)]
    if let Some(pid) = pid {
        unsafe { killpg(pid as i32, 9) };
    }
    #[cfg(not(unix))]
    let _ = pid;
}

#[cfg(unix)]
unsafe extern "C" {
    fn killpg(pgrp: i32, sig: i32) -> i32;
}

pub fn summarize(results: &[BenchResult]) -> String {
    // An unsandboxed PASS proves nothing; only verified runs count.
    let passed = results.iter().filter(|r| r.passed && r.verified).count();
    let total_cost: f64 = results.iter().map(|r| r.cost_usd).sum();
    let total_tokens: u64 = results.iter().map(|r| r.tokens).sum();
    let mean_cost = if results.is_empty() {
        0.0
    } else {
        total_cost / results.len() as f64
    };
    format!(
        "passed {passed}/{} · mean cost ${mean_cost:.4}/task · {total_tokens} tokens",
        results.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_task_yaml() {
        let t = parse_task_yaml(
            "id: t1\nprompt: \"add tests\"\nrepo: o/r\nbase_branch: main\ntimeout_minutes: 10\n",
        )
        .unwrap();
        assert_eq!(t.id, "t1");
        assert_eq!(t.timeout_minutes, 10);
    }

    #[test]
    fn parses_block_scalars_comments_and_continuations() {
        let text = r#"# benchmark task
id: 't2' # quoted
prompt: |
  add tests for the parser

  and fix the docs
repo: o/r  # trailing comment
base_branch: main
  continued
timeout_minutes: 5
"#;
        let t = parse_task_yaml(text).unwrap();
        assert_eq!(t.id, "t2");
        assert_eq!(t.prompt, "add tests for the parser\n\nand fix the docs\n");
        assert_eq!(t.repo, "o/r");
        assert_eq!(t.base_branch, "main continued");
        assert_eq!(t.timeout_minutes, 5);
    }

    #[test]
    fn parses_folded_block_scalar() {
        let t = parse_task_yaml("id: t3\nprompt: >-\n  one\n  two\nrepo: o/r\nbase_branch: dev\n")
            .unwrap();
        assert_eq!(t.prompt, "one two");
    }

    #[tokio::test]
    async fn missing_test_runner_fails() {
        let dir = tempfile::tempdir().unwrap();
        let task = tempfile::tempdir().unwrap();
        assert!(!run_task_tests(dir.path(), task.path()).await);
    }

    #[test]
    fn summarize_counts() {
        let results = vec![
            BenchResult {
                task_id: "a".into(),
                verified: true,
                passed: true,
                cost_usd: 0.10,
                tokens: 100,
            },
            BenchResult {
                task_id: "b".into(),
                verified: true,
                passed: false,
                cost_usd: 0.20,
                tokens: 200,
            },
        ];
        assert!(summarize(&results).contains("passed 1/2"));
    }

    #[test]
    fn load_task_refuses_symlinks_and_oversized_files() {
        let dir = tempfile::tempdir().unwrap();
        let big = format!(
            "id: big\nprompt: \"{}\"\nrepo: o/r\nbase_branch: main\n",
            "x".repeat(MAX_TASK_YAML_BYTES)
        );
        std::fs::write(dir.path().join("task.yaml"), big).unwrap();
        let err = load_task(dir.path()).unwrap_err();
        assert!(err.contains("byte limit"), "{err}");

        #[cfg(unix)]
        {
            let target_dir = tempfile::tempdir().unwrap();
            let target = target_dir.path().join("outside.yaml");
            std::fs::write(
                &target,
                "id: ext\nprompt: hi\nrepo: o/r\nbase_branch: main\n",
            )
            .unwrap();
            let sym_task = tempfile::tempdir().unwrap();
            std::os::unix::fs::symlink(&target, sym_task.path().join("task.yaml")).unwrap();
            let err = load_task(sym_task.path()).unwrap_err();
            assert!(err.contains("refusing symlink"), "{err}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn escaping_or_dangling_run_sh_symlink_fails_closed_without_repo_fallback() {
        let repo = tempfile::tempdir().unwrap();
        // Even with Cargo.toml present, an escaping or dangling tests/run.sh must fail closed.
        std::fs::write(
            repo.path().join("Cargo.toml"),
            "[package]\nname = \"dummy\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();

        let outside = tempfile::tempdir().unwrap();
        let outside_script = outside.path().join("evil.sh");
        std::fs::write(&outside_script, "#!/bin/sh\nexit 0\n").unwrap();

        let task = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(task.path().join("tests")).unwrap();
        std::os::unix::fs::symlink(&outside_script, task.path().join("tests/run.sh")).unwrap();
        let out = run_task_tests_verified(repo.path(), task.path()).await;
        assert!(!out.passed);
        assert!(!out.verified);

        std::fs::remove_file(task.path().join("tests/run.sh")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("missing.sh"),
            task.path().join("tests/run.sh"),
        )
        .unwrap();
        let out = run_task_tests_verified(repo.path(), task.path()).await;
        assert!(!out.passed);
        assert!(!out.verified);
    }

    #[test]
    fn parses_block_scalars_with_under_indented_multibyte_utf8_lines() {
        let text = concat!(
            "id: utf8_under\n",
            "prompt: |\n",
            "    first line\n",
            "  \u{1F980} crab\n",
            " \u{00E9}lan\n",
            "   \u{03B1}\u{03B2}\u{03B3}\n",
            "\n",
            "      extra\n",
            "    \n",
            "repo: o/r\n",
            "base_branch: main\n",
        );
        let t = parse_task_yaml(text).unwrap();
        assert_eq!(
            t.prompt,
            "first line\n\u{1F980} crab\n\u{00E9}lan\n\u{03B1}\u{03B2}\u{03B3}\n\n  extra\n"
        );

        let folded = concat!(
            "id: utf8_fold\n",
            "prompt: >-\n",
            "    one\n",
            "  \u{1F980} two\n",
            " \u{00E9}three\n",
            "repo: o/r\n",
            "base_branch: main\n",
        );
        let tf = parse_task_yaml(folded).unwrap();
        assert_eq!(tf.prompt, "one \u{1F980} two \u{00E9}three");
    }

    #[test]
    fn parses_block_scalars_with_unicode_leading_whitespace() {
        // First block line uses two ideographic spaces (U+3000, 6 bytes total);
        // subsequent lines mix single U+3000, ASCII spaces, NBSP (U+00A0), and multi-byte text.
        let text = concat!(
            "id: unicode_ws\n",
            "prompt: |\n",
            "\u{3000}\u{3000}first\n",
            "\u{3000}\u{1F980} second\n",
            "  two ascii\n",
            "\u{00A0}\u{00E9}lan\n",
            "\u{3000}\u{3000}  extra\n",
            "repo: caf\u{00E9}#1 # trailing comment\n",
            "base_branch: \"main # quoted\"\n",
        );
        let t = parse_task_yaml(text).unwrap();
        assert_eq!(
            t.prompt,
            "first\n\u{1F980} second\ntwo ascii\n\u{00E9}lan\n  extra\n"
        );
        assert_eq!(t.repo, "caf\u{00E9}#1");
        assert_eq!(t.base_branch, "main # quoted");

        // First block line uses 2 ASCII spaces while subsequent lines use multi-byte whitespace.
        let mixed = concat!(
            "id: unicode_ws_mixed\n",
            "prompt: |-\n",
            "  first\n",
            "\u{3000}\u{3000}ideographic\n",
            "\u{00A0}\u{00E9}lan\n",
            "repo: o/r\n",
            "base_branch: main\n",
            "\u{3000}continued # comment\n",
        );
        let tm = parse_task_yaml(mixed).unwrap();
        assert_eq!(tm.prompt, "first\nideographic\n\u{00E9}lan");
        assert_eq!(tm.base_branch, "main continued");
    }
}
