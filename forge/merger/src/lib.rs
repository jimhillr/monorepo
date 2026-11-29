//! forge merger: the gate's merge step on GitLab (forge decision 0004 and
//! forge/docs/plans/2026-11-gate-merges-on-approval.md). Jim, 2026-11-29:
//! "I want human to only worry about hitting approve ... CI should always be
//! green and agents should merge."
//!
//! Every 5 minutes it walks the open MRs into main and, for each, does at
//! most one thing (see `decide`): rebase it, start `jimhillr-gate` after a
//! new approval, or merge it with `sha=<head>` once GitLab says it is
//! mergeable and the gate passed on that commit. The gate in CI decides who
//! may approve; this Worker never does.
//!
//! It holds the only Maintainer token (`MERGE_TOKEN`, a Wrangler secret Jim
//! sets). Its code calls rebase, play, retry and merge, and nothing else that
//! writes. `DRY_RUN = "1"` logs what it would do and writes nothing.

pub mod decide;

/// The body of `GET /version.json`: what is deployed (deploy/AGENTS.md).
/// `var` reads the `DEPLOY_*` vars that `mise run deploy` passes to
/// `wrangler deploy`; a missing one is empty.
pub fn version_json(var: impl Fn(&str) -> Option<String>) -> String {
    let field = |name: &str| serde_json::Value::String(var(name).unwrap_or_default());
    serde_json::json!({
        "project": field("DEPLOY_PROJECT"),
        "commit": field("DEPLOY_COMMIT"),
        "deployed_at": field("DEPLOY_TIME"),
        "run": field("DEPLOY_RUN"),
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_json_names_the_deploy() {
        let body = super::version_json(|n| (n == "DEPLOY_COMMIT").then(|| "abc".to_string()));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(v["commit"], "abc");
        assert_eq!(v["project"], "");
    }
}

#[cfg(target_arch = "wasm32")]
mod glue {
    use crate::decide::{
        Action, GATE, Job, Mr, Note, decide, gate_verdict, squash_message, standing_approvals,
        triage,
    };
    use serde::de::DeserializeOwned;
    use worker::{
        Env, Fetch, Headers, Method, Request, RequestInit, Response, Result, ScheduleContext,
        ScheduledEvent, console_log, event,
    };

    /// Free plan: 50 subrequests per run. Keep a margin.
    const MAX_CALLS: u32 = 40;
    /// The gate's share of the hourly write budget is 20 (reviewers.toml),
    /// so at most 1 write per 5-minute run, plus room for a rebase.
    const MAX_WRITES: u32 = 2;

    struct Api {
        base: String,
        token: String,
        calls: u32,
        writes: u32,
        dry: bool,
    }

    impl Api {
        async fn call(
            &mut self,
            method: Method,
            path: &str,
            body: Option<&serde_json::Value>,
        ) -> Result<Response> {
            if self.calls >= MAX_CALLS {
                return Err("subrequest budget used".into());
            }
            self.calls += 1;
            let headers = Headers::new();
            headers.set("PRIVATE-TOKEN", &self.token)?;
            let mut init = RequestInit::new();
            if let Some(b) = body {
                headers.set("Content-Type", "application/json")?;
                init.with_body(Some(b.to_string().into()));
            }
            init.with_method(method).with_headers(headers);
            let req = Request::new_with_init(&format!("{}/{}", self.base, path), &init)?;
            Fetch::Request(req).send().await
        }

        async fn get<T: DeserializeOwned>(&mut self, path: &str) -> Result<T> {
            let mut r = self.call(Method::Get, path, None).await?;
            if r.status_code() != 200 {
                return Err(format!("GET {path}: {}", r.status_code()).into());
            }
            r.json().await
        }

        async fn text(&mut self, path: &str) -> Result<String> {
            let mut r = self.call(Method::Get, path, None).await?;
            if r.status_code() != 200 {
                return Err(format!("GET {path}: {}", r.status_code()).into());
            }
            r.text().await
        }

        async fn write(
            &mut self,
            method: Method,
            path: &str,
            body: Option<&serde_json::Value>,
        ) -> Result<bool> {
            if self.writes >= MAX_WRITES {
                console_log!("write budget for this run used; {path} waits");
                return Ok(false);
            }
            self.writes += 1;
            if self.dry {
                console_log!(
                    "DRY_RUN: would {method:?} {path} {}",
                    body.map(|b| b.to_string()).unwrap_or_default()
                );
                return Ok(true);
            }
            let r = self.call(method.clone(), path, body).await?;
            console_log!("{method:?} {path}: {}", r.status_code());
            if r.status_code() == 429 {
                return Err("rate limited: stopping this run".into());
            }
            Ok(r.status_code() < 300)
        }
    }

    #[derive(serde::Deserialize)]
    struct Bridge {
        name: String,
        status: String,
    }

    #[derive(serde::Deserialize)]
    struct MrDetail {
        head_pipeline: Option<PipelineRef>,
        detailed_merge_status: String,
        #[serde(default)]
        has_conflicts: bool,
        /// GitLab's last rebase or merge failure, e.g. "Rebase failed: ...".
        #[serde(default)]
        merge_error: Option<String>,
        #[serde(default)]
        rebase_in_progress: bool,
    }

    #[derive(serde::Deserialize)]
    struct PipelineRef {
        id: u64,
    }

    #[derive(serde::Deserialize)]
    struct Commit {
        message: String,
    }

    /// What one MR means for the rest of the run.
    enum Outcome {
        Done,
        /// Approved and on its way (checks, gate or merge): don't rebase
        /// another MR yet, or the fast-forward queue rebases twice.
        InFlight,
        /// Behind main; rebased only when nothing is in flight and it has a
        /// standing human approval, one per run, so CI minutes go only to the
        /// next MR that can merge.
        Behind,
    }

    async fn notes(api: &mut Api, iid: u64) -> Result<Vec<Note>> {
        api.get(&format!(
            "merge_requests/{iid}/notes?per_page=100&sort=desc&order_by=created_at"
        ))
        .await
    }

    #[derive(serde::Deserialize)]
    struct Approvals {
        approved_by: Vec<ApprovedBy>,
    }

    #[derive(serde::Deserialize)]
    struct ApprovedBy {
        user: crate::decide::Author,
    }

    /// GitLab's own list of who approves the MR now. Unlike the notes, it
    /// drops approvals that were reset, so it decides whether an MR is worth
    /// any more calls, a rebase or a gate run.
    async fn approved(api: &mut Api, iid: u64) -> Result<bool> {
        let a: Approvals = api.get(&format!("merge_requests/{iid}/approvals")).await?;
        Ok(a.approved_by
            .iter()
            .any(|x| !crate::decide::is_machine(&x.user.username)))
    }

    /// Tell the MR's owner, once, that the merger skips it. Best effort: a
    /// spent write budget or a failed note never stops the queue.
    async fn flag(api: &mut Api, iid: u64, why: &str) -> Result<()> {
        let notes = notes(api, iid).await?;
        if notes
            .iter()
            .any(|n| n.body.starts_with(crate::decide::REBASE_FLAG))
        {
            return Ok(());
        }
        let body = serde_json::json!({ "body": format!(
            "{}\n\n{why}\n\nThe merger skips this MR and moves on. Rebase it onto main or merge main in, and it rejoins the queue.",
            crate::decide::REBASE_FLAG
        ) });
        if let Err(e) = api
            .write(
                Method::Post,
                &format!("merge_requests/{iid}/notes"),
                Some(&body),
            )
            .await
        {
            console_log!("!{iid}: flag note failed: {e}");
        }
        Ok(())
    }

    async fn one(api: &mut Api, mr: &Mr) -> Result<Outcome> {
        let mut mr = mr.clone();
        let mr = &mut mr;
        let mut seen: Option<(Vec<Note>, u64)> = None;
        let mut flight = false;
        let first = triage(mr);
        if let Some(Action::Wait(why)) = &first {
            console_log!("!{}: wait ({why})", mr.iid);
            return Ok(Outcome::Done);
        }
        // One cheap call first: an MR nobody approves needs nothing else.
        if !approved(api, mr.iid).await? {
            console_log!("!{}: wait (no human approval)", mr.iid);
            return Ok(Outcome::Done);
        }
        let action = match first {
            Some(a) => a,
            None => 'look: {
                let detail: MrDetail = api.get(&format!("merge_requests/{}", mr.iid)).await?;
                // The single read has the real status; the list may say "unchecked".
                mr.detailed_merge_status = detail.detailed_merge_status;
                mr.has_conflicts = detail.has_conflicts;
                if mr.detailed_merge_status == "unchecked" || mr.detailed_merge_status == "checking"
                {
                    break 'look Action::Wait("GitLab is still checking".into());
                }
                if let Some(a) = triage(mr) {
                    break 'look a;
                }
                let Some(p) = detail.head_pipeline else {
                    console_log!("!{}: no head pipeline", mr.iid);
                    return Ok(Outcome::Done);
                };
                let notes = notes(api, mr.iid).await?;
                let approved = true;
                let jobs: Vec<Job> = api
                    .get(&format!("pipelines/{}/jobs?per_page=100", p.id))
                    .await?;
                let bridges: Vec<Bridge> = api.get(&format!("pipelines/{}/bridges", p.id)).await?;
                let checks_ok = bridges
                    .iter()
                    .any(|b| b.name.starts_with("checks") && b.status == "success");
                let gate = jobs.iter().find(|j| j.name == GATE);
                if !checks_ok && gate.is_some_and(|g| g.status != "success") {
                    console_log!("!{}: wait (checks not green yet)", mr.iid);
                    return Ok(if approved {
                        Outcome::InFlight
                    } else {
                        Outcome::Done
                    });
                }
                let action = decide(mr, gate, checks_ok, &notes);
                if approved {
                    flight = true;
                }
                if let Some(g) = gate {
                    seen = Some((notes, g.id));
                }
                action
            }
        };
        match action {
            Action::Wait(why) => console_log!("!{}: wait ({why})", mr.iid),
            Action::Rebase => return Ok(Outcome::Behind),
            Action::RunGate { job, retry } => {
                let verb = if retry { "retry" } else { "play" };
                api.write(Method::Post, &format!("jobs/{job}/{verb}"), None)
                    .await?;
            }
            Action::Merge { sha } => {
                // The audit record goes into the commit (decision 0001 point 7):
                // never merge without it.
                let Some((notes, gate_job)) = seen else {
                    return Err("merge without the gate's notes".into());
                };
                let approvals = standing_approvals(&notes);
                if approvals.is_empty() {
                    console_log!("!{}: wait (no standing human approval to record)", mr.iid);
                    return Ok(Outcome::Done);
                }
                let trace = api.text(&format!("jobs/{gate_job}/trace")).await?;
                let commits: Vec<Commit> = api
                    .get(&format!("merge_requests/{}/commits?per_page=100", mr.iid))
                    .await?;
                let messages: Vec<String> = commits.into_iter().map(|c| c.message).collect();
                let message = squash_message(
                    mr,
                    &approvals,
                    gate_job,
                    gate_verdict(&trace).as_deref(),
                    &messages,
                );
                let body = serde_json::json!({
                    "sha": sha,
                    "squash": true,
                    "squash_commit_message": message,
                    "should_remove_source_branch": true,
                });
                api.write(
                    Method::Put,
                    &format!("merge_requests/{}/merge", mr.iid),
                    Some(&body),
                )
                .await?;
            }
        }
        Ok(if flight {
            Outcome::InFlight
        } else {
            Outcome::Done
        })
    }

    async fn run(env: &Env) -> Result<()> {
        let mut api = Api {
            base: format!(
                "{}/projects/{}",
                env.var("GITLAB_API")?,
                env.var("PROJECT_ID")?
            ),
            token: env.secret("MERGE_TOKEN")?.to_string(),
            calls: 0,
            writes: 0,
            dry: env
                .var("DRY_RUN")
                .map(|v| v.to_string() != "0")
                .unwrap_or(true),
        };
        let mut mrs: Vec<Mr> = api
            .get("merge_requests?state=opened&target_branch=main&per_page=100&order_by=created_at&sort=asc")
            .await?;
        // Ready-to-merge MRs first, so a busy queue never starves a merge. The
        // list often says "unchecked", so also start at a different MR each run:
        // the call budget then reaches every MR within a few runs.
        mrs.sort_by_key(|m| (m.detailed_merge_status != "mergeable", m.iid));
        let ready = mrs
            .iter()
            .filter(|m| m.detailed_merge_status == "mergeable")
            .count();
        let rest = mrs.len() - ready;
        if rest > 1 {
            let turn = (worker::Date::now().as_millis() / 300_000) as usize % rest;
            mrs[ready..].rotate_left(turn);
        }
        let mut in_flight = false;
        let mut behind: Vec<u64> = Vec::new();
        for mr in &mrs {
            match one(&mut api, mr).await {
                Ok(Outcome::InFlight) => in_flight = true,
                Ok(Outcome::Behind) => behind.push(mr.iid),
                Ok(Outcome::Done) => {}
                Err(e) => {
                    console_log!("!{}: {e}", mr.iid);
                    if api.calls >= MAX_CALLS || e.to_string().contains("rate limited") {
                        break;
                    }
                }
            }
        }
        // Fast-forward only: rebase just the next approved MR, and only when no
        // other approved MR is already on its way, so each rebase's pipeline is
        // for an MR that merges next.
        behind.sort_unstable();
        if in_flight {
            console_log!("rebase waits: an approved MR is in flight");
        } else {
            // Only approved MRs reach this list (see `one`). An MR that GitLab
            // cannot rebase is skipped and flagged, so it never holds up the
            // MRs behind it.
            for iid in &behind {
                let d: MrDetail = api.get(&format!("merge_requests/{iid}")).await?;
                if d.rebase_in_progress {
                    console_log!("!{iid}: rebase already in progress");
                    break;
                }
                if let Some(why) =
                    crate::decide::rebase_blocked(d.has_conflicts, d.merge_error.as_deref())
                {
                    console_log!(
                        "!{iid}: skip rebase ({why}); its owner must rebase or merge main in"
                    );
                    flag(&mut api, *iid, &why).await?;
                    continue;
                }
                api.write(Method::Put, &format!("merge_requests/{iid}/rebase"), None)
                    .await?;
                break;
            }
        }
        console_log!(
            "run done: {} calls, {} writes, dry={}",
            api.calls,
            api.writes,
            api.dry
        );
        Ok(())
    }

    #[event(scheduled)]
    async fn scheduled(_e: ScheduledEvent, env: Env, _c: ScheduleContext) {
        if let Err(e) = run(&env).await {
            console_log!("merger run failed: {e}");
        }
    }

    /// Health only: the fetch handler never acts, so nobody can trigger writes.
    #[event(fetch)]
    async fn fetch(r: Request, env: Env, _c: worker::Context) -> Result<Response> {
        if r.path() == "/health" {
            return Response::from_json(&serde_json::json!({"status": "ok"}));
        }
        if r.path() == "/version.json" {
            let body = crate::version_json(|n| env.var(n).ok().map(|v| v.to_string()));
            let headers = Headers::new();
            headers.set("Content-Type", "application/json")?;
            headers.set("Cache-Control", "no-store")?;
            return Ok(Response::ok(body)?.with_headers(headers));
        }
        Response::error("not found: the merger runs on its 5-minute cron", 404)
    }
}
