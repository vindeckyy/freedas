use std::process::Command;

#[test]
fn cli_budget_exceeded_exits_4_with_stderr_message() {
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    std::fs::create_dir_all(&proj).unwrap();

    for (use_fake, model_args) in [(false, vec!["-m", "openai/gpt-4o"]), (true, vec![])] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_freedas"));
        cmd.args([
            "-C",
            proj.to_str().unwrap(),
            "--config",
            "router.budget_usd=0.000001",
            "--strict-config",
            "run",
            "--ephemeral",
            "--skip-git-repo-check",
        ])
        .args(&model_args)
        .arg("hello")
        .env("FREEDAS_HOME", dir.path().join("home"))
        .env("FREEDAS_DATA", dir.path().join("data"))
        .env("FREEDAS_CONFIG_DIR", dir.path().join("config"))
        .env("FREEDAS_STATE", dir.path().join("state"))
        .env("FREEDAS_CACHE", dir.path().join("cache"))
        .env("OPENAI_API_KEY", "sk-test-budget");
        if use_fake {
            cmd.env("FREEDAS_TEST_PROVIDER", "fake");
        } else {
            cmd.env_remove("FREEDAS_TEST_PROVIDER");
        }
        let out = cmd.output().expect("spawn freedas");
        assert_eq!(
            out.status.code(),
            Some(4),
            "use_fake={use_fake}, stdout={}, stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("freedas: token/cost budget exceeded"),
            "unexpected stderr: {stderr}"
        );
    }
}

#[test]
fn cli_serve_honors_cd_flag_for_project_root() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpStream;
    use std::process::Stdio;

    let dir = tempfile::tempdir().unwrap();
    let outer = dir.path().join("outer");
    let target = dir.path().join("target_proj");
    std::fs::create_dir_all(&outer).unwrap();
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(outer.join("outer_only_sentinel.txt"), "outer").unwrap();
    std::fs::write(target.join("target_cd_sentinel.txt"), "target").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_freedas"))
        .current_dir(&outer)
        .args(["-C", target.to_str().unwrap(), "serve", "--port", "0"])
        .env("FREEDAS_HOME", dir.path().join("home"))
        .env("FREEDAS_DATA", dir.path().join("data"))
        .env("FREEDAS_CONFIG_DIR", dir.path().join("config"))
        .env("FREEDAS_STATE", dir.path().join("state"))
        .env("FREEDAS_CACHE", dir.path().join("cache"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn freedas serve");

    let stdout = child.stdout.take().expect("stdout pipe");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let addr = loop {
        line.clear();
        let n = reader.read_line(&mut line).expect("read serve line");
        assert!(n > 0, "freedas serve exited before printing listening addr");
        if let Some(rest) = line.trim().strip_prefix("freedas server on http://") {
            break rest.to_string();
        }
    };

    let mut stream = TcpStream::connect(&addr).expect("connect to server");
    write!(
        stream,
        "GET /find/file?query=target_cd_sentinel HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut resp = String::new();
    stream.read_to_string(&mut resp).unwrap();

    let mut outer_stream = TcpStream::connect(&addr).expect("connect to server");
    write!(
        outer_stream,
        "GET /find/file?query=outer_only_sentinel HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut outer_resp = String::new();
    outer_stream.read_to_string(&mut outer_resp).unwrap();

    let _ = child.kill();
    let _ = child.wait();

    assert!(
        resp.contains("target_cd_sentinel.txt"),
        "expected -C target file in /find/file response: {resp}"
    );
    assert!(
        !outer_resp.contains("outer_only_sentinel.txt"),
        "unexpected outer cwd file in /find/file response: {outer_resp}"
    );
}

fn cli_cmd_with_temp_env(base: &std::path::Path, proj: &std::path::Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_freedas"));
    cmd.args(["-C", proj.to_str().unwrap()])
        .env("FREEDAS_HOME", base.join("home"))
        .env("FREEDAS_DATA", base.join("data"))
        .env("FREEDAS_CONFIG_DIR", base.join("config"))
        .env("FREEDAS_STATE", base.join("state"))
        .env("FREEDAS_CACHE", base.join("cache"));
    cmd
}

#[test]
fn cli_stats_quota_accepts_window_5h_turns_zero_and_rejects_negative() {
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    std::fs::create_dir_all(&proj).unwrap();

    let mut cmd = cli_cmd_with_temp_env(dir.path(), &proj);
    cmd.args([
        "--config",
        "router.window_5h_turns=0",
        "--strict-config",
        "stats",
        "--quota",
        "--json",
    ]);
    let out = cmd.output().expect("spawn freedas stats --quota --json");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={}, stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("valid stats --quota --json output");
    assert_eq!(parsed["caps"]["window_5h_turns"], 0);
    assert_eq!(parsed["windows"]["window_5h"]["turns_cap"], 0);
    assert_eq!(parsed["windows"]["window_5h"]["turns_remaining"], 0);
    assert_eq!(parsed["windows"]["window_5h"]["turns"], 0);

    let mut bad_cmd = cli_cmd_with_temp_env(dir.path(), &proj);
    bad_cmd.args([
        "--config",
        "router.window_5h_turns=-1",
        "--strict-config",
        "stats",
        "--quota",
        "--json",
    ]);
    let bad_out = bad_cmd.output().expect("spawn freedas with negative cap");
    assert_ne!(bad_out.status.code(), Some(0));
    let bad_stderr = String::from_utf8_lossy(&bad_out.stderr);
    assert!(
        bad_stderr.contains("config:") && bad_stderr.contains("u64"),
        "expected invalid u64 config error, got: {bad_stderr}"
    );
}

#[test]
fn cli_stats_quota_and_json_render_recorded_usage_and_preserve_default() {
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    let data_dir = dir.path().join("data");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::create_dir_all(&data_dir).unwrap();

    let db = freedas_db::Db::open(&data_dir.join("freedas.db")).unwrap();
    let pid = db.ensure_project(&proj).unwrap();
    let sid = db.create_session(&pid, "build", "seed", None).unwrap();
    db.record_usage(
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
    db.record_usage(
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
    db.record_tool_usage(&sid, "read", 25).unwrap();
    drop(db);

    // Default `freedas stats` preserves exact tab-separated output.
    let default_out = cli_cmd_with_temp_env(dir.path(), &proj)
        .arg("stats")
        .output()
        .expect("spawn freedas stats");
    assert_eq!(default_out.status.code(), Some(0));
    let default_stdout = String::from_utf8_lossy(&default_out.stdout);
    assert_eq!(
        default_stdout,
        "anthropic\tclaude-sonnet-4-5\tin=600\tout=200\tcost=$0.0450\nopenai\tgpt-4o\tin=300\tout=100\tcost=$0.0150\n"
    );

    // `freedas stats --quota` reports 5h/7d windows, headroom, reset ETA, and providers.
    let quota_out = cli_cmd_with_temp_env(dir.path(), &proj)
        .args([
            "--config",
            "router.window_5h_turns=5",
            "--config",
            "router.weekly_tokens=100000",
            "--strict-config",
            "stats",
            "--quota",
        ])
        .output()
        .expect("spawn freedas stats --quota");
    assert_eq!(
        quota_out.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&quota_out.stderr)
    );
    let quota_stdout = String::from_utf8_lossy(&quota_out.stdout);
    assert!(
        quota_stdout.contains(
            "quota 5h: turns=2/5 (3 left) tokens=1200 in=900 out=300 cache_read=60 cost=$0.0600 resets_in="
        ),
        "{quota_stdout}"
    );
    assert!(
        quota_stdout.contains("5h provider anthropic: turns=1"),
        "{quota_stdout}"
    );
    assert!(
        quota_stdout.contains("quota 7d: turns=2 tokens=1200/100000 (98800 left)"),
        "{quota_stdout}"
    );

    // `freedas stats --quota --json` emits valid JSON with project_usage, windows, and caps.
    let json_out = cli_cmd_with_temp_env(dir.path(), &proj)
        .args([
            "--config",
            "router.window_5h_turns=5",
            "--config",
            "router.weekly_tokens=100000",
            "stats",
            "--quota",
            "--json",
        ])
        .output()
        .expect("spawn freedas stats --quota --json");
    assert_eq!(json_out.status.code(), Some(0));
    let parsed: serde_json::Value = serde_json::from_slice(&json_out.stdout).unwrap();
    assert_eq!(parsed["project_usage"].as_array().unwrap().len(), 2);
    assert_eq!(parsed["windows"]["window_5h"]["turns"], 2);
    assert_eq!(parsed["windows"]["window_5h"]["turns_cap"], 5);
    assert_eq!(parsed["windows"]["window_5h"]["turns_remaining"], 3);
    assert_eq!(parsed["windows"]["window_7d"]["tokens"], 1200);
    assert_eq!(parsed["windows"]["window_7d"]["tokens_remaining"], 98800);
    assert_eq!(
        parsed["windows"]["window_5h"]["providers"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let tools_json_out = cli_cmd_with_temp_env(dir.path(), &proj)
        .args(["stats", "--tools", "--json"])
        .output()
        .expect("spawn freedas stats --tools --json");
    assert_eq!(tools_json_out.status.code(), Some(0));
    let parsed_tools: serde_json::Value = serde_json::from_slice(&tools_json_out.stdout).unwrap();
    assert_eq!(parsed_tools["tools"][0]["tool"], "read");
    assert_eq!(parsed_tools["tools"][0]["calls"], 1);
}

#[test]
fn cli_window_quota_exceeded_exits_4_with_stderr_message() {
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    std::fs::create_dir_all(&proj).unwrap();

    let mut cmd = cli_cmd_with_temp_env(dir.path(), &proj);
    cmd.args([
        "--config",
        "router.window_5h_turns=0",
        "--strict-config",
        "run",
        "--ephemeral",
        "--skip-git-repo-check",
        "hello",
    ])
    .env("FREEDAS_TEST_PROVIDER", "fake");
    let out = cmd.output().expect("spawn freedas run with 0-turn 5h cap");
    assert_eq!(
        out.status.code(),
        Some(4),
        "stdout={}, stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("freedas: quota exceeded:") && stderr.contains("5h"),
        "expected quota exceeded diagnostic on stderr, got: {stderr}"
    );
}
