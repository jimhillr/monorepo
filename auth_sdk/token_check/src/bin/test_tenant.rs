//! `test-tenant`: the stand-in Auth0 tenant for tests that aren't Rust,
//! such as an app's Playwright suite (decision 0007 item 8). Built only
//! with the `test-identities` feature, and never for wasm32.
//!
//! ```text
//! test-tenant serve   --dir <folder> [--port <port>]
//! test-tenant token   --dir <folder> --name <account> --audience <api> [--permission <p>]...
//! test-tenant persona --dir <folder> --app <url> [--api <url>] --audience <api> --admin <account> --persona <key>
//! ```
//!
//! `serve` prints `{"issuer": "..."}` on one line once the JWKS is up, then
//! serves until it is stopped. `token` prints a signed token. `persona`
//! runs [`as_persona`] against a `wrangler dev` and prints
//! `{"persona", "sub", "token", "headers", "flags"}` as one JSON line.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use auth_sdk_token_check::test_identities::{Account, App, Error, TestTenant, as_persona};
use serde_json::json;

const USAGE: &str = "usage: test-tenant serve --dir <folder> [--port <port>]
       test-tenant token --dir <folder> --name <account> --audience <api> [--permission <p>]...
       test-tenant persona --dir <folder> --app <url> [--api <url>] --audience <api> --admin <account> --persona <key>";

/// The `--flag value` pairs; `--permission` may repeat.
fn options(args: &[String]) -> Result<BTreeMap<String, Vec<String>>, Error> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let name = flag
            .strip_prefix("--")
            .ok_or_else(|| Error(format!("unexpected {flag:?}\n{USAGE}")))?;
        let value = it
            .next()
            .ok_or_else(|| Error(format!("--{name} needs a value\n{USAGE}")))?;
        out.entry(name.to_owned()).or_default().push(value.clone());
    }
    Ok(out)
}

fn one<'a>(options: &'a BTreeMap<String, Vec<String>>, name: &str) -> Result<&'a str, Error> {
    options
        .get(name)
        .and_then(|v| v.first())
        .map(String::as_str)
        .ok_or_else(|| Error(format!("--{name} is required\n{USAGE}")))
}

fn run(args: &[String]) -> Result<(), Error> {
    let (command, rest) = args.split_first().ok_or_else(|| Error(USAGE.to_owned()))?;
    let opts = options(rest)?;
    let dir = PathBuf::from(one(&opts, "dir")?);
    match command.as_str() {
        "serve" => {
            let port = match opts.get("port").and_then(|v| v.first()) {
                Some(p) => p
                    .parse()
                    .map_err(|_| Error(format!("--port {p:?} isn't a port")))?,
                None => 0,
            };
            let tenant = TestTenant::start(&dir, port)?;
            println!("{}", json!({ "issuer": tenant.issuer() }));
            std::io::stdout().flush()?;
            loop {
                std::thread::park();
            }
        }
        "token" => {
            let tenant = TestTenant::open(&dir)?;
            let mut account = Account::new(one(&opts, "name")?, one(&opts, "audience")?)?;
            for p in opts.get("permission").into_iter().flatten() {
                account = account.with_permission(p);
            }
            println!("{}", tenant.token(&account)?);
            Ok(())
        }
        "persona" => {
            let tenant = TestTenant::open(&dir)?;
            let audience = one(&opts, "audience")?;
            let base = one(&opts, "app")?.to_owned();
            let api = opts
                .get("api")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_else(|| base.clone());
            let app = App {
                base,
                api,
                audience: audience.to_owned(),
                admin: Account::new(one(&opts, "admin")?, audience)?,
            };
            let session = as_persona(&tenant, &app, one(&opts, "persona")?)?;
            let headers: BTreeMap<String, String> = session.headers().into_iter().collect();
            println!(
                "{}",
                json!({
                    "persona": session.persona,
                    "sub": session.account.sub(),
                    "token": session.token,
                    "headers": headers,
                    "flags": session.flags,
                })
            );
            Ok(())
        }
        other => Err(Error(format!("unknown command {other:?}\n{USAGE}"))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("test-tenant: {e}");
            ExitCode::FAILURE
        }
    }
}
