use std::process::{Command, Stdio};

#[test]
fn cli_exec_conflicts_exit_2_for_model_variant_and_worktree_while_completions_work() {
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    std::fs::create_dir_all(&proj).unwrap();

    for (args, expected_flag) in [
        (
            vec![
                "-m",
                "openai/gpt-4o",
                "exec",
                "-m",
                "anthropic/claude-sonnet-4-5",
                "hi",
            ],
            "--model",
        ),
        (
            vec!["--variant", "low", "exec", "--variant", "high", "hi"],
            "--variant",
        ),
        (
            vec!["--worktree=wt-a", "exec", "--worktree=wt-b", "hi"],
            "--worktree",
        ),
        (
            vec!["--worktree", "--auto", "exec", "--worktree=wt-b", "hi"],
            "--worktree",
        ),
        (
            vec![
                "-s",
                "read-only",
                "exec",
                "--skip-git-repo-check",
                "-s",
                "workspace-write",
                "hi",
            ],
            "--sandbox",
        ),
        (
            vec!["--agent", "plan", "exec", "--agent", "build", "hi"],
            "--agent",
        ),
        (
            vec!["-p", "alpha", "exec", "--profile", "beta", "hi"],
            "--profile",
        ),
        (
            vec!["-C", "/tmp/one", "exec", "-C", "/tmp/two", "hi"],
            "--cd",
        ),
        (
            vec![
                "-s",
                "read-only",
                "review",
                "--uncommitted",
                "-s",
                "workspace-write",
            ],
            "--sandbox",
        ),
        (
            vec![
                "--agent",
                "plan",
                "review",
                "--uncommitted",
                "--agent",
                "build",
            ],
            "--agent",
        ),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_freedas"))
            .current_dir(&proj)
            .args(&args)
            .env("FREEDAS_HOME", dir.path().join("home"))
            .env("FREEDAS_DATA", dir.path().join("data"))
            .env("FREEDAS_CONFIG_DIR", dir.path().join("config"))
            .env("FREEDAS_STATE", dir.path().join("state"))
            .env("FREEDAS_CACHE", dir.path().join("cache"))
            .output()
            .expect("spawn freedas");
        assert_eq!(
            out.status.code(),
            Some(2),
            "args={args:?}, stdout={}, stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("conflicting") && stderr.contains(expected_flag),
            "expected conflicting {expected_flag} message, got: {stderr}"
        );
    }

    for (shell, marker) in [
        ("bash", "__freedas_complete"),
        ("zsh", "#compdef freedas"),
        ("fish", "complete -c 'freedas'"),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_freedas"))
            .args(["completion", shell])
            .output()
            .expect("spawn freedas completion");
        assert_eq!(out.status.code(), Some(0), "completion {shell}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains(marker), "completion {shell}: {stdout}");
    }
}

#[cfg(unix)]
#[test]
fn cli_headless_run_with_pty_stdin_never_hangs_in_json_or_redirected_stderr() {
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::time::{Duration, Instant};

    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    std::fs::create_dir_all(proj.join(".freedas")).unwrap();
    std::fs::write(proj.join(".env"), "SECRET=1\n").unwrap();
    std::fs::write(
        proj.join(".freedas/freedas.jsonc"),
        r#"{"permission":{"read":{".env":"ask"}}}"#,
    )
    .unwrap();

    for format_args in [
        vec![
            "run",
            "--ephemeral",
            "--skip-git-repo-check",
            "--format",
            "json",
            "READ:.env",
        ],
        vec!["run", "--ephemeral", "--skip-git-repo-check", "READ:.env"],
    ] {
        let mut master: libc::c_int = -1;
        let mut slave: libc::c_int = -1;
        let rc = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(rc, 0, "openpty failed");
        let _master_guard = unsafe { OwnedFd::from_raw_fd(master) };
        let slave_fd = unsafe { OwnedFd::from_raw_fd(slave) };

        let mut child = Command::new(env!("CARGO_BIN_EXE_freedas"))
            .current_dir(&proj)
            .args(&format_args)
            .env("FREEDAS_TEST_PROVIDER", "fake")
            .env("FREEDAS_HOME", dir.path().join("home"))
            .env("FREEDAS_DATA", dir.path().join("data"))
            .env("FREEDAS_CONFIG_DIR", dir.path().join("config"))
            .env("FREEDAS_STATE", dir.path().join("state"))
            .env("FREEDAS_CACHE", dir.path().join("cache"))
            .stdin(Stdio::from(slave_fd))
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn freedas with pty stdin");

        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().expect("try_wait") {
                break status;
            }
            if start.elapsed() > Duration::from_secs(10) {
                let _ = child.kill();
                let _ = child.wait();
                panic!("freedas {format_args:?} hung on PTY stdin with stderr=/dev/null");
            }
            std::thread::sleep(Duration::from_millis(25));
        };
        assert_eq!(
            status.code(),
            Some(3),
            "expected blocked exit code 3 for {format_args:?}"
        );
        if format_args.contains(&"json") {
            let mut stdout = String::new();
            use std::io::Read;
            child
                .stdout
                .take()
                .unwrap()
                .read_to_string(&mut stdout)
                .unwrap();
            assert!(stdout.contains("\"permission.asked\""), "{stdout}");
            assert!(stdout.contains("\"response\":\"reject\""), "{stdout}");
        }
    }
}
