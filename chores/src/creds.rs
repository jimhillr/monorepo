//! `chores creds`: where agent sessions get forge tokens (forge decision
//! 0005, plan section 3). It is git's credential helper and the token source
//! for API calls, so a token never goes in a remote URL, on a command line
//! or in a log.
//!
//! - github.com: a 1-hour App installation token that only READS (contents,
//!   pull requests, checks, statuses, Actions), minted by secret management
//!   (`secrets/service`, `session_token_request`) in exchange for
//!   `JIMHILLR_AGENT_KEY`, and cached until 10 minutes before it expires.
//!   Pushes, pull requests and branch deletes go through the relay
//!   (`chores creds push|pr|delete|change`, [`crate::relay`]), which keeps
//!   the write token inside secret management and refuses main and tags.
//! - gitlab.com: a token minted by secret management, or
//!   `GITLAB_MONOREPO_TOKEN` from the environment.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};

pub const GITHUB: &str = "github.com";
pub const GITLAB: &str = "gitlab.com";
const SECRETS: &str = "https://jimhillr-secrets.jim-hill-r.workers.dev";
/// Installation tokens last 60 minutes; reuse one for 50.
const CACHE_SECS: u64 = 50 * 60;

/// The remotes `setup` adds and `push` pushes to, one per forge.
pub const REMOTES: [(&str, &str); 2] = [
    ("github", "https://github.com/jimhillr/monorepo.git"),
    ("gitlab", "https://gitlab.com/jim.hill.r/monorepo.git"),
];

/// The username git sends with each host's token.
pub fn username(host: &str) -> Option<&'static str> {
    match host {
        GITHUB => Some("x-access-token"),
        GITLAB => Some("oauth2"),
        _ => None,
    }
}

/// Read git's credential request (`key=value` lines) and return the host.
pub fn requested_host(input: &str) -> Option<String> {
    let mut protocol = None;
    let mut host = None;
    for line in input.lines() {
        if let Some((k, v)) = line.split_once('=') {
            match k {
                "protocol" => protocol = Some(v.trim()),
                "host" => host = Some(v.trim().to_string()),
                _ => {}
            }
        }
    }
    // Only https: a token never goes over plain http.
    if protocol != Some("https") {
        return None;
    }
    host
}

/// git's credential answer.
pub fn answer(host: &str, token: &str) -> Option<String> {
    let user = username(host)?;
    Some(format!("username={user}\npassword={token}\n"))
}

/// The curl config `mint` and `stop` send on stdin, so the agent key never
/// reaches curl's arguments, where `ps` could see it.
/// With no key, it sends none: the cloud environment's network secret adds
/// the `X-Jimhillr-Agent-Key` header on the way out, so the session never
/// holds the key.
pub fn curl_config(url: &str, key: Option<&str>, body: &str) -> String {
    let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let auth = key.map_or(String::new(), |k| {
        format!("header = \"Authorization: Bearer {}\"\n", q(k))
    });
    format!(
        "url = \"{}\"\nrequest = \"POST\"\nsilent\nshow-error\n{auth}header = \"Content-Type: application/json\"\ndata = \"{}\"\nwrite-out = \"\\n%{{http_code}}\"\n",
        q(url),
        q(body)
    )
}

/// Split curl's output into the body and the HTTP status `write-out` added.
pub fn split_status(out: &str) -> (String, u16) {
    match out.rsplit_once('\n') {
        Some((body, code)) => (body.to_string(), code.trim().parse().unwrap_or(0)),
        None => (String::new(), out.trim().parse().unwrap_or(0)),
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Cached {
    pub token: String,
    pub fetched: u64,
}

pub fn fresh(c: &Cached, now: u64) -> bool {
    !c.token.is_empty() && now < c.fetched + CACHE_SECS
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cache_path(host: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    Some(base.join("jimhillr/creds").join(format!("{host}.json")))
}

fn read_cache(host: &str) -> Option<Cached> {
    let p = cache_path(host)?;
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

fn write_cache(host: &str, c: &Cached) -> Result<()> {
    let Some(p) = cache_path(host) else {
        return Ok(());
    };
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    opts.open(&p)?
        .write_all(serde_json::to_string(c)?.as_bytes())?;
    Ok(())
}

fn erase_cache(host: &str) {
    if let Some(p) = cache_path(host) {
        let _ = std::fs::remove_file(p);
    }
}

pub(crate) fn secrets_url() -> String {
    std::env::var("JIMHILLR_SECRETS_URL").unwrap_or_else(|_| SECRETS.to_string())
}

/// POST a JSON payload to `url` through curl, keeping headers and body on stdin.
pub(crate) fn post_raw(url: &str, key: Option<&str>, body: &str) -> Result<(String, u16)> {
    let mut child = Command::new("curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("running curl")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(curl_config(url, key, body).as_bytes())?;
    }
    let out = child.wait_with_output()?;
    Ok(split_status(&String::from_utf8_lossy(&out.stdout)))
}

/// The key to send secret management, if the session holds one: an agent key
/// variable, then a browser-approved session token, else none, so the cloud
/// environment's network secret adds `X-Jimhillr-Agent-Key` on the way out.
pub(crate) fn secrets_key() -> Result<Option<String>> {
    // Prefer an explicit agent key env var, then a browser-approved session
    // token (24h access, 5-day rotating refresh), else send no auth header so
    // the cloud environment's network secret proxy adds X-Jimhillr-Agent-Key.
    // `AGENT_KEY` is the name Jim used in the cloud environment on
    // 2026-11-29; `JIMHILLR_AGENT_KEY` is the planned one.
    let key = match ["JIMHILLR_AGENT_KEY", "AGENT_KEY"]
        .iter()
        .find_map(|n| std::env::var(n).ok().filter(|k| !k.is_empty()))
    {
        Some(k) => Some(k),
        None => crate::creds_session::bearer_for_secrets()?,
    };
    Ok(key)
}

/// POST to secret management through curl, with the config on stdin.
fn secrets_post(path: &str, body: &str) -> Result<(String, u16)> {
    let key = secrets_key()?;
    post_raw(&format!("{}{path}", secrets_url()), key.as_deref(), body)
}

/// A token for `host`, or an error saying why there is none.
pub fn token(host: &str) -> Result<String> {
    match host {
        // Until every session runs in the jimhillr environment, an old
        // GITLAB_MONOREPO_TOKEN variable still wins; then secret management
        // hands out the jimhillr-agt token (forge decision 0005).
        GITLAB if std::env::var("GITLAB_MONOREPO_TOKEN").is_ok_and(|t| !t.is_empty()) => {
            Ok(std::env::var("GITLAB_MONOREPO_TOKEN").unwrap_or_default())
        }
        GITHUB | GITLAB => {
            if let Some(c) = read_cache(host).filter(|c| fresh(c, now())) {
                return Ok(c.token);
            }
            let body = serde_json::json!({ "host": host }).to_string();
            let (out, status) = secrets_post("/mint", &body)?;
            let v: serde_json::Value = serde_json::from_str(&out).unwrap_or_default();
            if status != 200 {
                let why = v["error"].as_str().unwrap_or("no answer");
                if status == 401 {
                    let has_env_key = ["JIMHILLR_AGENT_KEY", "AGENT_KEY"]
                        .iter()
                        .any(|n| std::env::var(n).is_ok_and(|k| !k.is_empty()));
                    if !has_env_key {
                        crate::creds_session::erase_session();
                    }
                    bail!(
                        "secret management refused authentication ({why}); run `chores creds login` or check the cloud environment's network secret"
                    );
                }
                bail!("secret management refused a {host} token ({status}): {why}");
            }
            let t = v["token"].as_str().unwrap_or_default().to_string();
            if t.is_empty() {
                bail!("secret management answered without a token");
            }
            write_cache(
                host,
                &Cached {
                    token: t.clone(),
                    fetched: now(),
                },
            )?;
            Ok(t)
        }
        _ => bail!("no credentials for {host}"),
    }
}

/// Tell secret management to stop minting for `host` for an hour, after a
/// rate-limit answer (Jim, 2026-11-28: stop all writes on one).
pub fn stop(host: &str, reason: &str) -> Result<()> {
    erase_cache(host);
    if host != GITHUB && host != GITLAB {
        eprintln!("creds: {host} tokens come from the environment; stop writing to it by hand");
        return Ok(());
    }
    let body = serde_json::json!({ "host": host, "reason": reason }).to_string();
    let (_, status) = secrets_post("/stop", &body)?;
    if status != 200 {
        bail!("secret management didn't record the stop ({status})");
    }
    eprintln!("creds: secret management stops {host} mints for an hour");
    Ok(())
}

/// git's credential helper actions.
pub fn helper(action: &str) -> Result<()> {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let Some(host) = requested_host(&input) else {
        return Ok(());
    };
    match action {
        "get" => match token(&host) {
            Ok(t) => {
                if let Some(a) = answer(&host, &t) {
                    std::io::stdout().write_all(a.as_bytes())?;
                }
            }
            // Say why on stderr; git then asks no one else and fails.
            Err(e) => eprintln!("creds: {e:#}"),
        },
        "erase" => erase_cache(&host),
        _ => {}
    }
    Ok(())
}

fn git(dir: &Path, args: &[&str]) -> Result<bool> {
    Ok(Command::new("git")
        .current_dir(dir)
        .args(args)
        .status()
        .with_context(|| format!("git {}", args.join(" ")))?
        .success())
}

/// The helper line git runs: this binary, already built.
pub fn helper_line(exe: &str) -> String {
    format!("!'{}' creds", exe.replace('\'', "'\\''"))
}

/// Make git use `chores creds` for both forges, and add one remote each.
pub fn setup(root: &Path) -> Result<()> {
    let exe = std::env::current_exe()?.display().to_string();
    for host in [GITHUB, GITLAB] {
        let key = format!("credential.https://{host}.helper");
        let _ = git(root, &["config", "--global", "--unset-all", &key]);
        // An empty entry first clears helpers set elsewhere for this host.
        git(root, &["config", "--global", "--add", &key, ""])?;
        git(
            root,
            &["config", "--global", "--add", &key, &helper_line(&exe)],
        )?;
    }
    for (name, url) in REMOTES {
        let known = Command::new("git")
            .current_dir(root)
            .args(["remote", "get-url", name])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?
            .success();
        if !known {
            git(root, &["remote", "add", name, url])?;
        }
    }
    // Fetches through secret management come from whichever forge is up (forge
    // decision 0014); pushes go to /git/push/<branch>.git by `chores creds push`.
    let relay = crate::relay::fetch_url(&secrets_url());
    let _ = git(root, &["remote", "remove", "relay"]);
    git(root, &["remote", "add", "relay", &relay])?;
    println!(
        "creds: git uses chores creds for {GITHUB} and {GITLAB}; remotes github, gitlab and relay set"
    );
    Ok(())
}

/// The branch checked out in `root`.
pub fn current_branch(root: &Path) -> Result<String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(["branch", "--show-current"])
        .output()?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_gits_request() {
        let req = "protocol=https\nhost=github.com\npath=jimhillr/monorepo.git\n";
        assert_eq!(requested_host(req).as_deref(), Some(GITHUB));
        assert_eq!(requested_host("protocol=http\nhost=github.com\n"), None);
        assert_eq!(requested_host("host=github.com\n"), None);
    }

    #[test]
    fn answers_with_each_hosts_username() {
        assert_eq!(
            answer(GITHUB, "t").as_deref(),
            Some("username=x-access-token\npassword=t\n")
        );
        assert_eq!(
            answer(GITLAB, "t").as_deref(),
            Some("username=oauth2\npassword=t\n")
        );
        assert_eq!(answer("example.com", "t"), None);
    }

    #[test]
    fn curl_config_quotes_and_carries_the_key() {
        let none = curl_config("https://b/mint", None, "{}");
        assert!(!none.contains("Authorization"));
        let c = curl_config("https://b/mint", Some("k\"ey"), r#"{"host":"github.com"}"#);
        assert!(c.contains(r#"header = "Authorization: Bearer k\"ey""#));
        assert!(c.contains(r#"data = "{\"host\":\"github.com\"}""#));
        assert!(c.contains("write-out = \"\\n%{http_code}\""));
    }

    #[test]
    fn splits_the_status_off_the_body() {
        assert_eq!(split_status("{\"a\":1}\n200"), ("{\"a\":1}".into(), 200));
        assert_eq!(split_status("000"), (String::new(), 0));
    }

    #[test]
    fn cache_is_fresh_for_fifty_minutes() {
        let c = Cached {
            token: "t".into(),
            fetched: 1_000,
        };
        assert!(fresh(&c, 1_000 + CACHE_SECS - 1));
        assert!(!fresh(&c, 1_000 + CACHE_SECS));
        let empty = Cached {
            token: String::new(),
            fetched: 1_000,
        };
        assert!(!fresh(&empty, 1_000));
    }

    #[test]
    fn helper_line_quotes_the_path() {
        assert_eq!(helper_line("/a b/chores"), "!'/a b/chores' creds");
        assert_eq!(helper_line("/it's"), "!'/it'\\''s' creds");
    }
}
