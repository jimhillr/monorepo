//! GitHub App 3 (`jimhillr-reviewer-app`) HTTP client for Cloudflare Workers.
//!
//! Mints a 1-hour installation token via WebCrypto RS256 (`crypto.subtle`),
//! reads PR metadata, changed files, check runs, commit statuses, reviews, and
//! `standards/reviewers.toml` from `main`, and posts `APPROVE` reviews pinned
//! to `commit_id`. Never logs keys or tokens.

use ci_gate::policy::Policy;
use serde_json::{Value, json};
use worker::js_sys::{self, Array, Object, Promise, Reflect, Uint8Array};
use worker::wasm_bindgen::{JsCast, JsValue};
use worker::wasm_bindgen_futures::JsFuture;
use worker::{Env, Fetch, Headers, Method, Request, RequestInit, Result};

use crate::app;
use crate::rules::PullRequestInput;

/// Workers Free allows 50 subrequests per invocation; keep a safety margin.
const MAX_CALLS: u32 = 45;

const USER_AGENT: &str = "jimhillr-forge-reviewer";

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

fn js(e: JsValue) -> worker::Error {
    err(format!("{e:?}"))
}

#[expect(
    clippy::disallowed_methods,
    reason = "looks up a WebCrypto function by name on the global crypto.subtle"
)]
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

/// Signs the App's RS256 JWT using WebCrypto (`crypto.subtle`).
#[expect(
    clippy::disallowed_methods,
    reason = "sets fields on an object it just made, for WebCrypto"
)]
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

/// Authenticated GitHub API client scoped to one invocation and one repository.
pub struct GitHubClient {
    api: String,
    repo: String,
    token: String,
    calls: u32,
}

impl GitHubClient {
    /// Mints a 1-hour installation token as `jimhillr-reviewer-app` (2 subrequests).
    pub async fn sign_in(env: &Env, app_key_pem: &str) -> Result<Self> {
        let var = |k: &str, d: &str| env.var(k).map_or_else(|_| d.into(), |v| v.to_string());
        let app_id: u64 = env
            .var("GITHUB_APP_ID")
            .map_err(|_| err("GITHUB_APP_ID var is not set"))?
            .to_string()
            .trim()
            .parse()
            .map_err(|_| err("GITHUB_APP_ID is not a valid integer"))?;

        let mut client = Self {
            api: var("GITHUB_API", "https://api.github.com"),
            repo: var("GITHUB_REPO", "jimhillr/monorepo"),
            token: String::new(),
            calls: 0,
        };

        let jwt = app_jwt(app_id, app_key_pem).await?;
        let inst_url = format!("{}/repos/{}/installation", client.api, client.repo);
        let (status, inst) = client.send_json(Method::Get, &inst_url, &jwt, None).await?;
        let Some(installation_id) = inst.get("id").and_then(Value::as_u64) else {
            return Err(err(format!(
                "reviewer App is not installed on {}: HTTP {status}",
                client.repo
            )));
        };

        let repo_name = client
            .repo
            .split('/')
            .nth(1)
            .ok_or_else(|| err("GITHUB_REPO must be owner/repo"))?
            .to_string();
        let body = json!({
            "repositories": [repo_name],
            "permissions": {
                "contents": "read",
                "pull_requests": "write",
                "checks": "read",
                "statuses": "read",
                "metadata": "read",
            }
        });
        let tok_url = format!(
            "{}/app/installations/{installation_id}/access_tokens",
            client.api
        );
        let (status, tok) = client
            .send_json(Method::Post, &tok_url, &jwt, Some(&body))
            .await?;
        let Some(token) = tok.get("token").and_then(Value::as_str) else {
            return Err(err(format!(
                "could not mint installation token: HTTP {status}"
            )));
        };
        client.token = token.to_string();
        Ok(client)
    }

    pub fn remaining_calls(&self) -> u32 {
        MAX_CALLS.saturating_sub(self.calls)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "calls the GitHub API with the reviewer App's token"
    )]
    async fn send_raw(
        &mut self,
        method: Method,
        url: &str,
        auth: &str,
        accept: &str,
        body: Option<&Value>,
    ) -> Result<(u16, String)> {
        if self.calls >= MAX_CALLS {
            return Err(err("subrequest budget exhausted"));
        }
        self.calls += 1;
        let headers = Headers::new();
        headers.set("Authorization", &format!("Bearer {auth}"))?;
        headers.set("Accept", accept)?;
        headers.set("X-GitHub-Api-Version", "2022-11-28")?;
        headers.set("User-Agent", USER_AGENT)?;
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
            return Err(err("GitHub rate limit reached; stopping invocation"));
        }
        Ok((status, text))
    }

    async fn send_json(
        &mut self,
        method: Method,
        url: &str,
        auth: &str,
        body: Option<&Value>,
    ) -> Result<(u16, Value)> {
        let (status, text) = self
            .send_raw(method, url, auth, "application/vnd.github+json", body)
            .await?;
        let val = serde_json::from_str(&text).unwrap_or(Value::String(text));
        Ok((status, val))
    }

    async fn get_repo_json(&mut self, path: &str) -> Result<Value> {
        let url = format!("{}/repos/{}/{path}", self.api, self.repo);
        let token = self.token.clone();
        let (status, val) = self.send_json(Method::Get, &url, &token, None).await?;
        if status != 200 {
            return Err(err(format!("GET {path}: HTTP {status}")));
        }
        Ok(val)
    }

    /// Reads and parses `standards/reviewers.toml` from `main` (never from the PR branch).
    pub async fn fetch_policy_from_main(&mut self) -> Result<Policy> {
        let url = format!(
            "{}/repos/{}/contents/standards/reviewers.toml?ref=main",
            self.api, self.repo
        );
        let token = self.token.clone();
        let (status, text) = self
            .send_raw(
                Method::Get,
                &url,
                &token,
                "application/vnd.github.raw+json",
                None,
            )
            .await?;
        if status != 200 {
            return Err(err(format!(
                "GET standards/reviewers.toml@main: HTTP {status}"
            )));
        }
        Policy::parse(&text).map_err(|e| err(e.0))
    }

    /// Reads from `main` (never the PR branch) the `docs/project.toml` of
    /// every project `files` touches that `policy` hasn't read yet, so it
    /// knows each one's plane (decision 0022). A file main doesn't have
    /// puts the project in the strictest plane.
    pub async fn load_planes(&mut self, policy: &mut Policy, files: &[String]) -> Result<()> {
        let projects = policy.unread_projects(files);
        if projects.is_empty() {
            return Ok(());
        }
        // All of them in one GraphQL request, so a wide PR costs one
        // subrequest (ci_gate::planes).
        let body = ci_gate::planes::github_query(&self.repo, &projects).map_err(|e| err(e.0))?;
        let url = format!("{}/graphql", self.api);
        let token = self.token.clone();
        let (status, answer) = self
            .send_json(Method::Post, &url, &token, Some(&body))
            .await?;
        if status != 200 {
            return Err(err(format!("GraphQL plane read: HTTP {status}")));
        }
        for (project, text) in
            ci_gate::planes::github_files(&projects, &answer).map_err(|e| err(e.0))?
        {
            policy
                .set_project_file(&project, text.as_deref())
                .map_err(|e| err(e.0))?;
        }
        Ok(())
    }

    /// Lists open PRs targeting `main` (up to 100, newest updated first).
    pub async fn list_open_prs(&mut self) -> Result<Vec<Value>> {
        let val = self
            .get_repo_json("pulls?state=open&base=main&sort=updated&direction=desc&per_page=100")
            .await?;
        Ok(val.as_array().cloned().unwrap_or_default())
    }

    /// Fetches full PR detail including `mergeable`, `additions`, and `deletions`.
    pub async fn fetch_pr(&mut self, number: u64) -> Result<PullRequestInput> {
        let raw = self.get_repo_json(&format!("pulls/{number}")).await?;
        PullRequestInput::from_github_json(&raw).map_err(err)
    }

    /// Fetches changed file paths for a PR (up to 2 pages; >100 files will
    /// exceed `MAX_AGENT_FILES` and skip), renames' old names included so a
    /// file moved out of a protected path is still checked.
    pub async fn fetch_pr_files(&mut self, number: u64) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for page in 1..=2 {
            let batch = self
                .get_repo_json(&format!("pulls/{number}/files?per_page=100&page={page}"))
                .await?;
            let Some(arr) = batch.as_array() else {
                return Err(err(format!("PR #{number} files response was not an array")));
            };
            for item in arr {
                for key in ["filename", "previous_filename"] {
                    if let Some(name) = item.get(key).and_then(Value::as_str) {
                        out.push(name.to_string());
                    }
                }
            }
            if arr.len() < 100 {
                break;
            }
        }
        Ok(out)
    }

    pub async fn fetch_check_runs(&mut self, sha: &str) -> Result<Value> {
        self.get_repo_json(&format!("commits/{sha}/check-runs?per_page=100"))
            .await
    }

    pub async fn fetch_combined_status(&mut self, sha: &str) -> Result<Value> {
        self.get_repo_json(&format!("commits/{sha}/status")).await
    }

    /// Fetches a PR's commits, failing closed at 100 or more: one page is
    /// all a generated change may have, so none goes unchecked.
    pub async fn fetch_pr_commits(&mut self, number: u64) -> Result<Vec<Value>> {
        let v = self
            .get_repo_json(&format!("pulls/{number}/commits?per_page=100"))
            .await?;
        let commits = v
            .as_array()
            .cloned()
            .ok_or_else(|| err(format!("PR #{number} commits response was not an array")))?;
        if commits.len() >= 100 {
            return Err(err(format!("PR #{number} has 100 or more commits")));
        }
        Ok(commits)
    }

    pub async fn fetch_reviews(&mut self, number: u64) -> Result<Vec<Value>> {
        let val = self
            .get_repo_json(&format!("pulls/{number}/reviews?per_page=100"))
            .await?;
        Ok(val.as_array().cloned().unwrap_or_default())
    }

    /// Posts an `APPROVE` review pinned to `head_sha`.
    pub async fn approve_pr(&mut self, number: u64, head_sha: &str, body: &str) -> Result<()> {
        let url = format!("{}/repos/{}/pulls/{number}/reviews", self.api, self.repo);
        let token = self.token.clone();
        let payload = json!({
            "event": "APPROVE",
            "commit_id": head_sha,
            "body": body,
        });
        let (status, _) = self
            .send_json(Method::Post, &url, &token, Some(&payload))
            .await?;
        if !(200..300).contains(&status) {
            return Err(err(format!(
                "POST pulls/{number}/reviews failed: HTTP {status}"
            )));
        }
        Ok(())
    }
}
