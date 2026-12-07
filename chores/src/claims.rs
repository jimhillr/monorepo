//! `chores claims`: stake a claim on a project through pane's claims API
//! (pane decision 0002), so parallel agents don't pick the same work. An
//! agent registers once per session, claims a project (and optionally the
//! issue file it is working), beats every 10 minutes, and releases or
//! leaves when done; a session that stops beating lapses after 30 minutes
//! and frees its claim. `chores next-task --claims` reads the live list.
//!
//! Pane sits behind Cloudflare Access, so calls carry an Access service
//! token (`CF-Access-Client-Id` and `CF-Access-Client-Secret`) from
//! `JIMHILLR_PANE_CLIENT_ID` and `JIMHILLR_PANE_CLIENT_SECRET`. They go to
//! curl in a config on stdin, never in argv. The holder id, the handle that
//! lets only this session beat or release its claim, is cached in
//! `~/.cache/jimhillr/claims-holder` (or `JIMHILLR_CLAIMS_HOLDER`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

const PANE: &str = "https://jimhillr-pane.jim-hill-r.workers.dev";

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Debug, clap::Subcommand)]
pub enum Action {
    /// Register this session as a holder and cache its id.
    Register {
        /// `agent` or `tool` (people claim in pane).
        #[arg(long, default_value = "agent")]
        kind: String,
        /// Who this is, such as `claude` or `gemini` and the thread's title.
        #[arg(long)]
        label: String,
        /// A link to the session or thread, so a person can find it.
        #[arg(long, default_value = "")]
        link: String,
    },
    /// Keep the lease alive (every 10 minutes; it lapses after 30).
    Heartbeat,
    /// Claim a project, and optionally one issue file in it.
    Claim {
        /// A repo path such as `cookbook`, `cahokia/web`, or `repo`.
        project: String,
        /// The issue file (path from the repo root) this session works.
        #[arg(long, default_value = "")]
        item: String,
        /// The project's cap on holders (default 2).
        #[arg(long, default_value_t = 0)]
        max_holders: i64,
    },
    /// Give up this session's claim but stay registered.
    Release,
    /// Give up the claim and the registration (at the end of a session).
    Leave,
    /// Show every live holder and its claim.
    List {
        #[arg(long)]
        json: bool,
    },
}

/// What `next-task` leaves out because of live claims.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Filters {
    /// One project per holder with a claim, for the product balance.
    pub working: Vec<String>,
    /// Issue files another holder claimed.
    pub skip: Vec<String>,
    /// Projects at the default cap.
    pub exclude: Vec<String>,
}

/// Fold a `list` answer into next-task's filters. A project with
/// `cap` or more holders is excluded.
pub fn filters(list: &Value, cap: usize) -> Filters {
    let mut f = Filters::default();
    let mut per_project: BTreeMap<String, usize> = BTreeMap::new();
    for h in list["holders"].as_array().into_iter().flatten() {
        let Some(project) = h["project"].as_str().filter(|p| !p.is_empty()) else {
            continue;
        };
        f.working.push(project.to_string());
        *per_project.entry(project.to_string()).or_default() += 1;
        if let Some(item) = h["item"].as_str().filter(|i| !i.is_empty()) {
            f.skip.push(item.to_string());
        }
    }
    f.exclude = per_project
        .into_iter()
        .filter(|(_, n)| *n >= cap)
        .map(|(p, _)| p)
        .collect();
    f
}

/// The live list's filters, for `next-task --claims`.
pub fn live_filters() -> Result<Filters> {
    Ok(filters(&call("list", &json!({}))?, 2))
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The curl config for one op, sent on stdin so the token stays off argv.
pub fn curl_config(base: &str, op: &str, id: &str, secret: &str, body: &str) -> String {
    let mut c = String::new();
    let _ = writeln!(c, "url = {}", quote(&format!("{base}/api/claims/{op}")));
    c.push_str("request = \"POST\"\nsilent\nshow-error\nmax-time = 30\n");
    let _ = writeln!(
        c,
        "header = {}",
        quote(&format!("CF-Access-Client-Id: {id}"))
    );
    let _ = writeln!(
        c,
        "header = {}",
        quote(&format!("CF-Access-Client-Secret: {secret}"))
    );
    c.push_str("header = \"Content-Type: application/json\"\n");
    let _ = writeln!(c, "data = {}", quote(body));
    c.push_str("write-out = \"\\n%{http_code}\"\n");
    c
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

/// POST one op and return its JSON, or the API's refusal as an error.
pub fn call(op: &str, body: &Value) -> Result<Value> {
    let (Some(id), Some(secret)) = (
        env("JIMHILLR_PANE_CLIENT_ID"),
        env("JIMHILLR_PANE_CLIENT_SECRET"),
    ) else {
        bail!(
            "no pane service token: set JIMHILLR_PANE_CLIENT_ID and JIMHILLR_PANE_CLIENT_SECRET \
             (issues/human/pane-claims-service-token.md)"
        );
    };
    let base = env("JIMHILLR_PANE_URL").unwrap_or_else(|| PANE.to_string());
    let mut child = Command::new("curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("running curl")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(curl_config(&base, op, &id, &secret, &body.to_string()).as_bytes())?;
    }
    let out = child.wait_with_output()?;
    let (text, status) = crate::creds::split_status(&String::from_utf8_lossy(&out.stdout));
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let why = v["error"].as_str().unwrap_or(text.trim());
        bail!("claims {op}: pane answered {status}: {why}");
    }
    Ok(v)
}

fn holder_path() -> Option<PathBuf> {
    let home = env("HOME")?;
    Some(PathBuf::from(home).join(".cache/jimhillr/claims-holder"))
}

fn holder() -> Result<String> {
    if let Some(id) = env("JIMHILLR_CLAIMS_HOLDER") {
        return Ok(id);
    }
    holder_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .context("not registered: run `chores claims register --label ...` first")
}

fn save_holder(id: &str) -> Result<()> {
    let Some(p) = holder_path() else {
        return Ok(());
    };
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(p, id)?;
    Ok(())
}

/// One line per holder, for people.
pub fn render(list: &Value) -> String {
    let mut out = String::new();
    let holders = list["holders"].as_array().cloned().unwrap_or_default();
    if holders.is_empty() {
        out.push_str("No live holders.\n");
    }
    for h in holders {
        let s = |k: &str| h[k].as_str().unwrap_or_default().to_string();
        let what = match (s("project"), s("item")) {
            (p, _) if p.is_empty() => "(no claim)".to_string(),
            (p, i) if i.is_empty() => p,
            (p, i) => format!("{p} ({i})"),
        };
        let _ = writeln!(out, "{what}: {} {} {}", s("kind"), s("label"), s("link"));
    }
    out
}

pub fn run(args: &Args) -> Result<()> {
    match &args.action {
        Action::Register { kind, label, link } => {
            let v = call(
                "register",
                &json!({ "kind": kind, "label": label, "link": link }),
            )?;
            let id = v["id"]
                .as_str()
                .context("pane answered register without an id")?;
            save_holder(id)?;
            println!("registered as a {kind}; lease {}s", v["lease_secs"]);
        }
        Action::Heartbeat => {
            call("heartbeat", &json!({ "id": holder()? }))?;
        }
        Action::Claim {
            project,
            item,
            max_holders,
        } => {
            let body = json!({ "id": holder()?, "project": project, "item": item, "max_holders": max_holders });
            call("claim", &body)?;
            println!("claimed {project}");
        }
        Action::Release => {
            call("release", &json!({ "id": holder()? }))?;
        }
        Action::Leave => {
            call("leave", &json!({ "id": holder()? }))?;
            if let Some(p) = holder_path() {
                let _ = std::fs::remove_file(p);
            }
        }
        Action::List { json } => {
            let v = call("list", &json!({}))?;
            if *json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                print!("{}", render(&v));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claims_fold_into_next_task_filters() {
        let list = json!({ "holders": [
            { "project": "bear_down", "item": "bear_down/issues/a.md" },
            { "project": "bear_down", "item": "" },
            { "project": "cookbook", "item": "cookbook/issues/c.md" },
            { "kind": "agent" },
        ]});
        let f = filters(&list, 2);
        assert_eq!(f.working, ["bear_down", "bear_down", "cookbook"]);
        assert_eq!(f.skip, ["bear_down/issues/a.md", "cookbook/issues/c.md"]);
        assert_eq!(f.exclude, ["bear_down"]);
    }

    #[test]
    fn the_token_stays_in_the_config() {
        let c = curl_config("https://p", "claim", "cid", "s\"ecret", "{\"a\":1}");
        assert!(c.contains("url = \"https://p/api/claims/claim\""));
        assert!(c.contains("CF-Access-Client-Secret: s\\\"ecret"));
        assert!(c.contains("data = \"{\\\"a\\\":1}\""));
    }

    #[test]
    fn renders_one_line_per_holder() {
        let list = json!({ "holders": [
            { "kind": "agent", "label": "claude", "link": "L", "project": "pane", "item": "" },
            { "kind": "person", "label": "jim", "link": "" },
        ]});
        let r = render(&list);
        assert!(r.contains("pane: agent claude L"));
        assert!(r.contains("(no claim): person jim"));
        assert_eq!(render(&json!({})), "No live holders.\n");
    }
}
