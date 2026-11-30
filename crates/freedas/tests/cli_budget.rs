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
