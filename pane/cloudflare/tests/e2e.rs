//! End-to-end check of pane's Worker: builds it with worker-build, serves it
//! with `wrangler dev` over a stand-in assets folder (the real Dioxus build
//! takes minutes and is checked by pane/web's own CI), and checks that
//! `GET /version.json` bypasses Access while pages, static assets, client-side
//! routes, and `/api/*` fail closed (`503` without Access vars; `302` login
//! redirects on page/asset requests and `401` on API/callback requests when
//! configured without a valid Access JWT).
//!
//! Ignored by plain `cargo test` because it needs worker-build and wrangler;
//! `mise run ci` runs it with `cargo test --test e2e -- --ignored`
//! (standards/tasks/cloudflare-worker-assets.toml).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Stops `wrangler dev` and removes the assets folder, even when a check fails.
struct Server {
    child: Child,
    assets: PathBuf,
    log: PathBuf,
}

impl Server {
    fn log(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap_or_default()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // SIGTERM first, so wrangler stops the workerd processes it started;
        // a SIGKILL would leave them holding the port.
        let _ = Command::new("kill")
            .arg(self.child.id().to_string())
            .status();
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.assets);
        let _ = std::fs::remove_file(&self.log);
    }
}

struct HttpResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

impl HttpResponse {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// A port nothing is listening on right now.
fn free_port() -> Result<u16> {
    Ok(std::net::TcpListener::bind(("127.0.0.1", 0))?
        .local_addr()?
        .port())
}

/// One HTTP/1.1 request; returns status, parsed headers, and body.
fn request_full(port: u16, method: &str, path: &str, headers: &[&str]) -> Result<HttpResponse> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
    for h in headers {
        head.push_str(h);
        head.push_str("\r\n");
    }
    head.push_str("Content-Length: 0\r\n\r\n");
    stream.write_all(head.as_bytes())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (raw_head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
    let mut lines = raw_head.lines();
    let status_line = lines.next().ok_or("no status line")?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or("no status code")?;
    let parsed_headers = lines
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some((name.trim().to_ascii_lowercase(), value.trim().to_string()))
        })
        .collect();
    Ok(HttpResponse {
        status,
        headers: parsed_headers,
        body: body.to_owned(),
    })
}

/// Starts `wrangler dev` on a free port and returns it with the port. A port
/// that was free can be taken before wrangler listens on it (workerd and the
/// inspector bind ephemeral ports too), so a port in use gets a new one, up
/// to three tries.
fn start(tag: &str, vars: &[(&str, &str)]) -> Result<(Server, u16)> {
    let mut tries = 0;
    loop {
        tries += 1;
        let port = free_port()?;
        match start_on(port, tag, vars) {
            Ok(server) => return Ok((server, port)),
            Err(e) if tries < 3 && e.to_string().contains("Address already in use") => {}
            Err(e) => return Err(e),
        }
    }
}

fn start_on(port: u16, tag: &str, vars: &[(&str, &str)]) -> Result<Server> {
    let assets = std::env::temp_dir().join(format!("pane-e2e-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(assets.join("data"))?;
    std::fs::write(
        assets.join("index.html"),
        "<!doctype html><title>pane e2e</title>",
    )?;
    std::fs::write(assets.join("data/snapshot.json"), "{\"e2e\":true}")?;
    std::fs::write(
        assets.join("version.json"),
        "{\"project\":\"pane/cloudflare\"}",
    )?;

    let built = Command::new("worker-build").arg("--release").status()?;
    if !built.success() {
        return Err("worker-build failed".into());
    }
    let log = assets.with_extension("log");
    let out = std::fs::File::create(&log)?;
    let mut cmd = Command::new("wrangler");
    cmd.args(["dev", "--ip", "127.0.0.1", "--port", &port.to_string()])
        .arg("--assets")
        .arg(&assets);
    for (k, v) in vars {
        cmd.arg("--var").arg(format!("{k}:{v}"));
    }
    let child = cmd
        .stdin(Stdio::null())
        .stdout(out.try_clone()?)
        .stderr(out)
        .spawn()?;
    let mut server = Server { child, assets, log };

    let deadline = Instant::now() + Duration::from_secs(90);
    while Instant::now() < deadline {
        if matches!(
            request_full(port, "GET", "/version.json", &[]),
            Ok(ref r) if r.status == 200
        ) {
            return Ok(server);
        }
        // wrangler exits at once when it can't listen; don't wait out the 90s.
        if matches!(server.child.try_wait(), Ok(Some(_))) {
            return Err(format!("wrangler dev exited; its log:\n{}", server.log()).into());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err(format!(
        "wrangler dev did not start within 90 seconds; its log:\n{}",
        server.log()
    )
    .into())
}

fn check_cases(port: u16, cases: &[(&str, &str, &[&str], u16, &str)]) -> Result<()> {
    let mut failures = Vec::new();
    for &(method, path, headers, want_status, want_body) in cases {
        let resp = request_full(port, method, path, headers)?;
        if resp.status != want_status || !resp.body.contains(want_body) {
            failures.push(format!(
                "{method} {path}: got {} '{}', want {want_status} '{want_body}'",
                resp.status, resp.body
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

fn check_redirects(port: u16, cases: &[(&str, &str, &[&str], &[&str])]) -> Result<()> {
    let login_prefix = "https://example.cloudflareaccess.com/cdn-cgi/access/login/";
    let mut failures = Vec::new();
    for &(method, path, headers, want_location_parts) in cases {
        let resp = request_full(port, method, path, headers)?;
        let loc = resp.header("location").unwrap_or("");
        let missing: Vec<&str> = want_location_parts
            .iter()
            .copied()
            .filter(|part| !loc.contains(part))
            .collect();
        if resp.status != 302 || !loc.starts_with(login_prefix) || !missing.is_empty() {
            failures.push(format!(
                "{method} {path}: got {} location='{loc}' (missing {missing:?})",
                resp.status
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

fn check_unconfigured(port: u16) -> Result<()> {
    let ver = request_full(port, "GET", "/version.json", &[])?;
    assert_eq!(ver.status, 200);
    assert_eq!(ver.header("cache-control"), Some("no-store"));
    check_cases(
        port,
        &[
            ("GET", "/version.json", &[], 200, "pane/cloudflare"),
            ("GET", "/", &[], 503, "Cloudflare Access is not configured"),
            (
                "GET",
                "/data/snapshot.json",
                &[],
                503,
                "Cloudflare Access is not configured",
            ),
            (
                "GET",
                "/projects/pane",
                &["Sec-Fetch-Mode: navigate"],
                503,
                "Cloudflare Access is not configured",
            ),
            (
                "GET",
                "/api/health",
                &[],
                503,
                "Cloudflare Access is not configured",
            ),
            (
                "POST",
                "/api/health",
                &[],
                503,
                "Cloudflare Access is not configured",
            ),
            (
                "GET",
                "/api/nope",
                &[],
                503,
                "Cloudflare Access is not configured",
            ),
        ],
    )
}

fn check_configured_api(port: u16) -> Result<()> {
    check_cases(
        port,
        &[
            ("GET", "/version.json", &[], 200, "pane/cloudflare"),
            (
                "GET",
                "/cdn-cgi/access/authorized?token=not-a-jwt&redirect_url=/approve",
                &[],
                401,
                "missing JWT payload",
            ),
            (
                "GET",
                "/api/health",
                &[],
                401,
                "missing Cloudflare Access JWT",
            ),
            (
                "GET",
                "/api/health",
                &["Cf-Access-Jwt-Assertion: not-a-jwt"],
                401,
                "missing JWT payload",
            ),
            (
                "POST",
                "/api/health",
                &[],
                401,
                "missing Cloudflare Access JWT",
            ),
            (
                "POST",
                "/api/jobs/billing-check/run",
                &["Content-Type: application/json"],
                401,
                "missing Cloudflare Access JWT",
            ),
            (
                "GET",
                "/api/nope",
                &[],
                401,
                "missing Cloudflare Access JWT",
            ),
        ],
    )
}

fn check_configured_redirects(port: u16) -> Result<()> {
    check_redirects(
        port,
        &[
            ("GET", "/", &[], &["kid=test-aud", "redirect_url=%2F"]),
            (
                "GET",
                "/data/snapshot.json",
                &[],
                &["kid=test-aud", "redirect_url=%2Fdata%2Fsnapshot.json"],
            ),
            (
                "GET",
                "/projects/pane",
                &["Sec-Fetch-Mode: navigate"],
                &["kid=test-aud", "redirect_url=%2Fprojects%2Fpane"],
            ),
            (
                "GET",
                "/",
                &["Cf-Access-Jwt-Assertion: not-a-jwt"],
                &["kid=test-aud", "redirect_url=%2F"],
            ),
            (
                "GET",
                "/",
                &["Cookie: CF_Authorization=not-a-jwt"],
                &["kid=test-aud", "redirect_url=%2F"],
            ),
        ],
    )
}

#[test]
#[ignore = "needs worker-build and wrangler; mise run ci runs it"]
fn worker_serves_assets_and_api_fails_closed_without_access() -> Result<()> {
    // 1. Without ACCESS_TEAM / ACCESS_AUD, only GET/HEAD /version.json succeeds;
    //    every asset, SPA route, and /api/* route fails closed 503.
    {
        let (_server, port) = start("unconfigured", &[])?;
        check_unconfigured(port)?;
    }

    // 2. With ACCESS_TEAM / ACCESS_AUD set, GET/HEAD /version.json succeeds,
    //    unauthenticated GET pages/assets redirect 302 to Access login, and
    //    /api/* and callback failures return 401.
    {
        let (_server, port2) = start(
            "configured",
            &[("ACCESS_TEAM", "example"), ("ACCESS_AUD", "test-aud")],
        )?;
        check_configured_api(port2)?;
        check_configured_redirects(port2)?;
    }

    Ok(())
}
