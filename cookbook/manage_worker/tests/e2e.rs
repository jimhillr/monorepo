//! End-to-end check of the management app's Worker with real RS256 tokens:
//! builds it with worker-build, serves it with `wrangler dev` over a
//! stand-in assets folder, points it at a stand-in Auth0 tenant (a JWKS
//! served from this test, with a key made by `openssl`), and checks that
//! only a curator's correctly signed token gets past `/api/me`.
//!
//! Ignored by plain `cargo test` because it needs worker-build, wrangler and
//! openssl; `mise run ci` runs it with `cargo test --test e2e -- --ignored`
//! (standards/tasks/cloudflare-worker-assets.toml).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::json;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const AUDIENCE: &str = "https://manage.e2e.example/api";
const PERMISSION: &str = "manage:cookbook";
const COOKBOOK: &str = "https://cookbook.e2e.example";

/// Stops `wrangler dev` and removes the temporary folder, even when a
/// check fails.
struct Server {
    child: Child,
    dir: PathBuf,
}

impl Server {
    fn log(&self) -> String {
        std::fs::read_to_string(self.dir.join("wrangler.log")).unwrap_or_default()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // SIGTERM first, so wrangler stops the workerd processes it started.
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
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn free_port() -> Result<u16> {
    Ok(TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port())
}

/// One HTTP/1.1 request; returns the status code and the body.
fn request(port: u16, method: &str, path: &str, headers: &[String]) -> Result<(u16, String)> {
    let (status, _, body) = exchange(port, method, path, headers)?;
    Ok((status, body))
}

/// One HTTP/1.1 request; returns the status code, the response's head in
/// lower case, and the body.
fn exchange(
    port: u16,
    method: &str,
    path: &str,
    headers: &[String],
) -> Result<(u16, String, String)> {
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
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    Ok((status, head.to_lowercase(), body.to_owned()))
}

fn openssl(args: &[&str], dir: &Path) -> Result<Vec<u8>> {
    let out = Command::new("openssl")
        .args(args)
        .current_dir(dir)
        .output()?;
    if !out.status.success() {
        return Err(format!("openssl {args:?}: {}", String::from_utf8_lossy(&out.stderr)).into());
    }
    Ok(out.stdout)
}

/// A new RSA key in `dir/<name>.pem`, and its public JWK with ID `kid`.
fn make_key(dir: &Path, name: &str, kid: &str) -> Result<serde_json::Value> {
    let pem = format!("{name}.pem");
    openssl(&["genrsa", "-out", &pem, "2048"], dir)?;
    let modulus = String::from_utf8(openssl(&["rsa", "-in", &pem, "-noout", "-modulus"], dir)?)?;
    let hex = modulus.trim().trim_start_matches("Modulus=");
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16))
        .collect::<std::result::Result<Vec<u8>, _>>()?;
    Ok(json!({
        "kid": kid, "kty": "RSA", "alg": "RS256", "use": "sig",
        "n": URL_SAFE_NO_PAD.encode(bytes), "e": "AQAB",
    }))
}

/// A JWT with `claims`, signed RS256 by the key in `dir/<name>.pem`.
fn sign(dir: &Path, name: &str, kid: &str, claims: &serde_json::Value) -> Result<String> {
    let header = json!({"alg": "RS256", "typ": "JWT", "kid": kid});
    let input = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(header.to_string()),
        URL_SAFE_NO_PAD.encode(claims.to_string())
    );
    let file = dir.join("input");
    std::fs::write(&file, &input)?;
    let signature = openssl(
        &["dgst", "-sha256", "-sign", &format!("{name}.pem"), "input"],
        dir,
    )?;
    Ok(format!("{input}.{}", URL_SAFE_NO_PAD.encode(signature)))
}

/// The stand-in tenant, as its thread and the test both see it.
#[derive(Default)]
struct Tenant {
    /// How often it was asked for its keys.
    asked: AtomicUsize,
    /// While set, it takes a request and never answers.
    stalled: AtomicBool,
}

/// Serves `jwks` at every path on `port`, as the stand-in tenant.
fn serve_jwks(listener: TcpListener, jwks: String) -> Arc<Tenant> {
    let shared = Arc::new(Tenant::default());
    let tenant = Arc::clone(&shared);
    std::thread::spawn(move || {
        let mut unanswered = Vec::new();
        for stream in listener.incoming().flatten() {
            tenant.asked.fetch_add(1, Ordering::SeqCst);
            if tenant.stalled.load(Ordering::SeqCst) {
                unanswered.push(stream);
                continue;
            }
            let mut stream = stream;
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{jwks}",
                jwks.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    shared
}

/// A tenant that doesn't answer costs a new Worker one short wait, not one
/// per request (PERF-401, PERF-402), and it recovers by itself.
fn stalled_tenant_failures(port: u16, auth: &[String], tenant: &Tenant) -> Result<Vec<String>> {
    let mut failures = Vec::new();
    tenant.stalled.store(true, Ordering::SeqCst);
    for (name, limit) in [("first", 6), ("next", 2)] {
        let started = Instant::now();
        let (status, body) = request(port, "GET", "/api/me", auth)?;
        let took = started.elapsed();
        if status != 503 || took > Duration::from_secs(limit) {
            failures.push(format!(
                "stalled, {name}: got {status} '{body}' in {took:?}"
            ));
        }
    }
    let asked = tenant.asked.load(Ordering::SeqCst);
    if asked != 1 {
        failures.push(format!("stalled: {asked} key fetches, want 1"));
    }
    tenant.stalled.store(false, Ordering::SeqCst);
    std::thread::sleep(Duration::from_secs(6));
    Ok(failures)
}

/// Tokens that don't pass never make the Worker ask the tenant for its keys
/// more than once a minute (PERF-107, PERF-402).
fn key_fetch_failures(
    port: u16,
    dir: &Path,
    claims: &serde_json::Value,
    tenant: &Tenant,
) -> Result<Vec<String>> {
    let before = tenant.asked.load(Ordering::SeqCst);
    let started = Instant::now();
    let mut failures = Vec::new();
    for i in 0..20 {
        let token = sign(dir, "forger", &format!("made-up-{i}"), claims)?;
        let auth = vec![format!("Authorization: Bearer {token}")];
        let (status, body) = request(port, "GET", "/api/me", &auth)?;
        if status != 401 {
            failures.push(format!("made-up key {i}: got {status} '{body}'"));
        }
    }
    let fetches = tenant.asked.load(Ordering::SeqCst) - before;
    let allowed = 1 + usize::try_from(started.elapsed().as_secs() / 60)?;
    if fetches > allowed {
        failures.push(format!("{fetches} key fetches, want at most {allowed}"));
    }
    Ok(failures)
}

fn start(port: u16, dir: PathBuf, issuer: &str) -> Result<Server> {
    let assets = dir.join("assets");
    std::fs::create_dir_all(&assets)?;
    std::fs::write(
        assets.join("index.html"),
        "<!doctype html><title>manage e2e</title>",
    )?;

    let built = Command::new("worker-build").arg("--release").status()?;
    if !built.success() {
        return Err("worker-build failed".into());
    }
    let out = std::fs::File::create(dir.join("wrangler.log"))?;
    let child = Command::new("wrangler")
        .args(["dev", "--ip", "127.0.0.1", "--port", &port.to_string()])
        .arg("--assets")
        .arg(&assets)
        .args(["--var", &format!("AUTH0_ISSUER:{issuer}")])
        .args(["--var", &format!("AUTH0_AUDIENCE:{AUDIENCE}")])
        .args(["--var", &format!("COOKBOOK_ORIGINS:{COOKBOOK}")])
        .stdin(Stdio::null())
        .stdout(out.try_clone()?)
        .stderr(out)
        .spawn()?;
    let server = Server { child, dir };
    let deadline = Instant::now() + Duration::from_secs(90);
    while Instant::now() < deadline {
        if matches!(request(port, "GET", "/api/health", &[]), Ok((200, _))) {
            return Ok(server);
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err(format!(
        "wrangler dev did not start within 90 seconds; its log:\n{}",
        server.log()
    )
    .into())
}

/// Cookbook's pages may call the API from their own origin; no other site's
/// may, whatever token it holds.
fn cross_origin_failures(port: u16, token: &str) -> Result<Vec<String>> {
    let allow = format!("access-control-allow-origin: {COOKBOOK}");
    let auth = format!("Authorization: Bearer {token}");
    let from = |origin: &str| format!("Origin: {origin}");
    let cases = [
        ("OPTIONS", vec![from(COOKBOOK)], 204, true),
        ("GET", vec![from(COOKBOOK), auth.clone()], 200, true),
        // A refusal is readable too, so the page can say sign in again.
        ("GET", vec![from(COOKBOOK)], 401, true),
        ("OPTIONS", vec![from("https://evil.example")], 403, false),
        ("GET", vec![from("https://evil.example"), auth], 403, false),
    ];
    let mut failures = Vec::new();
    for (method, headers, want, want_cors) in cases {
        let (status, head, _) = exchange(port, method, "/api/me", &headers)?;
        if status != want || head.contains(&allow) != want_cors {
            failures.push(format!("{method} {}: got {status}\n{head}", headers[0]));
        }
    }
    Ok(failures)
}

#[test]
#[ignore = "needs worker-build, wrangler and openssl; mise run ci runs it"]
fn only_a_curators_signed_token_gets_in() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("cookbook-manage-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;

    let tenant = make_key(&dir, "tenant", "k1")?;
    // Signed by a key the tenant doesn't publish, under a published key ID.
    make_key(&dir, "forger", "k1")?;
    let jwks_listener = TcpListener::bind(("127.0.0.1", 0))?;
    let issuer = format!("http://127.0.0.1:{}/", jwks_listener.local_addr()?.port());
    let stand_in = serve_jwks(jwks_listener, json!({ "keys": [tenant] }).to_string());

    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let claims = |permissions: &[&str], aud: &str, exp: u64| {
        json!({
            "iss": issuer, "sub": "auth0|curator", "aud": [aud],
            "iat": now, "exp": exp, "permissions": permissions,
        })
    };
    let curator = claims(&[PERMISSION], AUDIENCE, now + 3600);
    let bearer = |token: String| vec![format!("Authorization: Bearer {token}")];

    let port = free_port()?;
    let server = start(port, dir.clone(), &issuer)?;

    let cases: Vec<(&str, Vec<String>, u16, &str)> = vec![
        ("no token", vec![], 401, "sign in first"),
        (
            "curator",
            bearer(sign(&dir, "tenant", "k1", &curator)?),
            200,
            "\"sub\":\"auth0|curator\"",
        ),
        (
            "no permission",
            bearer(sign(
                &dir,
                "tenant",
                "k1",
                &claims(&["read:cookbook"], AUDIENCE, now + 3600),
            )?),
            403,
            "only the cookbook curators",
        ),
        (
            "another API",
            bearer(sign(
                &dir,
                "tenant",
                "k1",
                &claims(&[PERMISSION], "https://other/api", now + 3600),
            )?),
            401,
            "another API",
        ),
        (
            "expired",
            bearer(sign(
                &dir,
                "tenant",
                "k1",
                &claims(&[PERMISSION], AUDIENCE, now - 3600),
            )?),
            401,
            "expired",
        ),
        (
            "forged",
            bearer(sign(&dir, "forger", "k1", &curator)?),
            401,
            "signature is wrong",
        ),
        (
            "unknown key",
            bearer(sign(&dir, "tenant", "k2", &curator)?),
            401,
            "does not publish",
        ),
    ];
    let mut failures = stalled_tenant_failures(
        port,
        &bearer(sign(&dir, "tenant", "k1", &curator)?),
        &stand_in,
    )?;
    for (name, headers, want_status, want_body) in cases {
        let (status, body) = request(port, "GET", "/api/me", &headers)?;
        if status != want_status || !body.contains(want_body) {
            failures.push(format!(
                "{name}: got {status} '{body}', want {want_status} '{want_body}'"
            ));
        }
    }
    failures.extend(cross_origin_failures(
        port,
        &sign(&dir, "tenant", "k1", &curator)?,
    )?);
    failures.extend(key_fetch_failures(port, &dir, &curator, &stand_in)?);
    let (status, body) = request(port, "GET", "/", &[])?;
    if status != 200 || !body.contains("manage e2e") {
        failures.push(format!("assets: got {status} '{body}'"));
    }
    assert!(
        failures.is_empty(),
        "{}\n\nwrangler log:\n{}",
        failures.join("\n"),
        server.log()
    );
    Ok(())
}
