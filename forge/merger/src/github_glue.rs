//! The merger's GitHub side (forge plan 2026-11-github-parallel-forge.md,
//! phase 2): it signs in as the `jimhillr-gate` App, finds the next GitHub
//! pull request that may land, posts `jimhillr/gate` and squash-merges it.
//! The decisions are in `hub.rs`; this file only reads and writes.
//!
//! Configuration, all off until set:
//! - `GITHUB_GATE_APP_ID` (var): the gate App's ID. Empty means the GitHub
//!   side does nothing and GitLab merges don't wait for GitHub's main.
//! - `GITHUB_REPO` (var) and `GITHUB_API` (var).
//! - `GITHUB_GATE_APP_KEY` (secret): the App's PEM key, which only this
//!   Worker holds. The installation token lives one hour and is kept only
//!   in memory for one run.
//!
//! Both mains must match before anything merges on either host, so the
//! hosts never diverge: a GitHub merge waits for GitLab's push mirror, and
//! a GitLab merge waits for the `Push Main CI/CD` job that fast-forwards
//! GitLab's main after a GitHub merge.

use serde_json::{Value, json};
use worker::js_sys::{self, Array, Object, Promise, Reflect, Uint8Array};
use worker::wasm_bindgen::{JsCast, JsValue};
use worker::wasm_bindgen_futures::JsFuture;
use worker::{Env, Fetch, Headers, Method, Request, RequestInit, Result, console_log};

use ci_gate::policy::Policy;

use crate::app;
use crate::hub::{checks_green, human_approvals, merge_body, mergeable, status_body};

/// Workers Free allows 50 subrequests a run; the GitHub cron has its own.
const MAX_CALLS: u32 = 45;
/// A status and a merge: one landing per run, then both mains must match
/// again before the next.
const MAX_WRITES: u32 = 2;
const FILE_PAGES: u32 = 3;

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

fn js(e: JsValue) -> worker::Error {
    err(format!("{e:?}"))
}

/// Calls `crypto.subtle.<name>(...args)` and awaits it.
async fn subtle(name: &str, args: &[JsValue]) -> Result<JsValue> {
    let crypto = Reflect::get(&js_sys::global(), &"crypto".into()).map_err(js)?;
    let subtle = Reflect::get(&crypto, &"subtle".into()).map_err(js)?;
    let f: js_sys::Function = Reflect::get(&subtle, &name.into())
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    let p: Promise = f
        .apply(&subtle, &args.iter().collect::<Array>())
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    JsFuture::from(p).await.map_err(js)
}

/// The App's JWT, signed RS256 with WebCrypto, so no RSA crate is needed.
async fn app_jwt(app_id: u64, pem: &str) -> Result<String> {
    let der = app::pkcs8_der(pem).map_err(err)?;
    let alg = Object::new();
    Reflect::set(&alg, &"name".into(), &"RSASSA-PKCS1-v1_5".into()).map_err(js)?;
    Reflect::set(&alg, &"hash".into(), &"SHA-256".into()).map_err(js)?;
    let key = subtle(
        "importKey",
        &[
            "pkcs8".into(),
            Uint8Array::from(der.as_slice()).into(),
            alg.clone().into(),
            false.into(),
            Array::of1(&"sign".into()).into(),
        ],
    )
    .await?;
    let now_s = (worker::Date::now().as_millis() / 1000) as i64;
    let input = app::jwt_signing_input(app_id, now_s);
    let sig = subtle(
        "sign",
        &[alg.into(), key, Uint8Array::from(input.as_bytes()).into()],
    )
    .await?;
    Ok(format!(
        "{input}.{}",
        app::b64url(&Uint8Array::new(&sig).to_vec())
    ))
}

/// One run's GitHub and GitLab reads and writes, counted against the
/// subrequest and write budgets.
pub struct Hub {
    api: String,
    repo: String,
    gitlab: String,
    gitlab_token: String,
    token: String,
    calls: u32,
    writes: u32,
    dry: bool,
}

/// Whether the GitHub side is on (`GITHUB_GATE_APP_ID` set).
pub fn enabled(env: &Env) -> bool {
    env.var("GITHUB_GATE_APP_ID")
        .map(|v| !v.to_string().trim().is_empty())
        .unwrap_or(false)
}

/// Whether the GitHub side really merges (on and not dry): only then must
/// GitLab merges wait for both mains to match.
pub fn lands(env: &Env) -> bool {
    enabled(env)
        && ["DRY_RUN", "GITHUB_DRY_RUN"]
            .iter()
            .all(|k| env.var(k).map(|v| v.to_string() == "0").unwrap_or(false))
}

impl Hub {
    /// Signs in: the App JWT, the installation and a token limited to this
    /// repo and the permissions the merger uses (2 subrequests).
    pub async fn new(env: &Env, dry: bool) -> Result<Self> {
        Self::sign_in(env, dry, "GITHUB_GATE_APP_ID").await
    }

    /// Signs in with the App ID held in the var `app_id_var`.
    pub async fn sign_in(env: &Env, dry: bool, app_id_var: &str) -> Result<Self> {
        let var = |k: &str, d: &str| {
            env.var(k)
                .map(|v| v.to_string())
                .unwrap_or_else(|_| d.into())
        };
        let mut hub = Self {
            api: var("GITHUB_API", "https://api.github.com"),
            repo: var("GITHUB_REPO", "jimhillr/monorepo"),
            gitlab: format!(
                "{}/projects/{}",
                env.var("GITLAB_API")?,
                env.var("PROJECT_ID")?
            ),
            gitlab_token: env.secret("MERGE_TOKEN")?.to_string(),
            token: String::new(),
            calls: 0,
            writes: 0,
            dry,
        };
        let app_id: u64 = env
            .var(app_id_var)?
            .to_string()
            .trim()
            .parse()
            .map_err(|_| err(format!("{app_id_var} is not a number")))?;
        let jwt = app_jwt(app_id, &env.secret("GITHUB_GATE_APP_KEY")?.to_string()).await?;
        let url = format!("{}/repos/{}/installation", hub.api, hub.repo);
        let (status, inst) = hub.send(Method::Get, &url, &jwt, None).await?;
        let Some(id) = inst.get("id").and_then(Value::as_u64) else {
            return Err(err(format!(
                "the gate App is not installed on {}: HTTP {status}",
                hub.repo
            )));
        };
        let name = hub.repo.split('/').nth(1).unwrap_or("").to_string();
        let body = json!({
            "repositories": [name],
            "permissions": {"contents": "write", "pull_requests": "write",
                "statuses": "write", "checks": "read", "metadata": "read"},
        });
        let url = format!("{}/app/installations/{id}/access_tokens", hub.api);
        let (status, tok) = hub.send(Method::Post, &url, &jwt, Some(&body)).await?;
        let Some(t) = tok.get("token").and_then(Value::as_str) else {
            return Err(err(format!("no installation token: HTTP {status}")));
        };
        hub.token = t.to_string();
        Ok(hub)
    }

    async fn send(
        &mut self,
        method: Method,
        url: &str,
        auth: &str,
        body: Option<&Value>,
    ) -> Result<(u16, Value)> {
        if self.calls >= MAX_CALLS {
            return Err(err("subrequest budget used"));
        }
        self.calls += 1;
        let headers = Headers::new();
        if url.starts_with(&self.gitlab) {
            headers.set("PRIVATE-TOKEN", auth)?;
        } else {
            headers.set("Authorization", &format!("Bearer {auth}"))?;
            headers.set("Accept", "application/vnd.github+json")?;
            headers.set("X-GitHub-Api-Version", "2022-11-28")?;
        }
        headers.set("User-Agent", "jimhillr-gate")?;
        let mut init = RequestInit::new();
        init.with_method(method);
        if let Some(b) = body {
            headers.set("Content-Type", "application/json")?;
            init.with_body(Some(JsValue::from_str(&b.to_string())));
        }
        init.with_headers(headers);
        let mut resp = Fetch::Request(Request::new_with_init(url, &init)?)
            .send()
            .await?;
        let status = resp.status_code();
        let remaining = resp.headers().get("x-ratelimit-remaining")?;
        let text = resp.text().await.unwrap_or_default();
        if status == 429 || (status == 403 && remaining.as_deref() == Some("0")) {
            return Err(err(format!("rate limited on {url}: stopping this run")));
        }
        Ok((
            status,
            serde_json::from_str(&text).unwrap_or(Value::String(text)),
        ))
    }

    async fn get(&mut self, path: &str) -> Result<Value> {
        let url = format!("{}/repos/{}/{path}", self.api, self.repo);
        let token = self.token.clone();
        let (status, v) = self.send(Method::Get, &url, &token, None).await?;
        if status != 200 {
            return Err(err(format!("GET {path}: HTTP {status}")));
        }
        Ok(v)
    }

    async fn pages(&mut self, path: &str, max: u32) -> Result<Vec<Value>> {
        let sep = if path.contains('?') { '&' } else { '?' };
        let mut out = vec![];
        for page in 1..=max {
            let batch = self
                .get(&format!("{path}{sep}per_page=100&page={page}"))
                .await?;
            let batch = batch.as_array().cloned().unwrap_or_default();
            let n = batch.len();
            out.extend(batch);
            if n < 100 {
                return Ok(out);
            }
        }
        Err(err(format!("{path} has more than {} entries", max * 100)))
    }

    async fn gitlab_get(&mut self, path: &str) -> Result<Value> {
        let url = format!("{}/{path}", self.gitlab);
        let token = self.gitlab_token.clone();
        let (status, v) = self.send(Method::Get, &url, &token, None).await?;
        if status != 200 {
            return Err(err(format!("GitLab GET {path}: HTTP {status}")));
        }
        Ok(v)
    }

    async fn write(&mut self, method: Method, path: &str, body: &Value) -> Result<bool> {
        if self.writes >= MAX_WRITES {
            console_log!("github: write budget for this run used; {path} waits");
            return Ok(false);
        }
        self.writes += 1;
        if self.dry {
            console_log!("DRY_RUN: would {method:?} github {path} {body}");
            return Ok(true);
        }
        let url = format!("{}/repos/{}/{path}", self.api, self.repo);
        let token = self.token.clone();
        let (status, _) = self.send(method.clone(), &url, &token, Some(body)).await?;
        console_log!("github {method:?} {path}: {status}");
        Ok((200..300).contains(&status))
    }

    /// Whether every GitHub check run on `sha` passed (1 subrequest). The
    /// interim for GitLab MRs while GitHub Actions runs CI for them
    /// (`crate::decide::github_ci_heads`). `Err` is a reason to wait.
    pub async fn checks_on(&mut self, sha: &str) -> Result<std::result::Result<(), String>> {
        let runs = self
            .get(&format!("commits/{sha}/check-runs?per_page=100"))
            .await?;
        Ok(checks_green(&runs))
    }

    /// Subrequests this client has made, for the run's shared budget.
    pub fn calls(&self) -> u32 {
        self.calls
    }

    /// Both mains' commits, or why they can't be read (2 subrequests).
    pub async fn mains_match(&mut self) -> Result<bool> {
        let gh = self.get("git/ref/heads/main").await?;
        let gh = gh
            .pointer("/object/sha")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let gl = self.gitlab_get("repository/branches/main").await?;
        let gl = gl
            .pointer("/commit/id")
            .and_then(Value::as_str)
            .unwrap_or("");
        if gh.is_empty() || gh != gl {
            console_log!("mains differ: GitHub {gh}, GitLab {gl}; nothing merges until they match");
            return Ok(false);
        }
        Ok(true)
    }

    /// One GitHub run: land at most one pull request.
    pub async fn run(&mut self) -> Result<()> {
        if !self.mains_match().await? {
            return Ok(());
        }
        let text = {
            let url = format!(
                "{}/repository/files/standards%2Freviewers.toml/raw?ref=main",
                self.gitlab
            );
            let token = self.gitlab_token.clone();
            match self.send(Method::Get, &url, &token, None).await? {
                (200, Value::String(t)) => t,
                (s, _) => {
                    return Err(err(format!(
                        "could not read standards/reviewers.toml: HTTP {s}"
                    )));
                }
            }
        };
        let policy = Policy::parse(&text).map_err(|e| err(e.0))?;
        let pulls = self
            .get("pulls?state=open&base=main&sort=created&direction=asc&per_page=100")
            .await?;
        let mut pulls: Vec<Value> = pulls
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|p| p.get("draft").and_then(Value::as_bool) != Some(true))
            .collect();
        // Start at a different pull request each run, so the call budget
        // reaches every one within a few runs.
        if pulls.len() > 1 {
            let turn = (worker::Date::now().as_millis() / 300_000) as usize % pulls.len();
            pulls.rotate_left(turn);
        }
        let mut collaborators: Option<Vec<String>> = None;
        for p in &pulls {
            let number = p.get("number").and_then(Value::as_u64).unwrap_or(0);
            let Some(sha) = p.pointer("/head/sha").and_then(Value::as_str) else {
                continue;
            };
            if self.calls + 8 > MAX_CALLS {
                console_log!("github: call budget nearly used; the rest wait");
                break;
            }
            match self.one(&policy, number, sha, &mut collaborators).await {
                Ok(true) => break,
                Ok(false) => {}
                Err(e) => {
                    console_log!("github #{number}: {e}");
                    if e.to_string().contains("rate limited") {
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    /// Lands `number` if it may (true when the merger merged it).
    async fn one(
        &mut self,
        policy: &Policy,
        number: u64,
        sha: &str,
        collaborators: &mut Option<Vec<String>>,
    ) -> Result<bool> {
        let reviews = self.pages(&format!("pulls/{number}/reviews"), 2).await?;
        let approvals = human_approvals(&reviews, sha);
        if approvals.is_empty() {
            console_log!("github #{number}: wait (no human approval on {sha})");
            return Ok(false);
        }
        let pr = self.get(&format!("pulls/{number}")).await?;
        if pr.pointer("/head/sha").and_then(Value::as_str) != Some(sha) {
            return Err(err("the head moved while reading"));
        }
        if let Err(why) = mergeable(&pr) {
            console_log!("github #{number}: wait ({why})");
            return Ok(false);
        }
        let runs = self
            .get(&format!("commits/{sha}/check-runs?per_page=100"))
            .await?;
        if let Err(why) = checks_green(&runs) {
            console_log!("github #{number}: wait ({why})");
            return Ok(false);
        }
        let files = self
            .pages(&format!("pulls/{number}/files"), FILE_PAGES)
            .await?;
        if collaborators.is_none() {
            let c = self
                .pages("collaborators?permission=push&affiliation=all", 1)
                .await?
                .iter()
                .filter(|u| u.get("type").and_then(Value::as_str) == Some("User"))
                .filter_map(|u| u.get("login").and_then(Value::as_str).map(str::to_string))
                .collect();
            *collaborators = Some(c);
        }
        let collab = collaborators.as_deref().unwrap_or(&[]);
        let verdict = match ci_gate::github::decide(
            policy,
            sha,
            std::slice::from_ref(&pr),
            &reviews,
            &files,
            collab,
        ) {
            Ok(v) => v,
            Err(e) => {
                console_log!("github #{number}: gate rules: {}", e.0);
                return Ok(false);
            }
        };
        let commits = self.pages(&format!("pulls/{number}/commits"), 1).await?;
        let messages: Vec<String> = commits
            .iter()
            .filter_map(|c| c.pointer("/commit/message").and_then(Value::as_str))
            .map(str::to_string)
            .collect();
        if !self
            .write(
                Method::Post,
                &format!("statuses/{sha}"),
                &status_body(&verdict),
            )
            .await?
        {
            return Err(err("could not post jimhillr/gate"));
        }
        let body = merge_body(&pr, sha, &approvals, &verdict, &messages);
        let merged = self
            .write(Method::Put, &format!("pulls/{number}/merge"), &body)
            .await?;
        console_log!("github #{number}: merged={merged} ({verdict})");
        // Merged or not, a write happened: the next landing waits for a run
        // where both mains match again.
        Ok(true)
    }
}
