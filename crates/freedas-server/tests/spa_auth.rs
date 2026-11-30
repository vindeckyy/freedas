use std::sync::Arc;

use axum::http::StatusCode;
use freedas_core::paths::Paths;
use freedas_db::Db;
use freedas_server::{Auth, app, app_with_auth};
use reqwest::header::{AUTHORIZATION, HOST, WWW_AUTHENTICATE};

fn temp_server_setup() -> (tempfile::TempDir, Arc<Db>, Paths) {
    let dir = tempfile::tempdir().expect("tempdir");
    let project_root = dir.path().join("project");
    std::fs::create_dir_all(&project_root).expect("project dir");
    let paths = Paths {
        home: dir.path().join("home"),
        config_dir: dir.path().join("config"),
        data_dir: dir.path().join("data"),
        state_dir: dir.path().join("state"),
        cache_dir: dir.path().join("cache"),
        bin_dir: dir.path().join("bin"),
        project_root,
    };
    let db = Arc::new(Db::open(&paths.db_path()).expect("open db"));
    (dir, db, paths)
}

async fn bind_and_serve(router: axum::Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind ephemeral port");
    let addr = listener.local_addr().expect("local addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn freedas_server_token_serves_spa_shell_and_protects_api_and_sse() {
    let (_dir, db, paths) = temp_server_setup();
    let token = "wave8a_test_bearer_token";
    // Dedicated integration-test process: single test owns FREEDAS_SERVER_TOKEN.
    unsafe {
        std::env::set_var("FREEDAS_SERVER_TOKEN", token);
    }

    let base = bind_and_serve(app(db.clone(), paths.clone())).await;
    let client = reqwest::Client::new();

    // Static SPA shell routes and health succeed without bearer auth.
    let root_resp = client.get(format!("{base}/")).send().await.expect("GET /");
    assert_eq!(root_resp.status(), StatusCode::OK);
    let csp = root_resp
        .headers()
        .get(reqwest::header::CONTENT_SECURITY_POLICY)
        .and_then(|v| v.to_str().ok())
        .expect("Content-Security-Policy header on GET /")
        .to_string();
    assert!(csp.contains("style-src 'self' 'sha256-"), "{csp}");
    assert!(csp.contains("script-src 'self' 'sha256-"), "{csp}");
    assert!(csp.contains("frame-ancestors 'none'"), "{csp}");
    assert!(!csp.contains("'unsafe-inline'"), "{csp}");
    let root_html = root_resp.text().await.expect("HTML body");
    assert!(root_html.contains("<main "), "expected SPA HTML");

    let head_resp = client
        .head(format!("{base}/"))
        .send()
        .await
        .expect("HEAD /");
    assert_eq!(head_resp.status(), StatusCode::OK);

    let index_resp = client
        .get(format!("{base}/index.html"))
        .send()
        .await
        .expect("GET /index.html");
    assert_eq!(index_resp.status(), StatusCode::OK);

    let favicon_resp = client
        .get(format!("{base}/favicon.ico"))
        .send()
        .await
        .expect("GET /favicon.ico");
    assert_eq!(favicon_resp.status(), StatusCode::OK);

    let health_resp = client
        .get(format!("{base}/global/health"))
        .send()
        .await
        .expect("GET /global/health");
    assert_eq!(health_resp.status(), StatusCode::OK);

    // API, SSE, and non-GET root requests require Bearer auth (resetting backoff after one 401 check).
    let unauth_session = client
        .get(format!("{base}/session"))
        .send()
        .await
        .expect("unauth /session");
    assert_eq!(unauth_session.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        unauth_session
            .headers()
            .get(WWW_AUTHENTICATE)
            .and_then(|v| v.to_str().ok()),
        Some("Bearer")
    );

    // Reset consecutive auth fail backoff with an authorized call.
    let authed_session = client
        .get(format!("{base}/session"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .expect("authed /session");
    assert_eq!(authed_session.status(), StatusCode::OK);

    let unauth_event = client
        .get(format!("{base}/event"))
        .header("accept", "text/event-stream")
        .send()
        .await
        .expect("unauth /event");
    assert_eq!(unauth_event.status(), StatusCode::UNAUTHORIZED);

    let authed_event = client
        .get(format!("{base}/event"))
        .header("accept", "text/event-stream")
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .expect("authed /event");
    assert_eq!(authed_event.status(), StatusCode::OK);
    drop(authed_event);

    for (method, path) in [
        (reqwest::Method::GET, "/config"),
        (reqwest::Method::GET, "/global/event"),
        (reqwest::Method::POST, "/session"),
        (reqwest::Method::POST, "/"),
    ] {
        let resp = client
            .request(method.clone(), format!("{base}{path}"))
            .send()
            .await
            .expect("unauth protected route");
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED, "{method} {path}");
        // Reset backoff between failures so test stays fast.
        let _ = client
            .get(format!("{base}/session"))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .send()
            .await;
    }

    // Loopback Host header check is STILL enforced on GET / when loopback_only is set.
    let loopback_base = bind_and_serve(app_with_auth(
        db,
        paths,
        Auth::new(Some(token.into()), None).loopback_only(),
    ))
    .await;
    let foreign_host = client
        .get(format!("{loopback_base}/"))
        .header(HOST, "evil.example:4096")
        .send()
        .await
        .expect("foreign host GET /");
    assert_eq!(foreign_host.status(), StatusCode::FORBIDDEN);

    let local_host = client
        .get(format!("{loopback_base}/"))
        .header(HOST, "127.0.0.1:4096")
        .send()
        .await
        .expect("loopback host GET /");
    assert_eq!(local_host.status(), StatusCode::OK);

    unsafe {
        std::env::remove_var("FREEDAS_SERVER_TOKEN");
    }
}
