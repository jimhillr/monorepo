//! Counting use against the real `Usage` Durable Object (`src/usage.rs`,
//! sparkhill decision 0010, SPRK-039): what is posted, what is dropped, and
//! that only the admin reads the numbers.

use serde_json::json;

use super::{Result, request, send};

/// Posts `body` to `path` from Blue Eel's own origin; the status.
fn post(port: u16, path: &str, extra: &[&str], body: &serde_json::Value) -> Result<u16> {
    let mut headers = vec![
        "Origin: http://127.0.0.1".to_owned(),
        "Content-Type: application/json".to_owned(),
        "User-Agent: Mozilla/5.0 (X11; Linux x86_64) Firefox/140.0".to_owned(),
    ];
    headers.extend(extra.iter().map(|h| (*h).to_owned()));
    Ok(send(port, "POST", path, &headers, &body.to_string())?.0)
}

/// `admin` and `expert` are each caller's headers.
pub fn usage(
    port: u16,
    admin: &[String],
    expert: &[String],
    failures: &mut Vec<String>,
) -> Result<()> {
    let visit = |starts: bool| json!({ "starts": starts });
    let crash = json!({ "page": "sharing", "place": "src/grants.rs:88", "version": "0.1.0" });
    let worded = json!({ "page": "sharing", "place": "Robin's letter", "version": "0.1.0" });
    let posts = [
        ("a visit", "/api/visit", None, visit(true), 202),
        ("a reload", "/api/visit", None, visit(false), 202),
        (
            "no tracking",
            "/api/visit",
            Some("Sec-GPC: 1"),
            visit(true),
            202,
        ),
        ("a crash", "/api/crash", None, crash, 202),
        ("a crash with words", "/api/crash", None, worded, 400),
    ];
    for (name, path, extra, body, want) in posts {
        let extra: Vec<&str> = extra.into_iter().collect();
        let got = post(port, path, &extra, &body)?;
        if got != want {
            failures.push(format!("usage, {name}: got {got}, want {want}"));
        }
    }
    let elsewhere = ["Origin: https://elsewhere.example".to_owned()];
    let (status, _) = send(port, "POST", "/api/visit", &elsewhere, "{\"starts\":true}")?;
    if status != 403 {
        failures.push(format!("usage, another site: got {status}, want 403"));
    }

    for (name, headers, want) in [("no token", &[][..], 401), ("an expert", expert, 403)] {
        let (status, _) = request(port, "GET", "/api/usage", headers)?;
        if status != want {
            failures.push(format!("usage, {name} reads: got {status}, want {want}"));
        }
    }
    let (status, body) = request(port, "GET", "/api/usage", admin)?;
    // One visitor, one visit, one crash; adults aren't counted yet.
    for want in [
        r#""visitors":1,"visits":1"#,
        r#""place":"src/grants.rs:88""#,
        r#""adults":null"#,
    ] {
        if status != 200 || !body.contains(want) {
            failures.push(format!(
                "usage, the admin reads: {status} '{body}' lacks {want}"
            ));
        }
    }
    Ok(())
}
