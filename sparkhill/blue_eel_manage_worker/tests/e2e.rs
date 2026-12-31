//! End-to-end check of Blue Eel's management app Worker with real RS256
//! tokens: builds it with worker-build, serves it with `wrangler dev` over a
//! stand-in assets folder, points it at a stand-in Auth0 tenant (a JWKS
//! served from this test, with a key made by `openssl`), gives it the
//! admin's relationship and, in a local D1 with `migrations/` applied, one
//! appointed expert, and checks that only correctly signed tokens get past
//! `/api/me`, each answered with the roles that account holds, and that
//! only the admin opens the Experts page, and that guardian accounts work
//! end to end with `GUARDIAN_SIGN_UP` on, including a guardian's data
//! rights: an export is a zip and a deleted learner's session stops at once.
//! `e2e/usage.rs` checks the counts of Blue Eel's use.
//! `e2e/personas.rs` runs the same Worker as each of Blue Eel's personas.
//!
//! Ignored by plain `cargo test` because it needs worker-build, wrangler and
//! openssl; `mise run ci` runs it with `cargo test --test e2e -- --ignored`
//! (standards/tasks/cloudflare-worker-assets.toml).

use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::json;

#[path = "e2e/personas.rs"]
mod personas;
#[path = "e2e/usage.rs"]
mod usage;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const AUDIENCE: &str = "https://manage.e2e.example/api";
/// The admin, as `chores authz open` prints the sealed grant.
const RELATIONSHIPS: &str = "blue_eel:main#admin@user:auth0|owner";

/// One domain expert the admin appointed, as the Experts page stores them.
const EXPERT: &str = "INSERT INTO blue_eel_appointments \
    (sub, relation, email, appointed_by, appointed_at) \
    VALUES ('auth0|expert', 'domain_expert', 'ana@example.com', 'auth0|owner', 1797033600)";

/// An adult who deleted their account and can still keep it, as
/// `src/closing.rs` records them (times in milliseconds).
const CLOSED: &str = "INSERT INTO product_db_deletions \
    (id, owner, owner_hash, requested_at, erase_at) \
    VALUES ('closed-1', 'auth0|leaver', 'x', 1797033600000, 4102444800000)";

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
    send(port, method, path, headers, "")
}

/// One HTTP/1.1 request with `body`; returns the status code and the body.
fn send(
    port: u16,
    method: &str,
    path: &str,
    headers: &[String],
    body: &str,
) -> Result<(u16, String)> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
    for h in headers {
        head.push_str(h);
        head.push_str("\r\n");
    }
    let _ = write!(head, "Content-Length: {}\r\n\r\n", body.len());
    head.push_str(body);
    stream.write_all(head.as_bytes())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or("no status line")?;
    let body = text.split_once("\r\n\r\n").map_or("", |(_, b)| b);
    Ok((status, body.to_owned()))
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

/// Serves `jwks` at every path on `port`, as the stand-in tenant.
fn serve_jwks(listener: TcpListener, jwks: String) {
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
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
}

/// Held while `worker-build` runs: two builds writing `build/` at once
/// could leave it half written.
static BUILD: Mutex<()> = Mutex::new(());

/// Builds the Worker and serves it on `port` with `relationships`, trusting
/// the stand-in tenant at `issuer`.
fn start(port: u16, dir: PathBuf, issuer: &str, relationships: &str) -> Result<Server> {
    let assets = dir.join("assets");
    std::fs::create_dir_all(&assets)?;
    std::fs::write(
        assets.join("index.html"),
        "<!doctype html><title>manage e2e</title>",
    )?;
    // The admin's relationship, as the deploy sets the secret from the
    // sealed grant, which makes their row; an env file because the value holds colons.
    let env_file = dir.join("authz.env");
    std::fs::write(
        &env_file,
        format!("AUTHZ_RELATIONSHIPS=\"{relationships}\"\n"),
    )?;

    let built = {
        let _alone = BUILD.lock().unwrap_or_else(PoisonError::into_inner);
        Command::new("worker-build").arg("--release").status()?
    };
    if !built.success() {
        return Err("worker-build failed".into());
    }
    // A local D1 in the temporary folder, with the migrations the deploy
    // applies and the one appointed expert.
    let state = dir.join("state");
    for args in [
        vec!["d1", "migrations", "apply", "DB", "--local"],
        vec!["d1", "execute", "DB", "--local", "--command", EXPERT],
        vec!["d1", "execute", "DB", "--local", "--command", CLOSED],
    ] {
        let done = Command::new("wrangler")
            .args(&args)
            .arg("--persist-to")
            .arg(&state)
            .stdin(Stdio::null())
            .status()?;
        if !done.success() {
            return Err(format!("wrangler {} failed", args.join(" ")).into());
        }
    }
    let out = std::fs::File::create(dir.join("wrangler.log"))?;
    let child = Command::new("wrangler")
        .args(["dev", "--ip", "127.0.0.1", "--port", &port.to_string()])
        .arg("--persist-to")
        .arg(&state)
        .arg("--assets")
        .arg(&assets)
        .arg("--env-file")
        .arg(&env_file)
        .args(["--var", &format!("AUTH0_ISSUER:{issuer}")])
        .args(["--var", &format!("AUTH0_AUDIENCE:{AUDIENCE}")])
        // Blue Eel's learner routes, for the rate limit check.
        .args(["--var", "LEARNER_SHARING:on"])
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

/// Asking for access, the Experts page (the admin sees the appointed
/// expert and the request; the expert gets a 403 that names nobody) and
/// the static assets.
fn experts_page(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<()> {
    let bearer = |token: String| vec![format!("Authorization: Bearer {token}")];
    let admin = bearer(sign(dir, "tenant", "k1", owner)?);
    let mut expert = owner.clone();
    expert["sub"] = "auth0|expert".into();
    let expert = bearer(sign(dir, "tenant", "k1", &expert)?);
    // Someone not appointed asks: with no verified email nothing is
    // recorded; with the claim their request reaches the admin's page.
    let mut parent = owner.clone();
    parent["sub"] = "auth0|parent".into();
    let no_email = bearer(sign(dir, "tenant", "k1", &parent)?);
    parent[auth_sdk_token_check::EMAIL_CLAIM] = "pat@example.com".into();
    let with_email = bearer(sign(dir, "tenant", "k1", &parent)?);
    // The experts' pages are in Blue Eel (standards decision 0044): its
    // origin is answered, any other site's browser refused.
    let from = |origin: &str, mut headers: Vec<String>| {
        headers.push(format!("Origin: {origin}"));
        headers
    };
    let blue_eel = "https://blue-eel.jimhillr.com";
    let from_blue_eel = from(blue_eel, admin.clone());
    let from_elsewhere = from("https://elsewhere.example", admin.clone());
    let preflight = from(blue_eel, Vec::new());
    // Asking to join takes a short note (sparkhill decision 0008 item 7).
    let ask = r#"{"action":"ask","note":"I teach reading.","name":"Pat, teacher"}"#;
    for (name, headers, want_status, want_body) in [
        ("ask, no email", &no_email, 400, "ask the admin directly"),
        (
            "ask, verified email",
            &with_email,
            200,
            r#""state":"waiting""#,
        ),
    ] {
        let (status, body) = send(port, "POST", "/api/access/request", headers, ask)?;
        if status != want_status || !body.contains(want_body) {
            failures.push(format!(
                "{name}: got {status} '{body}', want {want_status} '{want_body}'"
            ));
        }
    }
    for (name, method, path, headers, want_status, want_body) in [
        (
            "me, from Blue Eel",
            "GET",
            "/api/me",
            from_blue_eel,
            200,
            "\"roles\":[\"admin\"]",
        ),
        (
            "me, from another site",
            "GET",
            "/api/me",
            from_elsewhere,
            403,
            "only Blue Eel",
        ),
        (
            "feedback, preflight",
            "OPTIONS",
            "/api/notes",
            preflight,
            204,
            "",
        ),
        (
            "experts page, admin",
            "GET",
            "/api/access",
            admin.clone(),
            200,
            r#""sub":"auth0|expert","relation":"domain_expert""#,
        ),
        (
            "experts page, request and its note",
            "GET",
            "/api/access",
            admin.clone(),
            200,
            r#""note":"I teach reading.""#,
        ),
        (
            "experts page, request and its name",
            "GET",
            "/api/access",
            admin.clone(),
            200,
            r#""name":"Pat, teacher""#,
        ),
        (
            "experts page, expert",
            "GET",
            "/api/access",
            expert.clone(),
            403,
            "error",
        ),
    ] {
        let (status, body) = request(port, method, path, &headers)?;
        if status != want_status
            || !body.contains(want_body)
            // Her row still has an email an earlier version kept: nobody sees it.
            || body.contains("ana@")
        {
            failures.push(format!(
                "{name}: got {status} '{body}', want {want_status} '{want_body}'"
            ));
        }
    }
    // Show current email: only for the admin, and there is no account
    // service here, so it says to try again rather than show the kept one.
    let who = r#"{"sub":"auth0|expert"}"#;
    for (name, headers, want) in [("admin", &admin, 503), ("expert", &expert, 403)] {
        let (status, body) = send(port, "POST", "/api/access/email", headers, who)?;
        if status != want || body.contains('@') {
            failures.push(format!(
                "current email, {name}: got {status} '{body}', want {want}"
            ));
        }
    }
    let (status, body) = request(port, "GET", "/", &[])?;
    if status != 200 || !body.contains("manage e2e") {
        failures.push(format!("assets: got {status} '{body}'"));
    }
    Ok(())
}

/// The experts' notes, through `product_db` on the local D1: an expert
/// leaves one, the admin reads it, and someone not appointed can do
/// neither.
fn feedback(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<()> {
    let bearer = |token: String| vec![format!("Authorization: Bearer {token}")];
    let admin = bearer(sign(dir, "tenant", "k1", owner)?);
    let mut expert = owner.clone();
    expert["sub"] = "auth0|expert".into();
    let expert = bearer(sign(dir, "tenant", "k1", &expert)?);
    let mut parent = owner.clone();
    parent["sub"] = "auth0|parent".into();
    let parent = bearer(sign(dir, "tenant", "k1", &parent)?);
    let note = r#"{"action":"add","version":"v2","letter":"g","tags":["shape"],"text":"The tail is too short.","name":"Ana"}"#;
    // The expert agreement comes before anything an expert writes.
    let agreement = blue_eel_manage_worker::agreements::ExpertAgreement::committed()?.version;
    let agree = format!(r#"{{"action":"agree","version":{agreement}}}"#);
    for (what, path, body, want) in [
        ("note before the agreement", "/api/notes", note, 403),
        ("the agreement", "/api/access/request", agree.as_str(), 200),
    ] {
        let (status, got) = send(port, "POST", path, &expert, body)?;
        if status != want {
            failures.push(format!("{what}: got {status} '{got}', want {want}"));
        }
    }
    for (name, method, headers, body, want_status, want_body) in [
        (
            "note, expert",
            "POST",
            expert,
            note,
            200,
            "The tail is too short.",
        ),
        (
            "notes, admin",
            "GET",
            admin.clone(),
            "",
            200,
            r#""may_set_state":true"#,
        ),
        (
            "notes, admin sees it",
            "GET",
            admin,
            "",
            200,
            r#""author":"Ana""#,
        ),
        (
            "note, not appointed",
            "POST",
            parent.clone(),
            note,
            403,
            "only Blue Eel's admin",
        ),
        (
            "notes, not appointed",
            "GET",
            parent,
            "",
            403,
            "only Blue Eel's admin",
        ),
    ] {
        let (status, got) = send(port, method, "/api/notes", &headers, body)?;
        if status != want_status
            || !got.contains(want_body)
            || (status == 403 && got.contains("tail"))
        {
            failures.push(format!(
                "{name}: got {status} '{got}', want {want_status} '{want_body}'"
            ));
        }
    }
    Ok(())
}

/// Records a failure unless `got` has the status `want`; gives back the
/// body as JSON.
fn expect(
    failures: &mut Vec<String>,
    name: &str,
    got: (u16, serde_json::Value),
    want: u16,
) -> serde_json::Value {
    if got.0 != want {
        failures.push(format!(
            "guardian {name}: got {} '{}', want {want}",
            got.0, got.1
        ));
    }
    got.1
}

/// The headers of a guardian's call from the United States: `sub`'s token,
/// with the verified email claim when `email` is given.
fn adult(
    dir: &Path,
    owner: &serde_json::Value,
    sub: &str,
    email: Option<&str>,
) -> Result<Vec<String>> {
    let mut claims = owner.clone();
    claims["sub"] = sub.into();
    if let Some(email) = email {
        claims[auth_sdk_token_check::EMAIL_CLAIM] = email.into();
    }
    Ok(vec![
        format!(
            "Authorization: Bearer {}",
            sign(dir, "tenant", "k1", &claims)?
        ),
        "CF-IPCountry: US".to_owned(),
    ])
}

/// One `POST /api/guardian`; the body as JSON.
fn guardian_post(port: u16, headers: &[String], body: &str) -> Result<(u16, serde_json::Value)> {
    let (status, text) = send(port, "POST", "/api/guardian", headers, body)?;
    Ok((
        status,
        serde_json::from_str(&text).unwrap_or(json!({ "raw": text })),
    ))
}

/// Guardian accounts with `GUARDIAN_SIGN_UP` on (sparkhill decision 0006
/// phase 1), through `product_db` on the local D1 and the committed
/// `consent.toml` (the United States, level 0): an adult with no verified
/// email gets nothing; a guardian answers the adult question, adds a
/// learner and invites a second guardian, who accepts. Gives back the
/// accepted call's body, for [`wrong_codes`].
fn guardians(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<String> {
    let pat = adult(dir, owner, "auth0|pat", Some("pat@example.com"))?;
    let sam = adult(dir, owner, "auth0|sam", Some("sam@example.com"))?;
    let unverified = adult(dir, owner, "auth0|kim", None)?;
    let (status, page) = request(port, "GET", "/api/guardian", &pat)?;
    let page: serde_json::Value = serde_json::from_str(&page).unwrap_or_default();
    if status != 200 || page["open"] != json!(true) {
        failures.push(format!(
            "guardian page: got {status} '{page}', want 200 and open"
        ));
    }
    let confirm = confirm_body(page["notice"].as_u64().unwrap_or(0));
    expect(
        failures,
        "unverified email",
        guardian_post(port, &unverified, &confirm)?,
        403,
    );
    for (name, headers) in [("pat", &pat), ("sam", &sam)] {
        let page = expect(
            failures,
            &format!("{name} confirms"),
            guardian_post(port, headers, &confirm)?,
            200,
        );
        if page["adult"]["guardian"] != json!(true) {
            failures.push(format!(
                "guardian {name} confirms: not a guardian in '{page}'"
            ));
        }
    }
    let page = expect(
        failures,
        "pat adds a learner",
        guardian_post(
            port,
            &pat,
            r#"{"action":"add_learner","nickname":"Robin","avatar":"otter"}"#,
        )?,
        200,
    );
    let learner = page["learners"][0]["id"].as_str().unwrap_or_default();
    let page = expect(
        failures,
        "pat invites",
        guardian_post(
            port,
            &pat,
            &format!(r#"{{"action":"invite_guardian","learner":"{learner}"}}"#),
        )?,
        200,
    );
    let code = page["code"]["code"].as_str().unwrap_or_default();
    // Blue Eel's /join page asks what the code opens, with no token
    // (sparkhill decision 0008 item 8): the kind only, never a name.
    let look = format!(r#"{{"code":"{code}"}}"#);
    let (status, body) = send(port, "POST", "/api/join", &[], &look)?;
    if status != 200 || !body.contains(r#""kind":"second_guardian""#) || body.contains("Robin") {
        failures.push(format!("join before sign-in: got {status} '{body}'"));
    }
    let accept = format!(r#"{{"action":"accept_invite","code":"{code}"}}"#);
    let page = expect(
        failures,
        "sam accepts",
        guardian_post(port, &sam, &accept)?,
        200,
    );
    if page["learners"][0]["guardians"] != json!(2) {
        failures.push(format!(
            "guardian sam accepts: want Robin with 2 guardians, got '{page}'"
        ));
    }
    // A used code opens nothing.
    let (status, body) = send(port, "POST", "/api/join", &[], &look)?;
    if status != 404 {
        failures.push(format!(
            "join with a used code: got {status} '{body}', want 404"
        ));
    }
    data_rights(port, dir, owner, failures)?;
    closed_account(port, dir, owner, failures)?;
    Ok(accept)
}

/// A guardian's data rights (sparkhill decision 0006 item 7, rights phase
/// 2) on the local D1: an export is a zip, and a deleted learner's
/// running session stops at once, for both of their guardians.
fn data_rights(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<()> {
    let pat = adult(dir, owner, "auth0|pat", Some("pat@example.com"))?;
    let page = expect(
        failures,
        "pat adds kit",
        guardian_post(
            port,
            &pat,
            r#"{"action":"add_learner","nickname":"Kit","avatar":"fox"}"#,
        )?,
        200,
    );
    let kit = page["learners"]
        .as_array()
        .and_then(|l| l.iter().find(|l| l["nickname"] == json!("Kit")))
        .and_then(|l| l["id"].as_str())
        .unwrap_or_default()
        .to_owned();
    let export = expect(
        failures,
        "pat exports kit",
        guardian_post(
            port,
            &pat,
            &format!(r#"{{"action":"export","learner":"{kit}"}}"#),
        )?,
        200,
    );
    let zip = export["zip_base64"].as_str().unwrap_or_default();
    // "PK\x03\x04" in base64.
    if !zip.starts_with("UEsDB") {
        failures.push(format!("guardian export: not a zip: '{export}'"));
    }
    // Everything about themself (PRIV-205), for an adult who confirmed no
    // role too, as an expert may.
    let newcomer = adult(dir, owner, "auth0|newcomer", Some("new@example.com"))?;
    for (who, token) in [("pat", &pat), ("a newcomer", &newcomer)] {
        let name = format!("{who} exports everything");
        let answer = guardian_post(port, token, r#"{"action":"export"}"#)?;
        let copy = expect(failures, &name, answer, 200);
        let zip = copy["zip_base64"].as_str().unwrap_or_default();
        if !zip.starts_with("UEsDB") {
            failures.push(format!("{name}: not a zip: '{copy}'"));
        }
    }
    let session = |body: String| -> Result<(u16, String)> {
        send(port, "POST", "/api/learner/session", &pat, &body)
    };
    let start = format!(r#"{{"action":"start","learner":"{kit}","minutes":15}}"#);
    let check = format!(r#"{{"action":"check","learner":"{kit}"}}"#);
    for (name, body, want) in [("start", &start, 200), ("check", &check, 200)] {
        let (status, text) = session(body.clone())?;
        if status != want {
            failures.push(format!("kit's session {name}: got {status} '{text}'"));
        }
    }
    expect(
        failures,
        "pat deletes kit",
        guardian_post(
            port,
            &pat,
            &format!(r#"{{"action":"delete_learner","learner":"{kit}"}}"#),
        )?,
        200,
    );
    let (status, text) = session(check)?;
    if status != 404 {
        failures.push(format!(
            "kit's session after the delete: got {status} '{text}', want 404"
        ));
    }
    let (status, text) = session(start)?;
    if status != 404 {
        failures.push(format!(
            "a new session for kit after the delete: got {status} '{text}', want 404"
        ));
    }
    Ok(())
}

/// The adult question's answer for a guardian born in 1980.
fn confirm_body(notice: u64) -> String {
    format!(r#"{{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":{notice}}}"#)
}

/// An adult typing wrong invite codes is stopped after 5 in an hour,
/// whatever the sixth is (threat SPK-T11).
fn wrong_codes(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    accept: &str,
    failures: &mut Vec<String>,
) -> Result<()> {
    let lee = adult(dir, owner, "auth0|lee", Some("lee@example.com"))?;
    let (_, page) = request(port, "GET", "/api/guardian", &lee)?;
    let page: serde_json::Value = serde_json::from_str(&page).unwrap_or_default();
    let confirm = confirm_body(page["notice"].as_u64().unwrap_or(0));
    expect(
        failures,
        "lee confirms",
        guardian_post(port, &lee, &confirm)?,
        200,
    );
    let wrong = r#"{"action":"accept_invite","code":"AAAAA-AAAAA"}"#;
    for n in 1..=5 {
        expect(
            failures,
            &format!("lee's wrong code {n}"),
            guardian_post(port, &lee, wrong)?,
            404,
        );
    }
    let page = expect(
        failures,
        "lee's sixth code",
        guardian_post(port, &lee, accept)?,
        429,
    );
    if !page.to_string().contains("wait an hour") {
        failures.push(format!(
            "guardian lee's sixth code: want 'wait an hour', got '{page}'"
        ));
    }
    Ok(())
}

/// Decision 0005's device-keyed routes are gone (retired 2026-12-22,
/// sparkhill decision 0006 items 4 and 5): a device key gets a 404, even
/// with sharing on.
fn no_device_sharing(port: u16, failures: &mut Vec<String>) -> Result<()> {
    let device = vec![
        format!("Authorization: Learner {}", "01".repeat(32)),
        "Origin: https://blue-eel.jimhillr.com".to_owned(),
    ];
    for (method, path) in [
        ("GET", "/api/learner/grants"),
        ("POST", "/api/learner/tracings"),
        ("GET", "/api/learners"),
    ] {
        let (status, _) = request(port, method, path, &device)?;
        if status != 404 {
            failures.push(format!("{method} {path}: want 404, got {status}"));
        }
    }
    Ok(())
}

/// An adult who deleted their account (`CLOSED`, src/closing.rs) opens
/// nothing, and only the account service's binding may say one changed.
fn closed_account(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<()> {
    let leaver = adult(dir, owner, "auth0|leaver", Some("leaver@example.com"))?;
    for path in ["/api/me", "/api/guardian"] {
        let (status, body) = request(port, "GET", path, &leaver)?;
        if status != 403 || !body.contains("deleted") {
            failures.push(format!(
                "{path} of a deleted account: got {status} '{body}', want 403"
            ));
        }
    }
    let (changed, _) = send(
        port,
        "POST",
        "/api/account/deletion/changed",
        &[],
        r#"{"sub":"auth0|leaver"}"#,
    )?;
    if changed != 404 {
        failures.push(format!(
            "account changed, from outside: got {changed}, want 404"
        ));
    }
    Ok(())
}

/// The status paths (deploy decision 0002) answer from the Worker, not the
/// app's page, and every answer carries the security headers.
fn status(port: u16, failures: &mut Vec<String>) -> Result<()> {
    for (path, want_status, want_body) in [
        ("/livez", 200, "live"),
        ("/readyz", 200, "live"),
        ("/startupz", 200, "live"),
        ("/healthz", 200, r#""status":"live""#),
        // wrangler dev gets no DEPLOY_* vars.
        ("/infoz", 404, "no build facts"),
    ] {
        let (status, body) = request(port, "GET", path, &[])?;
        if status != want_status || !body.contains(want_body) || body.contains("<title>") {
            failures.push(format!(
                "{path}: got {status} '{body}', want {want_status} '{want_body}'"
            ));
        }
    }
    // It never says what it checks (standards/docs/security.md, rule 12).
    let (_, verbose) = request(port, "GET", "/readyz?verbose", &[])?;
    if verbose.trim() != "live" {
        failures.push(format!("/readyz?verbose: got '{verbose}', want 'live'"));
    }
    let raw = raw_answer(port, "/api/me")?.to_ascii_lowercase();
    for header in [
        "content-security-policy: default-src 'none'; frame-ancestors 'none'",
        "x-content-type-options: nosniff",
        "strict-transport-security:",
    ] {
        if !raw.contains(header) {
            failures.push(format!("/api/me: no '{header}' in\n{raw}"));
        }
    }
    Ok(())
}

/// Whether anyone is kept waiting (src/waiting.rs): refused until the
/// hourly run has counted, then two yes-or-no answers, with no sign-in.
fn waiting(port: u16, failures: &mut Vec<String>) -> Result<()> {
    let path = "/api/experts/summary";
    let (before, _) = request(port, "GET", path, &[])?;
    let hourly = "/cdn-cgi/handler/scheduled?cron=7+*+*+*+*";
    let (ran, _) = request(port, "GET", hourly, &[])?;
    let (after, body) = request(port, "GET", path, &[])?;
    let says = [
        "counted_on",
        "question_unanswered_over_14_days",
        "admin_reply_waited_over_7_days",
    ];
    if (before, ran, after) != (503, 200, 200) || !says.iter().all(|s| body.contains(s)) {
        failures.push(format!(
            "{path}: {before}, cron {ran}, then {after} '{body}'"
        ));
    }
    Ok(())
}

/// The retired device-sharing routes, then the flags.
fn no_device_sharing_and_flags(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<()> {
    no_device_sharing(port, failures)?;
    flags(port, dir, owner, failures)?;
    health(port, dir, owner, failures)
}

/// The runway bar's data (src/health.rs): any signed-in adult, and nobody
/// else. Without a deploy's report the Worker says it doesn't know.
fn health(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<()> {
    let parent = adult(dir, owner, "auth0|parent", None)?;
    for (name, headers, want, says) in [
        (
            "parent",
            &parent,
            200,
            r#"{"level":"unknown","mode":"normal"}"#,
        ),
        ("no token", &Vec::new(), 401, "error"),
    ] {
        let (status, body) = request(port, "GET", "/v1/health", headers)?;
        if status != want || !body.contains(says) {
            failures.push(format!(
                "/v1/health as {name}: got {status} '{body}', want {want} with {says}"
            ));
        }
    }
    Ok(())
}

/// Blue Eel's flags (`auth_sdk` decision 0007, src/flags.rs): only the
/// admin opens the Flags page, `/v1/flags` gives a signed-out caller
/// the defaults and is never kept by a shared cache, and the admin turning
/// `learner_sharing` on for an expert reaches only that expert.
fn flags(
    port: u16,
    dir: &Path,
    owner: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<()> {
    let admin = adult(dir, owner, "auth0|owner", None)?;
    let expert = adult(dir, owner, "auth0|expert", None)?;
    let parent = adult(dir, owner, "auth0|parent", None)?;
    for (name, headers, want) in [
        ("admin", &admin, 200),
        ("expert", &expert, 403),
        ("parent", &parent, 403),
        ("no token", &Vec::new(), 401),
    ] {
        let (status, body) = request(port, "GET", "/api/flags", headers)?;
        if status != want || (want == 200 && !body.contains("learner_sharing")) {
            failures.push(format!(
                "/api/flags as {name}: got {status} '{body}', want {want}"
            ));
        }
    }
    let off = r#"{"flags":{"learner_sharing":"off","runway_bar":"off","seasonal_touches":"off"},"persona":null}"#;
    let raw = raw_answer(port, "/v1/flags")?;
    if !raw.contains(off)
        || !raw
            .to_ascii_lowercase()
            .contains("cache-control: private, no-store")
    {
        failures.push(format!(
            "/v1/flags signed out: want the defaults, private, in\n{raw}"
        ));
    }
    let set = r#"{"action":"set_for","sub":"auth0|expert","flag":"learner_sharing","choice":"on","why":"trying sharing","ends_at":null}"#;
    let (status, body) = send(port, "POST", "/api/flags", &admin, set)?;
    if status != 200 {
        failures.push(format!(
            "admin sets the expert's flag: got {status} '{body}'"
        ));
    }
    for (name, headers, want) in [
        ("expert", &expert, r#""learner_sharing":"on""#),
        ("parent", &parent, r#""learner_sharing":"off""#),
    ] {
        let (status, body) = request(port, "GET", "/v1/flags", headers)?;
        if status != 200 || !body.contains(want) {
            failures.push(format!(
                "/v1/flags as {name}: got {status} '{body}', want {want}"
            ));
        }
    }
    Ok(())
}

/// The whole answer to `GET path`, headers included.
fn raw_answer(port: u16, path: &str) -> Result<String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let head = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    stream.write_all(head.as_bytes())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    Ok(String::from_utf8_lossy(&raw).into_owned())
}

#[test]
#[ignore = "needs worker-build, wrangler and openssl; mise run ci runs it"]
fn only_the_admins_and_experts_signed_tokens_get_in() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("blue-eel-manage-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let tenant = make_key(&dir, "tenant", "k1")?;
    // Signed by a key the tenant doesn't publish, under a published key ID.
    make_key(&dir, "forger", "k1")?;
    let jwks_listener = TcpListener::bind(("127.0.0.1", 0))?;
    let issuer = format!("http://127.0.0.1:{}/", jwks_listener.local_addr()?.port());
    serve_jwks(jwks_listener, json!({ "keys": [tenant] }).to_string());

    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    // Auth0 gives Blue Eel's tokens no permissions (sparkhill decision 0002).
    let claims = |sub: &str, aud: &str, exp: u64| json!({ "iss": issuer, "sub": sub, "aud": [aud], "iat": now, "exp": exp });
    let owner = claims("auth0|owner", AUDIENCE, now + 3600);
    let bearer = |token: String| vec![format!("Authorization: Bearer {token}")];

    let port = free_port()?;
    let server = start(port, dir.clone(), &issuer, RELATIONSHIPS)?;

    let cases: Vec<(&str, Vec<String>, u16, &str)> = vec![
        ("no token", vec![], 401, "sign in first"),
        (
            "admin",
            bearer(sign(&dir, "tenant", "k1", &owner)?),
            200,
            r#"became the first admin."}],"attention":{"access":{"open":0},"answers":{"open":0},"feedback":{"new":0},"notes":{"open":0},"support":{"open":0}},"expert_requests":0}"#,
        ),
        (
            "domain expert",
            bearer(sign(
                &dir,
                "tenant",
                "k1",
                &claims("auth0|expert", AUDIENCE, now + 3600),
            )?),
            200,
            r#""roles":["expert"],"sub":"auth0|expert""#,
        ),
        (
            "signed-in adult, not appointed",
            bearer(sign(
                &dir,
                "tenant",
                "k1",
                &claims("auth0|parent", AUDIENCE, now + 3600),
            )?),
            200,
            r#""roles":[],"sub":"auth0|parent""#,
        ),
        (
            "another API",
            bearer(sign(
                &dir,
                "tenant",
                "k1",
                &claims("auth0|owner", "https://other/api", now + 3600),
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
                &claims("auth0|owner", AUDIENCE, now - 3600),
            )?),
            401,
            "expired",
        ),
        (
            "forged",
            bearer(sign(&dir, "forger", "k1", &owner)?),
            401,
            "signature is wrong",
        ),
        (
            "unknown key",
            bearer(sign(&dir, "tenant", "k2", &owner)?),
            401,
            "does not publish",
        ),
    ];
    let mut failures = Vec::new();
    for (name, headers, want_status, want_body) in cases {
        // As the page asks before the app is there: the token is the body,
        // and it is refused for all the same reasons.
        let token = headers
            .iter()
            .find_map(|h| h.strip_prefix("Authorization: Bearer "))
            .unwrap_or_default();
        for (how, (status, body)) in [
            ("GET", request(port, "GET", "/api/me", &headers)?),
            ("POST", send(port, "POST", "/api/me", &[], token)?),
        ] {
            if status != want_status || !body.contains(want_body) {
                failures.push(format!(
                    "{name}, {how}: got {status} '{body}', want {want_status} '{want_body}'"
                ));
            }
        }
    }
    experts_page(port, &dir, &owner, &mut failures)?;
    feedback(port, &dir, &owner, &mut failures)?;
    let accept = guardians(port, &dir, &owner, &mut failures)?;
    wrong_codes(port, &dir, &owner, &accept, &mut failures)?;
    no_device_sharing_and_flags(port, &dir, &owner, &mut failures)?;
    status(port, &mut failures)?;
    let expert = claims("auth0|expert", AUDIENCE, now + 3600);
    usage::usage(
        port,
        &bearer(sign(&dir, "tenant", "k1", &owner)?),
        &bearer(sign(&dir, "tenant", "k1", &expert)?),
        &mut failures,
    )?;
    waiting(port, &mut failures)?;
    assert!(
        failures.is_empty(),
        "{}\n\nwrangler log:\n{}",
        failures.join("\n"),
        server.log()
    );
    Ok(())
}
