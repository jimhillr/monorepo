//! End-to-end check of pane's Worker: builds it with worker-build, serves it
//! with `wrangler dev` over a stand-in assets folder (the real Dioxus build
//! takes minutes and is checked by pane/web's own CI), and checks that pages
//! and data come from the assets, client-side routes get index.html, and
//! every `/api/*` route fails closed without a verified Cloudflare Access JWT.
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

/// A port nothing is listening on right now.
fn free_port() -> Result<u16> {
    Ok(std::net::TcpListener::bind(("127.0.0.1", 0))?
        .local_addr()?
        .port())
}

/// One HTTP/1.1 request; returns the status code and the body.
fn request(port: u16, method: &str, path: &str, headers: &[&str]) -> Result<(u16, String)> {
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
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or("no status line")?;
    let body = text.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
    Ok((status, body.to_owned()))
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
        if matches!(request(port, "GET", "/", &[]), Ok((200, _))) {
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
        let (status, body) = request(port, method, path, headers)?;
        if status != want_status || !body.contains(want_body) {
            failures.push(format!(
                "{method} {path}: got {status} '{body}', want {want_status} '{want_body}'"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

#[test]
#[ignore = "needs worker-build and wrangler; mise run ci runs it"]
fn worker_serves_assets_and_api_fails_closed_without_access() -> Result<()> {
    // 1. Without ACCESS_TEAM / ACCESS_AUD, every /api/* route fails closed 503.
    {
        let (_server, port) = start("unconfigured", &[])?;
        check_cases(
            port,
            &[
                ("GET", "/", &[], 200, "pane e2e"),
                ("GET", "/data/snapshot.json", &[], 200, "\"e2e\":true"),
                ("GET", "/version.json", &[], 200, "pane/cloudflare"),
                (
                    "GET",
                    "/projects/pane",
                    &["Sec-Fetch-Mode: navigate"],
                    200,
                    "pane e2e",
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
        )?;
    }

    // 2. With ACCESS_TEAM / ACCESS_AUD set, missing or invalid assertions fail closed 401.
    {
        let (_server, port2) = start(
            "configured",
            &[("ACCESS_TEAM", "example"), ("ACCESS_AUD", "test-aud")],
        )?;
        check_cases(
            port2,
            &[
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
                    "GET",
                    "/api/nope",
                    &[],
                    401,
                    "missing Cloudflare Access JWT",
                ),
            ],
        )?;
    }

    Ok(())
}
