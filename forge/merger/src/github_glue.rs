//! The merger's GitHub client, as the `jimhillr-gate` App: the interim
//! GitHub checks for GitLab MRs (`lib.rs`), the coordinator's GitHub
//! snapshot (`coord_glue.rs`), comments on and closes of pull requests that
//! landed, and the gate job's one-hour push token. It never merges or
//! squashes through GitHub's API: under the two-forge plan a gate job pushes
//! the same commit to both forges, and an API squash would make a
//! GitHub-only SHA.
//!
//! - `GITHUB_CI_APP_ID` (var): the App's ID. Empty turns GitHub reads off.
//! - `GITHUB_REPO` (var) and `GITHUB_API` (var).
//! - `GITHUB_GATE_APP_KEY` (secret): the App's PEM key, which only this
//!   Worker holds. Each installation token asks only for what its use
//!   needs and lives an hour at most.

use serde_json::{Value, json};
use worker::js_sys::{self, Array, Object, Promise, Reflect, Uint8Array};
use worker::wasm_bindgen::{JsCast, JsValue};
use worker::wasm_bindgen_futures::JsFuture;
use worker::{Env, Fetch, Headers, Method, Request, RequestInit, Result};

use crate::app;
use crate::hub::checks_green;

/// Workers Free allows 50 subrequests a run; the GitHub cron has its own.
const MAX_CALLS: u32 = 45;

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

pub(crate) fn js(e: JsValue) -> worker::Error {
    err(format!("{e:?}"))
}

/// Calls `crypto.subtle.<name>(...args)` and awaits it.
pub(crate) async fn subtle(name: &str, args: &[JsValue]) -> Result<JsValue> {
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

/// One run's GitHub reads, counted against the subrequest budget.
pub struct Hub {
    api: String,
    repo: String,
    token: String,
    calls: u32,
}

/// Whether GitHub reads are on (`GITHUB_CI_APP_ID` set).
pub fn enabled(env: &Env) -> bool {
    env.var("GITHUB_CI_APP_ID")
        .map(|v| !v.to_string().trim().is_empty())
        .unwrap_or(false)
}

/// How the error for a GitHub limit answer starts.
pub const RATE_LIMITED: &str = "rate limited on ";

impl Hub {
    /// Signs in: the App JWT, the installation and a read-only token for
    /// this repo (2 subrequests).
    pub async fn sign_in(env: &Env) -> Result<Self> {
        Self::sign_in_with(
            env,
            json!({"contents": "read", "pull_requests": "read",
                "checks": "read", "metadata": "read"}),
        )
        .await
    }

    /// Signs in with these token permissions (2 subrequests). The bridge
    /// asks for `pull_requests` write, only to comment on and
    /// close a pull request that landed.
    pub async fn sign_in_with(env: &Env, permissions: Value) -> Result<Self> {
        let var = |k: &str, d: &str| env.var(k).map_or_else(|_| d.into(), |v| v.to_string());
        let mut hub = Self {
            api: var("GITHUB_API", "https://api.github.com"),
            repo: var("GITHUB_REPO", "jimhillr/monorepo"),
            token: String::new(),
            calls: 0,
        };
        let app_id: u64 = env
            .var("GITHUB_CI_APP_ID")?
            .to_string()
            .trim()
            .parse()
            .map_err(|_| err("GITHUB_CI_APP_ID is not a number"))?;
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
            "permissions": permissions,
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
        headers.set("Authorization", &format!("Bearer {auth}"))?;
        headers.set("Accept", "application/vnd.github+json")?;
        headers.set("X-GitHub-Api-Version", "2022-11-28")?;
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
            return Err(err(format!("{RATE_LIMITED}{url}: stopping this run")));
        }
        Ok((
            status,
            serde_json::from_str(&text).unwrap_or(Value::String(text)),
        ))
    }

    /// GET `repos/<repo>/<path>`.
    pub async fn get(&mut self, path: &str) -> Result<Value> {
        let url = format!("{}/repos/{}/{path}", self.api, self.repo);
        let token = self.token.clone();
        let (status, v) = self.send(Method::Get, &url, &token, None).await?;
        if status != 200 {
            return Err(err(format!("GET {path}: HTTP {status}")));
        }
        Ok(v)
    }

    /// GET `repos/<repo>/<path>`, or `None` on a 404.
    pub async fn get_or_none(&mut self, path: &str) -> Result<Option<Value>> {
        let url = format!("{}/repos/{}/{path}", self.api, self.repo);
        let token = self.token.clone();
        match self.send(Method::Get, &url, &token, None).await? {
            (200, v) => Ok(Some(v)),
            (404, _) => Ok(None),
            (status, _) => Err(err(format!("GET {path}: HTTP {status}"))),
        }
    }

    /// Reads from main the `docs/project.toml` of every project `paths`
    /// touches that `policy` hasn't read yet, so it knows each one's plane
    /// (decision 0022). Never from the change. All of them in one GraphQL
    /// request, so a wide change costs one subrequest
    /// ([`ci_gate::planes`]); only if that fails, up to
    /// [`ci_gate::planes::REST_FALLBACK_MAX`] one by one. A file main
    /// doesn't have puts the project in the strictest plane.
    pub async fn load_planes(
        &mut self,
        policy: &mut ci_gate::policy::Policy,
        paths: &[String],
    ) -> Result<()> {
        let projects = policy.unread_projects(paths);
        if projects.is_empty() {
            return Ok(());
        }
        let body = ci_gate::planes::github_query(&self.repo, &projects).map_err(|e| err(e.0))?;
        let url = format!("{}/graphql", self.api);
        let token = self.token.clone();
        let read = match self.send(Method::Post, &url, &token, Some(&body)).await? {
            (200, answer) => ci_gate::planes::github_files(&projects, &answer).map_err(|e| e.0),
            (status, _) => Err(format!("GraphQL: HTTP {status}")),
        };
        let files = match read {
            Ok(files) => files,
            Err(why) if projects.len() <= ci_gate::planes::REST_FALLBACK_MAX => {
                worker::console_log!("plane files: {why}; reading {} one by one", projects.len());
                self.planes_one_by_one(&projects).await?
            }
            Err(why) => {
                return Err(err(format!(
                    "could not read the plane of {} projects from main: {why}",
                    projects.len()
                )));
            }
        };
        for (project, text) in files {
            policy
                .set_project_file(&project, text.as_deref())
                .map_err(|e| err(e.0))?;
        }
        Ok(())
    }

    async fn planes_one_by_one(
        &mut self,
        projects: &[String],
    ) -> Result<Vec<ci_gate::planes::File>> {
        let mut out = vec![];
        for project in projects {
            let file = ci_gate::policy::project_file(project);
            let text = match self
                .get_or_none(&format!("contents/{file}?ref=main"))
                .await?
            {
                None => None,
                Some(f) => {
                    let content = f.get("content").and_then(Value::as_str).unwrap_or("");
                    let bytes = crate::app::b64_decode(content).map_err(err)?;
                    Some(String::from_utf8(bytes).map_err(err)?)
                }
            };
            out.push((project.clone(), text));
        }
        Ok(out)
    }

    /// Subrequests left in this run's budget.
    pub fn remaining_calls(&self) -> u32 {
        MAX_CALLS.saturating_sub(self.calls)
    }

    /// A write to `repos/<repo>/<path>`; `Err` on any status but 2xx.
    pub async fn write(&mut self, method: Method, path: &str, body: &Value) -> Result<Value> {
        let url = format!("{}/repos/{}/{path}", self.api, self.repo);
        let token = self.token.clone();
        let (status, v) = self.send(method, &url, &token, Some(body)).await?;
        if !(200..300).contains(&status) {
            return Err(err(format!("{path}: HTTP {status}")));
        }
        Ok(v)
    }

    /// DELETE `repos/<repo>/<path>`, treating 404 as already removed.
    pub async fn delete_ignore_404(&mut self, path: &str) -> Result<()> {
        let url = format!("{}/repos/{}/{path}", self.api, self.repo);
        let token = self.token.clone();
        match self.send(Method::Delete, &url, &token, None).await? {
            (200..300 | 404, _) => Ok(()),
            (status, _) => Err(err(format!("DELETE {path}: HTTP {status}"))),
        }
    }

    /// Every page of a list, up to `max` pages of 100.
    pub async fn pages(&mut self, path: &str, max: u32) -> Result<Vec<Value>> {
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

    /// Whether every GitHub check run on `sha` passed (1 subrequest).
    /// `Err` is a reason to wait.
    /// The `bool` says whether a check run is still going.
    pub async fn checks_on(
        &mut self,
        sha: &str,
    ) -> Result<std::result::Result<(), (String, bool)>> {
        let runs = self
            .get(&format!("commits/{sha}/check-runs?per_page=100"))
            .await?;
        Ok(checks_green(&runs).map_err(|w| (w, crate::hub::checks_running(&runs))))
    }

    /// Whether the open pull request `number` is green at `sha`. A change of
    /// documents only gets no CI (`ci_gate::ci_paths`), so when CI never ran,
    /// this reads which files changed (2 more subrequests, or more past 100
    /// files). Any doubt, such as a push while reading, waits for CI.
    pub async fn change_green(&mut self, number: u64, sha: &str) -> Result<bool> {
        let runs = self
            .get(&format!("commits/{sha}/check-runs?per_page=100"))
            .await?;
        if checks_green(&runs).is_ok() {
            return Ok(true);
        }
        if !crate::hub::ci_never_ran(&runs) || crate::hub::checks_green_without_ci(&runs).is_err() {
            return Ok(false);
        }
        let files = self
            .pages(&format!("pulls/{number}/files"), crate::hub::FILE_PAGES)
            .await?;
        // Read after the files, so they are this head's.
        let detail = self.get(&format!("pulls/{number}")).await?;
        Ok(crate::hub::gets_no_ci(&detail, sha, &files))
    }

    /// GitHub's main (1 subrequest).
    pub async fn main_sha(&mut self) -> Result<String> {
        let r = self.get("git/ref/heads/main").await?;
        r.pointer("/object/sha")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| err("GitHub's main has no SHA"))
    }

    /// The installation token, for a gate job to push with. It lives an
    /// hour and has only the permissions `sign_in_with` asked for.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Subrequests this client has made, for the run's shared budget.
    pub fn calls(&self) -> u32 {
        self.calls
    }
}

/// Layer 3 of "Guarding main without rulesets" (`forge/docs/plans/2026-12-private-github.md`):
/// preserves an unlanded `stray_sha` on `refs/heads/stray/<short>` and resets
/// `refs/heads/main` back to `ledger_main` using the `jimhillr-gate` GitHub App.
pub async fn restore_stray_main(env: &Env, plan: &crate::coord::StrayRestore) -> Result<String> {
    let mut hub = Hub::sign_in_with(env, json!({"contents": "write", "metadata": "read"})).await?;
    let create_url = format!("{}/repos/{}/git/refs", hub.api, hub.repo);
    let create_body = json!({
        "ref": format!("refs/heads/{}", plan.backup_branch),
        "sha": plan.stray_sha,
    });
    let tok = hub.token.clone();
    let (create_status, _) = hub
        .send(Method::Post, &create_url, &tok, Some(&create_body))
        .await?;
    if !(200..300).contains(&create_status) && create_status != 422 {
        return Err(err(format!(
            "creating {} failed: HTTP {create_status}",
            plan.backup_branch
        )));
    }
    let reset_url = format!("{}/repos/{}/git/refs/heads/main", hub.api, hub.repo);
    let reset_body = json!({
        "sha": plan.ledger_main,
        "force": true,
    });
    let (reset_status, _) = hub
        .send(Method::Patch, &reset_url, &tok, Some(&reset_body))
        .await?;
    if !(200..300).contains(&reset_status) {
        return Err(err(format!(
            "resetting main to {} failed: HTTP {reset_status}",
            plan.ledger_main
        )));
    }
    Ok(format!(
        "saved stray {} to {} and restored github main to {}",
        plan.stray_sha, plan.backup_branch, plan.ledger_main
    ))
}
