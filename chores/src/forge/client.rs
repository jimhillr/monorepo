//! The host client: one repo on one host, its token, and the write budget.
//! Every API call in `chores forge` goes through [`Client::call`].

use std::path::Path;

use anyhow::{Result, bail};

use super::budget::{self, Budget, Kind};
use super::http::{Method, Request, Response, Transport};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flavor {
    GitHub,
    GitLab,
}

/// A repository on a host, such as `gitlab.com/jim.hill.r/monorepo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repo {
    pub host: String,
    pub path: String,
    pub flavor: Flavor,
}

/// Short names for the repo on each forge.
const ALIASES: &[(&str, &str)] = &[
    ("github", "github.com/jimhillr/monorepo"),
    ("gitlab", "gitlab.com/jim.hill.r/monorepo"),
];

impl Repo {
    /// Parses `github`, `gitlab`, `host/owner/name`, or a clone URL
    /// (`https://host/owner/name.git`, `git@host:owner/name.git`).
    pub fn parse(spec: &str) -> Result<Self> {
        let spec = ALIASES
            .iter()
            .find(|(alias, _)| *alias == spec)
            .map_or(spec, |(_, full)| full);
        let rest = spec
            .strip_prefix("https://")
            .or_else(|| spec.strip_prefix("http://"))
            .or_else(|| spec.strip_prefix("git@").map(str::trim_start))
            .unwrap_or(spec);
        // Drop any `user:token@` from a URL; never echo it back.
        let rest = rest.rsplit_once('@').map_or(rest, |(_, r)| r);
        let rest = rest.replacen(':', "/", 1);
        let rest = rest.trim_end_matches('/').trim_end_matches(".git");
        let Some((host, path)) = rest.split_once('/') else {
            bail!("can't read a host and repo path from {spec:?}");
        };
        if path.split('/').filter(|s| !s.is_empty()).count() < 2 {
            bail!("{spec:?} needs an owner and a repo name");
        }
        let flavor = if host == "github.com" {
            Flavor::GitHub
        } else if host == "gitlab.com" || host.starts_with("gitlab.") {
            Flavor::GitLab
        } else {
            bail!("no adapter for host {host} yet (GitHub and GitLab only)");
        };
        Ok(Self {
            host: host.to_string(),
            path: path.to_string(),
            flavor,
        })
    }

    /// The repo from `git remote get-url <remote>`.
    pub fn from_remote(root: &Path, remote: &str) -> Result<Self> {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["remote", "get-url", remote])
            .output()?;
        if !out.status.success() {
            bail!("no git remote {remote:?}; pass --repo github|gitlab|<host>/<path>");
        }
        Self::parse(String::from_utf8_lossy(&out.stdout).trim())
    }

    pub fn api_base(&self) -> String {
        match self.flavor {
            Flavor::GitHub if self.host == "github.com" => "https://api.github.com".to_string(),
            Flavor::GitHub => format!("https://{}/api/v3", self.host),
            Flavor::GitLab => format!("https://{}/api/v4", self.host),
        }
    }

    /// The key for this host in `standards/reviewers.toml`'s `[people]`.
    pub fn people_key(&self) -> &'static str {
        match self.flavor {
            Flavor::GitHub => "github",
            Flavor::GitLab => "gitlab",
        }
    }
}

/// Where the token comes from: `chores creds token <host>` (secret management, via
/// the identities work) first, then the environment.
pub fn token_for(host: &str) -> Result<String> {
    if let Some(t) = creds_token(host) {
        return Ok(t);
    }
    let names: &[&str] = match host {
        "gitlab.com" => &["GITLAB_MONOREPO_TOKEN"],
        "github.com" => &["GH_TOKEN", "GITHUB_TOKEN"],
        _ => &[],
    };
    for name in names {
        if let Ok(v) = std::env::var(name)
            && !v.trim().is_empty()
        {
            return Ok(v.trim().to_string());
        }
    }
    bail!(
        "no token for {host}: `chores creds token {host}` gave none and {} is unset",
        if names.is_empty() {
            "no environment fallback".to_string()
        } else {
            names.join(" / ")
        }
    )
}

fn creds_token(host: &str) -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let out = std::process::Command::new(exe)
        .args(["creds", "token", host])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let token = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !token.is_empty()).then_some(token)
}

/// Tells secret management to stop minting for `host`, so every session stops.
pub fn creds_stop(host: &str) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe)
            .args(["creds", "stop", host])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

pub struct Client<'a> {
    pub repo: Repo,
    token: String,
    transport: &'a dyn Transport,
    budget: Budget,
    /// Called with the host after a rate-limit answer, to tell secret management.
    on_stop: fn(&str),
}

impl<'a> Client<'a> {
    pub fn new(
        repo: Repo,
        token: String,
        transport: &'a dyn Transport,
        budget: Budget,
        on_stop: fn(&str),
    ) -> Self {
        Self {
            repo,
            token,
            transport,
            budget,
            on_stop,
        }
    }

    pub fn budget(&self) -> &Budget {
        &self.budget
    }

    /// One API call. `path` is under the API base, such as `/projects/..`.
    /// Writes are checked against the budget first; a rate-limit answer
    /// stops all writes to the host and fails.
    pub fn call(
        &self,
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
        kind: Kind,
    ) -> Result<Response> {
        let at = budget::now();
        if method.is_write() {
            self.budget.spend(&self.repo.host, kind, at)?;
        }
        let mut headers = vec!["User-Agent: jimhillr-chores".to_string()];
        if self.repo.flavor == Flavor::GitHub {
            headers.push("Accept: application/vnd.github+json".to_string());
            headers.push("X-GitHub-Api-Version: 2022-11-28".to_string());
        }
        let request = Request {
            method,
            url: format!("{}{path}", self.repo.api_base()),
            headers,
            body,
        };
        let response = self.transport.send(&request, &self.token)?;
        if let Some(Limited { until }) = rate_limited(&response, at) {
            let why = format!("HTTP {} on {} {path}", response.status, method.as_str());
            self.budget.stop(&self.repo.host, at, until, &why)?;
            (self.on_stop)(&self.repo.host);
            bail!(
                "{} rate-limited us ({why}); all writes to it are stopped. Stop and tell Jim.",
                self.repo.host
            );
        }
        if !(200..300).contains(&response.status) {
            bail!(
                "{} {} answered {}: {}",
                method.as_str(),
                request.url,
                response.status,
                short(&response.body)
            );
        }
        Ok(response)
    }

    pub fn get(&self, path: &str) -> Result<serde_json::Value> {
        self.call(Method::Get, path, None, Kind::Write)?.json()
    }

    pub fn write(
        &self,
        method: Method,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let r = self.call(method, path, Some(body), Kind::Write)?;
        if r.body.trim().is_empty() {
            Ok(serde_json::Value::Null)
        } else {
            r.json()
        }
    }
}

/// A rate-limit answer, with the time the host says it resets, if it does.
#[derive(Debug, PartialEq, Eq)]
pub struct Limited {
    pub until: Option<u64>,
}

/// `Some` when the response is a rate-limit answer: any 429, or a GitHub
/// 403 that says so (secondary limits, or no requests left).
pub fn rate_limited(r: &Response, at: u64) -> Option<Limited> {
    let limited = r.status == 429
        || (r.status == 403
            && (r.header("x-ratelimit-remaining") == Some("0")
                || r.header("retry-after").is_some()
                || r.body.to_ascii_lowercase().contains("rate limit")));
    if !limited {
        return None;
    }
    let retry = r
        .header("retry-after")
        .and_then(|v| v.parse::<u64>().ok())
        .map(|s| at + s);
    let reset = r
        .header("x-ratelimit-reset")
        .or_else(|| r.header("ratelimit-reset"))
        .and_then(|v| v.parse::<u64>().ok())
        // GitLab's RateLimit-Reset is epoch seconds too; a small number is
        // a delay, not a time.
        .map(|v| if v < 1_000_000_000 { at + v } else { v });
    Some(Limited {
        until: retry.max(reset),
    })
}

fn short(body: &str) -> String {
    let one_line: String = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() > 300 {
        format!("{}...", one_line.chars().take(300).collect::<String>())
    } else {
        one_line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repo_specs() {
        let gl = Repo::parse("gitlab").unwrap();
        assert_eq!(gl.host, "gitlab.com");
        assert_eq!(gl.path, "jim.hill.r/monorepo");
        assert_eq!(gl.flavor, Flavor::GitLab);
        let gh = Repo::parse("https://x:secret@github.com/jimhillr/monorepo.git").unwrap();
        assert_eq!(
            (gh.host.as_str(), gh.path.as_str()),
            ("github.com", "jimhillr/monorepo")
        );
        assert_eq!(gh.api_base(), "https://api.github.com");
        let ssh = Repo::parse("git@gitlab.com:jim.hill.r/forge-sandbox.git").unwrap();
        assert_eq!(ssh.path, "jim.hill.r/forge-sandbox");
        assert!(Repo::parse("codeberg.org/a/b").is_err());
        assert!(Repo::parse("github.com/onlyowner").is_err());
    }

    fn response(status: u16, headers: &[(&str, &str)], body: &str) -> Response {
        Response {
            status,
            headers: headers
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect(),
            body: body.to_string(),
        }
    }

    #[test]
    fn spots_rate_limit_answers() {
        assert_eq!(
            rate_limited(&response(429, &[("retry-after", "30")], ""), 100),
            Some(Limited { until: Some(130) })
        );
        assert_eq!(
            rate_limited(
                &response(403, &[], "You have exceeded a secondary rate limit"),
                100
            ),
            Some(Limited { until: None })
        );
        assert_eq!(
            rate_limited(
                &response(
                    403,
                    &[
                        ("x-ratelimit-remaining", "0"),
                        ("x-ratelimit-reset", "1800000000")
                    ],
                    ""
                ),
                100
            ),
            Some(Limited {
                until: Some(1_800_000_000)
            })
        );
        assert_eq!(
            rate_limited(&response(403, &[], "Resource not accessible"), 100),
            None
        );
        assert_eq!(rate_limited(&response(200, &[], "{}"), 100), None);
    }
}
