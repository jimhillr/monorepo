//! The gate coordinator on Workers (forge plan
//! 2026-11-two-forges-no-primary.md, phase 2): one Durable Object,
//! `Coordinator`, holds the state in `coord.rs`, and a cron every minute
//! reads one forge (GitLab on even minutes, GitHub on odd ones, so each run
//! has its own 50 subrequests) and hands it the snapshot.
//!
//! Dry run (`COORD_LIVE` not `1`): it follows the main today's merger
//! lands, hands out no lease and writes to neither forge. Live, a gate job
//! proven by its OIDC token takes leases with `POST /v1/lease` and reports
//! with `POST /v1/report`, and landed PRs and MRs are closed with a note.
//! `GET /v1/coordinator` shows its state.

use serde_json::{Value, json};
use worker::{
    Context, DurableObject, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result,
    State, console_log, durable_object,
};

use ci_gate::policy::Policy;

use crate::coord::{self, Approval, Next, Seen, Snapshot};
use crate::decide::{GateInputs, Note, gate_rules, standing_approvals};
use crate::forge_events::Heard;
use crate::front;
use crate::github_glue::Hub;
use crate::hub::{
    counted_approvals, has_candidate_approval, human_approvals, is_merged, same_project_branch,
    same_repo_branch,
};

/// Changes read closely per run on each forge; the rest wait for a later
/// run (rotated by the minute).
const READ_PER_RUN: usize = 5;
/// How long after its last update a pull request is read first.
const RECENT_MS: i64 = 10 * 60 * 1000;
const GITLAB_MAX_CALLS: u32 = 42;
/// About what reading one GitLab change costs (detail, notes, versions,
/// the head version, one plane read and its pipeline), so a run skips a
/// change it can't finish instead of failing it halfway.
const GITLAB_CALLS_PER_CHANGE: u32 = 8;
/// About what reading one GitHub change costs (checks, reviews, detail,
/// files, commit, one plane read, label events, and for a change with no CI
/// its files and detail).
const GITHUB_CALLS_PER_CHANGE: u32 = 12;
const KEY: &str = "state";

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn now_ms() -> i64 {
    worker::Date::now().as_millis() as i64
}

/// Minutes since the epoch, which pick whose turn it is to be read.
fn minute_now() -> u64 {
    worker::Date::now().as_millis() / 60_000
}

#[durable_object(alarm)]
pub struct Coordinator {
    state: State,
    env: Env,
}

impl DurableObject for Coordinator {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    /// Internal only: reached through the `COORDINATOR` binding, never the
    /// public Worker route.
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let body: Option<Value> = if req.method() == Method::Post {
            Some(req.json().await?)
        } else {
            None
        };
        match self.handle(req.method(), &req.path(), body).await? {
            Some(v) => Response::from_json(&v),
            None => Response::error("not found", 404),
        }
    }

    /// Continuous landing: an alarm is set whenever a lease for the
    /// coordinator is ready (see [`Self::handle`]), and each alarm is a
    /// fresh invocation with its own 50 subrequests, so landings follow
    /// one another without waiting for a cron. Errors are logged, not
    /// returned, so a failing forge isn't retried by the alarm's own
    /// backoff on top of the lease's.
    async fn alarm(&self) -> Result<Response> {
        if let Err(e) = crate::land_glue::run(&crate::land_glue::Coord::Here(self)).await {
            console_log!("landing alarm failed: {e}");
        }
        Response::ok("landed")
    }
}

impl Coordinator {
    pub(crate) fn env(&self) -> &Env {
        &self.env
    }

    /// One coordinator call: `None` for an unknown route. After any call
    /// that leaves a lease ready for the coordinator itself, it makes sure
    /// an alarm will land it right away.
    pub(crate) async fn handle(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Option<Value>> {
        let storage = self.state.storage();
        // The event hub's own note, kept apart from the gate's state.
        if let (Method::Post, Some(b)) = (&method, &body)
            && let Some(v) = crate::forge_events_glue::object(&storage, path, b).await?
        {
            return Ok(Some(v));
        }
        let mut st: coord::State = match storage.get::<String>(KEY).await? {
            Some(t) => serde_json::from_str(&t).map_err(err)?,
            None => coord::State {
                follow: true,
                ..coord::State::default()
            },
        };
        // COORD_LIVE=1 is phase 3: leases go out and the merger stops its
        // own merges. Anything else is the dry run, following main.
        st.follow = !live(&self.env);
        st.push_self = live(&self.env) && push_self(&self.env);
        let now = now_ms();
        let mut notes: Vec<String> = vec![];
        // Break-glass (forge merger README): a reviewed deploy names the one
        // hand-written main to adopt.
        if let Ok(a) = self.env.var("ADOPT_MAIN") {
            notes.extend(st.adopt(&a.to_string()));
        }
        let mut out = json!({});
        let v = body.unwrap_or(Value::Null);
        // A failed landing waits for the cron to retry, so a forge that
        // keeps refusing can't chain alarms back to back.
        let mut failed = false;
        match (method, path) {
            (Method::Get, "/state") => return Ok(Some(serde_json::to_value(&st).map_err(err)?)),
            (Method::Post, "/observe") => {
                let snap: Snapshot = serde_json::from_value(v).map_err(err)?;
                notes.extend(st.observe(snap, now));
            }
            (Method::Post, "/failed") => st.read_failed(s(&v, "forge"), now),
            (Method::Post, "/lease") => match st.hand_out(s(&v, "runner"), now) {
                Ok(l) => {
                    notes.push(format!(
                        "lease {} ({:?} {} onto {}) to {}",
                        l.lease_id, l.kind, l.head_sha, l.main_sha, l.runner
                    ));
                    out["lease"] = serde_json::to_value(&l).map_err(err)?;
                }
                Err(why) => out["why"] = why.into(),
            },
            (Method::Post, "/report") => {
                let r: coord::Report = serde_json::from_value(v).map_err(err)?;
                failed = r.error.is_some();
                match st.report(r) {
                    Ok(n) => notes.extend(n),
                    Err(why) => {
                        failed = true;
                        out["refused"] = why.into();
                    }
                }
            }
            (Method::Get, "/parity") => {
                let problems = st.parity(now);
                out["parity"] = if problems.is_empty() {
                    "ok"
                } else {
                    "diverged"
                }
                .into();
                out["problems"] = problems.into();
                out["ledger"] = st.main.clone().into();
                out["forge_main"] = serde_json::to_value(&st.forge_main).map_err(err)?;
            }
            (Method::Get, "/wanted") => {
                out["wanted"] = st.wanted().into();
            }
            (Method::Get, "/closing") => {
                st.rearm_page(now);
                out["page"] = serde_json::to_value(st.to_page(now)).map_err(err)?;
                out["closing"] = serde_json::to_value(st.to_close_now()).map_err(err)?;
                out["alert"] = serde_json::to_value(st.to_alert()).map_err(err)?;
                out["refuse"] = serde_json::to_value(st.to_refuse()).map_err(err)?;
                out["stacked"] = serde_json::to_value(st.to_tell_stacked()).map_err(err)?;
                out["lfs"] = serde_json::to_value(st.to_tell_lfs()).map_err(err)?;
                out["blocked"] = serde_json::to_value(st.to_tell_blocked()).map_err(err)?;
                out["stopped"] = st.stopped.clone().into();
            }
            (Method::Get, "/lfs-held") => {
                let turn = minute_now() / 2;
                // A read: it stores nothing and sets no alarm.
                return Ok(Some(json!({ "held": st.lfs_held(turn) })));
            }
            // A read, like the one above.
            (Method::Get, "/unpublished") => {
                return Ok(Some(json!({ "landings": st.unpublished() })));
            }
            (Method::Post, "/gate-landed") => {
                return Ok(Some(json!({ "landed": st.gate_landed(s(&v, "sha")) })));
            }
            (Method::Post, "/landing") => {
                let carried = serde_json::from_value(v["carried"].clone()).map_err(err)?;
                let lease = v["lease_id"].as_u64().unwrap_or_default();
                if let Err(why) = st.about_to_land(lease, s(&v, "sha"), carried, now) {
                    out["refused"] = why.into();
                }
            }
            (Method::Post, "/published") => st.published(s(&v, "sha")),
            (Method::Post, "/lfs-asked") => {
                let hold: Option<crate::lfs::Hold> =
                    serde_json::from_value(v["hold"].clone()).map_err(err)?;
                notes.extend(st.lfs_asked(s(&v, "head"), hold, now));
            }
            (Method::Post, "/told-lfs") => st.told_lfs(s(&v, "head")),
            (Method::Post, "/told-blocked") => st.told_blocked(s(&v, "head")),
            (Method::Post, "/git-wait") => {
                let until = v["until_ms"].as_i64().unwrap_or(now);
                st.wait_for_git(until, s(&v, "why"));
                notes.push(format!("git rate limited: no leases until {until} ms"));
            }
            (Method::Post, "/closed") => st.closed(s(&v, "forge"), s(&v, "reference")),
            (Method::Post, "/refused") => {
                st.refused(s(&v, "forge"), s(&v, "reference"), s(&v, "login"));
            }
            (Method::Post, "/told-stacked") => {
                st.told_stacked(s(&v, "forge"), s(&v, "reference"), s(&v, "head"));
            }
            (Method::Post, "/take-stray-restore") => {
                out["restore"] =
                    serde_json::to_value(st.take_stray_restore(s(&v, "forge"))).map_err(err)?;
            }
            (Method::Post, "/alerted") => st.alerted(s(&v, "forge"), s(&v, "reference")),
            (Method::Post, "/paged") => st.page_done(s(&v, "forge"), s(&v, "reference")),
            _ => return Ok(None),
        }
        let mut wake = false;
        match st.next(now) {
            Next::Wait(why) => notes.push(format!("wait: {why}")),
            Next::Stopped(why) => notes.push(format!("stopped: {why}")),
            // Landed by this object's alarm when push_self, else taken by
            // a gate job with POST /v1/lease (only when live).
            Next::Dispatch(l) => {
                wake = coord::lands_here(&st, &l) && !failed;
                notes.push(format!(
                    "{}lease {} is ready ({:?} {} onto {}) for {} to push to {}",
                    if st.follow { "dry run: " } else { "" },
                    l.lease_id,
                    l.kind,
                    l.head_sha,
                    l.main_sha,
                    l.runner,
                    l.forges.join(", ")
                ));
            }
        }
        storage
            .put(KEY, serde_json::to_string(&st).map_err(err)?)
            .await?;
        // An alarm that is running counts as unset, so a report from inside
        // the landing alarm schedules the next one: landings chain while
        // the queue has work, and stop when it's empty.
        if wake && storage.get_alarm().await?.is_none() {
            storage.set_alarm(0).await?;
            notes.push("alarm set to land it now".into());
        }
        for n in &notes {
            console_log!("coordinator: {n}");
        }
        out["notes"] = notes.into();
        Ok(Some(out))
    }
}

pub(crate) async fn call_do(
    env: &Env,
    method: Method,
    path: &str,
    body: Option<&Value>,
) -> Result<Response> {
    let stub = env
        .durable_object("COORDINATOR")?
        .id_from_name("main")?
        .get_stub()?;
    let mut init = RequestInit::new();
    init.with_method(method);
    if let Some(b) = body {
        let h = Headers::new();
        h.set("Content-Type", "application/json")?;
        init.with_headers(h);
        init.with_body(Some(b.to_string().into()));
    }
    stub.fetch_with_request(Request::new_with_init(
        &format!("https://coordinator{path}"),
        &init,
    )?)
    .await
}

/// `GET /v1/coordinator`: the ledger, lease, queue and health, read only.
pub async fn state(env: &Env) -> Result<Response> {
    let mut r = call_do(env, Method::Get, "/state", None).await?;
    let body = r.text().await?;
    let h = Headers::new();
    h.set("Content-Type", "application/json")?;
    h.set("Cache-Control", "no-store")?;
    Ok(Response::ok(body)?.with_headers(h))
}

/// `GET /v1/parity`: 200 when both forges' mains match the ledger (or
/// trail it only briefly), 503 with the problems otherwise, for an uptime
/// or eval check to alert on. Reads only the coordinator's state.
pub async fn parity(env: &Env) -> Result<Response> {
    let mut r = call_do(env, Method::Get, "/parity", None).await?;
    let v: Value = r.json().await?;
    let status = if s(&v, "parity") == "ok" { 200 } else { 503 };
    let h = Headers::new();
    h.set("Content-Type", "application/json")?;
    h.set("Cache-Control", "no-store")?;
    Ok(Response::from_json(&v)?.with_status(status).with_headers(h))
}

/// One cron run: read one forge and hand the snapshot to the coordinator.
pub async fn tick(env: &Env) -> Result<()> {
    let minute = minute_now();
    let forge = if minute.is_multiple_of(2) {
        "gitlab"
    } else {
        "github"
    };
    if forge == "github" && !crate::github_glue::enabled(env) {
        return Ok(());
    }
    let snap = if forge == "gitlab" {
        gitlab_snapshot(env, minute).await
    } else {
        github_snapshot(env, minute, None).await
    };
    let (path, body) = match snap {
        Ok(s) => ("/observe", serde_json::to_value(s).map_err(err)?),
        Err(e) => {
            console_log!("coordinator: reading {forge} failed: {e}");
            ("/failed", json!({ "forge": forge }))
        }
    };
    call_do(env, Method::Post, path, Some(&body)).await?;
    if forge == "github" && path == "/observe" {
        let mut r = call_do(
            env,
            Method::Post,
            "/take-stray-restore",
            Some(&json!({ "forge": "github" })),
        )
        .await?;
        if let Ok(v) = r.json::<Value>().await
            && let Some(plan) = v
                .get("restore")
                .and_then(|x| serde_json::from_value::<coord::StrayRestore>(x.clone()).ok())
        {
            let live = env.var("DRY_RUN").is_ok_and(|d| d.to_string() == "0")
                && env.var("COORD_PUSH").is_ok_and(|p| p.to_string() == "1");
            if live {
                match crate::github_glue::restore_stray_main(env, &plan).await {
                    Ok(msg) => console_log!("coordinator: {msg}"),
                    Err(e) => console_log!("coordinator: stray main restore failed: {e}"),
                }
            } else {
                console_log!(
                    "coordinator: dry-run would save stray {} to {} and reset github main to {}",
                    plan.stray_sha,
                    plan.backup_branch,
                    plan.ledger_main
                );
            }
        }
    }
    Ok(())
}

/// The `n` items to read this run, starting at a different one each minute.
pub(crate) fn rotate<T: Clone>(items: &[T], minute: u64, n: usize) -> Vec<T> {
    coord::pick(items, |_| false, minute / 2, n)
}

pub(crate) struct GitLab {
    base: String,
    /// GraphQL endpoint, for reading many files in one request.
    graphql: String,
    /// The project's full path, such as `jim.hill.r/monorepo`.
    path: String,
    token: String,
    calls: u32,
}

impl GitLab {
    pub(crate) fn new(env: &Env) -> Result<Self> {
        let api = env.var("GITLAB_API")?.to_string();
        Ok(Self {
            base: format!("{api}/projects/{}", env.var("PROJECT_ID")?),
            graphql: format!("{}/api/graphql", api.trim_end_matches("/api/v4")),
            path: env
                .var("GITLAB_PROJECT_PATH")
                .map_or_else(|_| "jim.hill.r/monorepo".into(), |v| v.to_string()),
            token: env.secret("MERGE_TOKEN")?.to_string(),
            calls: 0,
        })
    }

    /// The same, for the token's own account in place of the project.
    pub(crate) fn account(env: &Env) -> Result<Self> {
        let mut own = Self::new(env)?;
        own.base = format!("{}/user", env.var("GITLAB_API")?);
        Ok(own)
    }

    /// `path` under the project; an empty one is the project itself.
    fn url(&self, path: &str) -> String {
        if path.is_empty() {
            return self.base.clone();
        }
        format!("{}/{path}", self.base)
    }

    /// A write (POST or PUT) with an optional JSON body; `Err` on any
    /// status but 2xx.
    pub(crate) async fn write(
        &mut self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value> {
        if self.calls >= GITLAB_MAX_CALLS {
            return Err(err("subrequest budget used"));
        }
        self.calls += 1;
        let h = Headers::new();
        h.set("PRIVATE-TOKEN", &self.token)?;
        let mut init = RequestInit::new();
        init.with_method(method);
        if let Some(b) = body {
            h.set("Content-Type", "application/json")?;
            init.with_body(Some(wasm_bindgen::JsValue::from_str(&b.to_string())));
        }
        init.with_headers(h);
        let req = Request::new_with_init(&self.url(path), &init)?;
        let mut r = Fetch::Request(req).send().await?;
        let code = r.status_code();
        let text = r.text().await.unwrap_or_default();
        if !(200..300).contains(&code) {
            return Err(err(format!(
                "write {}: {code} {}",
                path.split('?').next().unwrap_or(path),
                text.chars().take(200).collect::<String>()
            )));
        }
        Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    pub(crate) async fn get_text(&mut self, path: &str) -> Result<String> {
        self.get_text_or_none(path).await?.ok_or_else(|| {
            err(format!(
                "GET {}: 404",
                path.split('?').next().unwrap_or(path)
            ))
        })
    }

    /// A GET's body, or `None` on a 404.
    pub(crate) async fn get_text_or_none(&mut self, path: &str) -> Result<Option<String>> {
        if self.calls >= GITLAB_MAX_CALLS {
            return Err(err("subrequest budget used"));
        }
        self.calls += 1;
        let h = Headers::new();
        h.set("PRIVATE-TOKEN", &self.token)?;
        let mut init = RequestInit::new();
        init.with_method(Method::Get).with_headers(h);
        let req = Request::new_with_init(&self.url(path), &init)?;
        let mut r = Fetch::Request(req).send().await?;
        match r.status_code() {
            200 => Ok(Some(r.text().await?)),
            404 => Ok(None),
            code => Err(err(format!(
                "GET {}: {code}",
                path.split('?').next().unwrap_or(path)
            ))),
        }
    }

    /// Reads from main the `docs/project.toml` of every project `paths`
    /// touches that `policy` hasn't read yet (decision 0022), never from
    /// the change. All of them in one GraphQL request
    /// ([`ci_gate::planes`]); only if that fails, up to
    /// [`ci_gate::planes::REST_FALLBACK_MAX`] one by one. A file main
    /// doesn't have puts the project in the strictest plane.
    pub(crate) async fn load_planes(
        &mut self,
        policy: &mut Policy,
        paths: &[String],
    ) -> Result<()> {
        let projects = policy.unread_projects(paths);
        if projects.is_empty() {
            return Ok(());
        }
        let files = match self.planes_at_once(&projects).await {
            Ok(files) => files,
            Err(why) if projects.len() <= ci_gate::planes::REST_FALLBACK_MAX => {
                console_log!("plane files: {why}; reading {} one by one", projects.len());
                let mut out = vec![];
                for project in &projects {
                    let file = ci_gate::policy::project_file(project).replace('/', "%2F");
                    let text = self
                        .get_text_or_none(&format!("repository/files/{file}/raw?ref=main"))
                        .await?;
                    out.push((project.clone(), text));
                }
                out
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

    async fn planes_at_once(&mut self, projects: &[String]) -> Result<Vec<ci_gate::planes::File>> {
        let body = ci_gate::planes::gitlab_query(&self.path, projects).map_err(|e| err(e.0))?;
        if self.calls >= GITLAB_MAX_CALLS {
            return Err(err("subrequest budget used"));
        }
        self.calls += 1;
        let h = Headers::new();
        h.set("Authorization", &format!("Bearer {}", self.token))?;
        h.set("Content-Type", "application/json")?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(h)
            .with_body(Some(wasm_bindgen::JsValue::from_str(&body.to_string())));
        let mut r = Fetch::Request(Request::new_with_init(&self.graphql, &init)?)
            .send()
            .await?;
        if r.status_code() != 200 {
            return Err(err(format!("GraphQL: HTTP {}", r.status_code())));
        }
        let answer: Value = serde_json::from_str(&r.text().await?).map_err(err)?;
        ci_gate::planes::gitlab_files(projects, &answer).map_err(|e| err(e.0))
    }

    /// Subrequests left in this run's budget.
    pub(crate) fn remaining_calls(&self) -> u32 {
        GITLAB_MAX_CALLS.saturating_sub(self.calls)
    }

    pub(crate) async fn get(&mut self, path: &str) -> Result<Value> {
        serde_json::from_str(&self.get_text(path).await?).map_err(err)
    }

    pub(crate) async fn list(&mut self, path: &str) -> Result<Vec<Value>> {
        Ok(self
            .get(path)
            .await?
            .as_array()
            .cloned()
            .unwrap_or_default())
    }
}

async fn gitlab_snapshot(env: &Env, minute: u64) -> Result<Snapshot> {
    let mut gl = GitLab::new(env)?;
    let owner = env.var("PROJECT_OWNER").ok().map(|v| v.to_string());
    let main = gl.get("repository/branches/main").await?;
    let main_sha = main
        .pointer("/commit/id")
        .and_then(Value::as_str)
        .ok_or_else(|| err("GitLab's main has no SHA"))?
        .to_string();
    let open = gl
        .list("merge_requests?state=opened&target_branch=main&per_page=100")
        .await?;
    let open_heads: Vec<String> = open.iter().map(|m| s(m, "sha").to_string()).collect();
    let approved = gl
        .list("merge_requests?state=opened&target_branch=main&wip=no&approved_by_ids=Any&per_page=100&order_by=created_at&sort=asc")
        .await?;
    let withdrawn = crate::withdrawn::gitlab_not_up(&open, &approved);
    let mut changes = vec![];
    if !approved.is_empty() {
        let mut policy = Policy::parse(
            &gl.get_text("repository/files/standards%2Freviewers.toml/raw?ref=main")
                .await?,
        )
        .map_err(|e| err(e.0))?;
        let members = gl.list("members/all?per_page=100").await?;
        for m in rotate(&approved, minute, READ_PER_RUN) {
            if gl.remaining_calls() < GITLAB_CALLS_PER_CHANGE {
                console_log!(
                    "coordinator: gitlab !{}: skipped, {} subrequests left of this run's budget (it needs about {GITLAB_CALLS_PER_CHANGE}); read next run",
                    m["iid"],
                    gl.remaining_calls()
                );
                continue;
            }
            match gitlab_change(&mut gl, &mut policy, &members, owner.as_deref(), &m).await {
                Ok(c) => changes.push(c),
                Err(e) => console_log!("coordinator: gitlab !{}: {e}", m["iid"]),
            }
        }
    }
    Ok(Snapshot {
        forge: "gitlab".into(),
        main_sha,
        changes,
        open: open_heads,
        refs: open
            .iter()
            .map(|m| (s(m, "sha").to_string(), format!("!{}", m["iid"])))
            .collect(),
        withdrawn,
    })
}

async fn gitlab_change(
    gl: &mut GitLab,
    policy: &mut Policy,
    members: &[Value],
    owner: Option<&str>,
    m: &Value,
) -> Result<Seen> {
    let iid = m.get("iid").and_then(Value::as_u64).unwrap_or(0);
    let detail = gl.get(&format!("merge_requests/{iid}")).await?;
    let sha = s(&detail, "sha").to_string();
    let raw_notes = gl
        .list(&format!(
            "merge_requests/{iid}/notes?per_page=100&sort=desc&order_by=created_at"
        ))
        .await?;
    let notes: Vec<Note> = serde_json::from_value(Value::Array(raw_notes.clone())).map_err(err)?;
    let versions = gl.list(&format!("merge_requests/{iid}/versions")).await?;
    let verdict = match ci_gate::gitlab::newest_version(&versions, &sha) {
        Some(v) => {
            let version = gl
                .get(&format!("merge_requests/{iid}/versions/{v}"))
                .await?;
            // A diff too big to list fails in the rules, so read what it lists.
            let paths = ci_gate::gitlab::touched_paths(&version).unwrap_or_default();
            gl.load_planes(policy, &paths).await?;
            gate_rules(
                policy,
                &sha,
                &GateInputs {
                    mr: &detail,
                    versions: &versions,
                    version: &version,
                    notes: &raw_notes,
                    members,
                    owner,
                },
            )
        }
        None => Err(format!("!{iid} never showed {sha} as its head")),
    };
    let checks_ok = match detail.get("head_pipeline") {
        Some(p) if s(p, "sha") == sha => {
            let id = p.get("id").and_then(Value::as_u64).unwrap_or(0);
            gl.list(&format!("pipelines/{id}/bridges"))
                .await?
                .iter()
                .any(|b| s(b, "name").starts_with("checks") && s(b, "status") == "success")
        }
        _ => false,
    };
    let commit = gl.get(&format!("repository/commits/{sha}")).await?;
    let label_events = if front::labelled(m) {
        gl.list(&format!(
            "merge_requests/{iid}/resource_label_events?per_page=100"
        ))
        .await?
    } else {
        vec![]
    };
    let mut seen = Seen {
        forge: "gitlab".into(),
        reference: format!("!{iid}"),
        url: s(&detail, "web_url").into(),
        title: s(&detail, "title").into(),
        head_sha: sha,
        author_name: s(&commit, "author_name").into(),
        author_email: s(&commit, "author_email").into(),
        approvals: standing_approvals(&notes)
            .into_iter()
            .map(|(name, login, at)| Approval {
                forge: "gitlab".into(),
                login,
                name,
                at,
            })
            .collect(),
        checks_ok,
        verdict,
        co_authors: coord::co_authors(s(&commit, "message")),
        // The MR pipeline that moving the branch would start skips a
        // gate-built head (.gitlab-ci.yml, forge decision 0018).
        branch: same_project_branch(&detail),
        front: None,
        front_refused: None,
    };
    apply_mark(&mut seen, policy, "gitlab", &label_events);
    Ok(seen)
}

/// Heads approved on a forge but not yet seen green (`coord::State::wanted`);
/// empty when the coordinator can't say, so the read just rotates.
async fn wanted(env: &Env) -> Vec<String> {
    let Ok(mut r) = call_do(env, Method::Get, "/wanted", None).await else {
        return vec![];
    };
    r.json::<Value>()
        .await
        .ok()
        .and_then(|v| serde_json::from_value(v["wanted"].clone()).ok())
        .unwrap_or_default()
}

async fn github_snapshot(env: &Env, minute: u64, must: Option<String>) -> Result<Snapshot> {
    let mut hub = Hub::sign_in(env).await?;
    let main_sha = hub.main_sha().await?;
    let pulls = hub
        .get("pulls?state=open&base=main&sort=created&direction=asc&per_page=100")
        .await?;
    let pulls = pulls.as_array().cloned().unwrap_or_default();
    let open: Vec<String> = pulls
        .iter()
        .filter_map(|p| p.pointer("/head/sha").and_then(Value::as_str))
        .map(str::to_string)
        .collect();
    let refs = pulls
        .iter()
        .filter_map(|p| {
            let h = p.pointer("/head/sha").and_then(Value::as_str)?;
            Some((h.to_string(), format!("#{}", p.get("number")?)))
        })
        .collect();
    let mut changes = vec![];
    let mut policy: Option<Policy> = None;
    let mut collaborators: Option<Vec<String>> = None;
    let wanted = wanted(env).await;
    // A review, a push or a label moves `updated_at`, so a pull request
    // approved in the last few minutes is read on the next run instead of
    // waiting its turn in the rotation (2026-12-05: up to 20 minutes with
    // 50 open pull requests).
    let recent = coord::rfc3339(now_ms() - RECENT_MS);
    let first = |p: &Value| {
        p.pointer("/head/sha")
            .and_then(Value::as_str)
            .is_some_and(|h| wanted.iter().any(|w| w == h))
            || p.get("updated_at")
                .and_then(Value::as_str)
                .is_some_and(|u| coord::recently(u, &recent))
            // A front mark is read on every poll, so it takes effect at once.
            || front::labelled(p)
    };
    // Drafts never land, so reads go to the pull requests that can.
    let ready: Vec<Value> = pulls
        .iter()
        .filter(|p| !p.get("draft").and_then(Value::as_bool).unwrap_or(false))
        .cloned()
        .collect();
    // The pull request a webhook is about is read first, whatever the
    // rotation says (2026-12-09: an approval read 3 seconds later was left
    // out of a full window of recently updated pull requests).
    let is_must = |p: &Value| {
        must.as_deref()
            .is_some_and(|m| p.pointer("/head/sha").and_then(Value::as_str) == Some(m))
    };
    let mut reads: Vec<Value> = ready.iter().filter(|p| is_must(p)).cloned().collect();
    let others: Vec<Value> = ready.iter().filter(|p| !is_must(p)).cloned().collect();
    reads.extend(coord::pick(
        &others,
        first,
        minute / 2,
        READ_PER_RUN.saturating_sub(reads.len()),
    ));
    for p in reads {
        let number = p.get("number").and_then(Value::as_u64).unwrap_or(0);
        if hub.remaining_calls() < GITHUB_CALLS_PER_CHANGE {
            console_log!(
                "coordinator: github #{number}: skipped, {} subrequests left of this run's budget (it needs about {GITHUB_CALLS_PER_CHANGE}); read next run",
                hub.remaining_calls()
            );
            continue;
        }
        match github_change(&mut hub, &mut policy, &mut collaborators, &p).await {
            Ok(c) => changes.push(c),
            Err(e) => console_log!("coordinator: github #{number}: {e}"),
        }
    }
    Ok(Snapshot {
        forge: "github".into(),
        main_sha,
        changes,
        open,
        refs,
        withdrawn: crate::withdrawn::github_drafts(&pulls),
    })
}

/// `standards/reviewers.toml` from main, read once per run.
async fn load_policy<'a>(hub: &mut Hub, policy: &'a mut Option<Policy>) -> Result<&'a Policy> {
    if policy.is_none() {
        let f = hub
            .get("contents/standards/reviewers.toml?ref=main")
            .await?;
        let bytes = crate::app::b64_decode(s(&f, "content")).map_err(err)?;
        let text = String::from_utf8(bytes).map_err(err)?;
        *policy = Some(Policy::parse(&text).map_err(|e| err(e.0))?);
    }
    policy
        .as_ref()
        .ok_or_else(|| err("standards/reviewers.toml was not read"))
}

/// Records what a `merge-next` label means on this change.
fn apply_mark(seen: &mut Seen, policy: &Policy, host: &str, events: &[Value]) {
    match front::mark(policy, host, events) {
        front::Mark::Front(f) => seen.front = Some(f),
        front::Mark::Refused { login } => seen.front_refused = Some(login),
        front::Mark::None => {}
    }
}

pub(crate) async fn github_change(
    hub: &mut Hub,
    policy: &mut Option<Policy>,
    collaborators: &mut Option<Vec<String>>,
    p: &Value,
) -> Result<Seen> {
    let number = p.get("number").and_then(Value::as_u64).unwrap_or(0);
    let sha = p
        .pointer("/head/sha")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let checks_ok = hub.change_green(number, &sha).await?;
    let reviews = hub.pages(&format!("pulls/{number}/reviews"), 2).await?;
    let to_approvals = |list: Vec<(String, String, String)>| -> Vec<Approval> {
        list.into_iter()
            .map(|(name, login, at)| Approval {
                forge: "github".into(),
                login,
                name,
                at,
            })
            .collect()
    };
    let approvals = human_approvals(&reviews, &sha);
    let mut seen = Seen {
        forge: "github".into(),
        reference: format!("#{number}"),
        url: s(p, "html_url").into(),
        title: s(p, "title").into(),
        head_sha: sha.clone(),
        author_name: String::new(),
        author_email: String::new(),
        approvals: to_approvals(approvals),
        checks_ok,
        verdict: Err("no approval on the head".into()),
        co_authors: vec![],
        branch: same_repo_branch(p),
        front: None,
        front_refused: None,
    };
    // One extra read, only for a labelled pull request: who added it.
    if front::labelled(p) {
        let events = hub.pages(&format!("issues/{number}/events"), 3).await?;
        apply_mark(
            &mut seen,
            load_policy(hub, policy).await?,
            "github",
            &events,
        );
    }
    if !has_candidate_approval(&reviews, &sha, policy.as_ref()) {
        return Ok(seen);
    }
    load_policy(hub, policy).await?;
    if !has_candidate_approval(&reviews, &sha, policy.as_ref()) {
        return Ok(seen);
    }
    if collaborators.is_none() {
        let c = hub
            .pages("collaborators?permission=push&affiliation=all", 1)
            .await?
            .iter()
            .filter(|u| s(u, "type") == "User")
            .map(|u| s(u, "login").to_string())
            .collect();
        *collaborators = Some(c);
    }
    let detail = hub.get(&format!("pulls/{number}")).await?;
    let files = hub
        .pages(&format!("pulls/{number}/files"), crate::hub::FILE_PAGES)
        .await?;
    if let Some(pol) = policy.as_mut() {
        hub.load_planes(pol, &ci_gate::github::listed_paths(&files))
            .await?;
    }
    let commit = hub.get(&format!("commits/{sha}")).await?;
    seen.author_name = commit
        .pointer("/commit/author/name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .into();
    seen.author_email = commit
        .pointer("/commit/author/email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .into();
    seen.co_authors = coord::co_authors(
        commit
            .pointer("/commit/message")
            .and_then(Value::as_str)
            .unwrap_or(""),
    );
    if let Some(pol) = policy.as_ref() {
        seen.verdict = ci_gate::github::decide(
            pol,
            &sha,
            std::slice::from_ref(&detail),
            &reviews,
            &files,
            collaborators.as_deref().unwrap_or(&[]),
        )
        .map_err(|e| e.0);
        let include_auto = seen.verdict.is_ok()
            && ci_gate::github::is_auto_review_eligible(pol, &detail, &reviews, &files);
        seen.approvals = to_approvals(counted_approvals(&reviews, &sha, pol, include_auto));
    }
    Ok(seen)
}

/// Forge decision 0007 is on: `COORD_PUSH` is `1`, so the coordinator
/// lands leases itself (`crate::land_glue`) rather than a gate job on CI.
/// It counts only when `COORD_LIVE` is on too.
pub fn push_self(env: &Env) -> bool {
    env.var("COORD_PUSH")
        .is_ok_and(|v| v.to_string().trim() == "1")
}

/// Phase 3 is on: `COORD_LIVE` is `1`.
pub fn live(env: &Env) -> bool {
    env.var("COORD_LIVE")
        .is_ok_and(|v| v.to_string().trim() == "1")
}

fn json_response(status: u16, body: &Value) -> Result<Response> {
    let h = Headers::new();
    h.set("Content-Type", "application/json")?;
    h.set("Cache-Control", "no-store")?;
    Ok(Response::ok(body.to_string())?
        .with_status(status)
        .with_headers(h))
}

/// The gate job's OIDC token names its forge, or the request is refused.
async fn gate_job(env: &Env, req: &Request) -> Result<std::result::Result<&'static str, Response>> {
    match crate::oidc_glue::verify(env, req).await? {
        Ok(forge) => Ok(Ok(forge)),
        Err(why) => {
            console_log!("coordinator: refused a gate job request: {why}");
            Ok(Err(json_response(401, &json!({ "error": why }))?))
        }
    }
}

/// `POST /v1/lease`: a gate job asks for work. 200 with the lease and a
/// one-hour push token for GitHub, or 204 when there is nothing for it.
pub async fn lease(env: &Env, req: Request) -> Result<Response> {
    let forge = match gate_job(env, &req).await? {
        Ok(f) => f,
        Err(r) => return Ok(r),
    };
    if !live(env) {
        return Ok(Response::empty()?.with_status(204));
    }
    // Minted before the lease is taken, so a failed mint never strands one.
    let hub = Hub::sign_in_with(env, json!({"contents": "write", "metadata": "read"})).await?;
    let mut r = call_do(
        env,
        Method::Post,
        "/lease",
        Some(&json!({ "runner": forge })),
    )
    .await?;
    let mut v: Value = r.json().await?;
    if v.get("lease").is_none_or(Value::is_null) {
        return Ok(Response::empty()?.with_status(204));
    }
    v["github_token"] = hub.token().into();
    if let Some(o) = v.as_object_mut() {
        o.remove("notes");
    }
    json_response(200, &v)
}

/// `POST /v1/report`: the gate job's report on its lease.
pub async fn report(env: &Env, mut req: Request) -> Result<Response> {
    if let Err(r) = gate_job(env, &req).await? {
        return Ok(r);
    }
    let body: Value = req.json().await?;
    let mut r = call_do(env, Method::Post, "/report", Some(&body)).await?;
    let v: Value = r.json().await?;
    let status = if v.get("refused").is_some() { 409 } else { 200 };
    json_response(status, &v)
}

/// `POST /v1/webhooks/github`: the jimhillr-gate App's webhook. A verified
/// event that can make a change ready ([`crate::hook::worth_a_read`]) runs a
/// GitHub read now, as the odd-minute cron would, and the coordinator's
/// alarm lands what is ready within seconds. Off (404) until the Worker
/// has the secret `GITHUB_WEBHOOK_SECRET`; 401 for a bad signature.
///
/// What it says also goes to the event hub ([`crate::forge_events_glue`]),
/// beside this work and never in its way: a review or a close at once, a
/// finished check after the gate's own reads of GitHub.
pub async fn webhook(env: &Env, ctx: &Context, mut req: Request) -> Result<Response> {
    let Ok(secret) = env.secret("GITHUB_WEBHOOK_SECRET") else {
        return Response::error("webhooks are off", 404);
    };
    let sig = req.headers().get("X-Hub-Signature-256")?;
    let event = req.headers().get("X-GitHub-Event")?.unwrap_or_default();
    let body = req.bytes().await?;
    if !crate::hook::verified(&secret.to_string(), &body, sig.as_deref()) {
        return Response::error("bad signature", 401);
    }
    let payload: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let mut later = None;
    match crate::forge_events_glue::hear(env, &event, &payload) {
        Some(check @ Heard::Check(_)) => later = Some(check),
        Some(done) => ctx.wait_until(crate::forge_events_glue::tell(env.clone(), done)),
        None => {}
    }
    let answer = act_on(env, &event, &payload).await;
    if let Some(check) = later {
        ctx.wait_until(crate::forge_events_glue::tell(env.clone(), check));
    }
    answer
}

/// The gate's own work for a verified webhook.
async fn act_on(env: &Env, event: &str, payload: &Value) -> Result<Response> {
    // The relay keeps claude/* PR state and checks from these, so threads
    // stop reading GitHub for status. Also in dry run: it writes nothing
    // to a forge.
    crate::relay_feed_glue::forward(env, event, payload).await;
    if !live(env) {
        return Ok(Response::empty()?.with_status(204));
    }
    let mut handled = false;
    if let Some(ev) = crate::pr_summary::parse_event(event, payload) {
        if let Err(e) = post_pr_summary(env, &ev).await {
            console_log!("coordinator: PR summary for #{} failed: {e}", ev.number);
        }
        handled = true;
    }
    if let Some(ev) = crate::human_review::trigger(event, payload) {
        handled = true;
        if let Err(e) = handle_human_review(env, ev.number).await {
            console_log!("human-review: #{}: failed: {e}", ev.number);
        }
    }
    if let Some(ev) = crate::pr_cleanup::parse_event(event, payload) {
        handled = true;
        if let Err(e) = cleanup_pr_caches(env, &ev).await {
            console_log!("pr-cleanup: #{}: failed: {e}", ev.number);
        }
    }
    if !crate::hook::worth_a_read(event, payload) {
        return Ok(Response::empty()?.with_status(if handled { 202 } else { 204 }));
    }
    console_log!("coordinator: webhook {event}: reading github now");
    let minute = minute_now();
    let must = crate::hook::head_of(event, payload);
    let (path, body) = match github_snapshot(env, minute, must).await {
        Ok(s) => ("/observe", serde_json::to_value(s).map_err(err)?),
        Err(e) => {
            console_log!("coordinator: reading github failed: {e}");
            ("/failed", json!({ "forge": "github" }))
        }
    };
    call_do(env, Method::Post, path, Some(&body)).await?;
    Ok(Response::empty()?.with_status(202))
}

/// Deletes GitHub Actions caches scoped strictly to `refs/pull/<n>/merge`
/// when a PR closes (replaces `pull-request-closed-cleanup.yml`).
async fn cleanup_pr_caches(env: &Env, ev: &crate::pr_cleanup::ClosedEvent) -> Result<()> {
    if !crate::github_glue::enabled(env) {
        return Ok(());
    }
    let mut hub = Hub::sign_in_with(env, json!({"actions": "write", "metadata": "read"})).await?;
    let list = hub
        .get(&format!("actions/caches?ref={}&per_page=100", ev.git_ref))
        .await?;
    let ids = crate::pr_cleanup::matching_cache_ids(&list, &ev.git_ref);
    let mut deleted = 0usize;
    for id in ids.into_iter().take(30) {
        hub.delete_ignore_404(&format!("actions/caches/{id}"))
            .await?;
        deleted += 1;
    }
    console_log!("pr-cleanup: #{}: deleted {deleted} cache(s)", ev.number);
    Ok(())
}

/// Evaluates PR-001 (`crate::pr_summary`) and posts the `PR summary` check run
/// directly from the Worker (0 GitHub Actions minutes).
async fn post_pr_summary(env: &Env, ev: &crate::pr_summary::SummaryEvent) -> Result<()> {
    let mut gh = Hub::sign_in_with(
        env,
        json!({"checks": "write", "pull_requests": "read", "metadata": "read"}),
    )
    .await?;
    let files = gh
        .pages(
            &format!("pulls/{}/files", ev.number),
            crate::hub::FILE_PAGES,
        )
        .await?;
    let changed: Vec<String> = files
        .iter()
        .filter(|f| s(f, "status") != "removed")
        .map(|f| s(f, "filename").to_string())
        .filter(|p| !p.is_empty())
        .collect();
    let result = crate::pr_summary::check_description(&ev.body, &changed);
    let body = crate::pr_summary::check_run_payload(&ev.head_sha, &result);
    gh.write(Method::Post, "check-runs", &body).await?;
    console_log!(
        "coordinator: posted PR summary for #{} ({})",
        ev.number,
        result.title
    );
    Ok(())
}

/// Evaluates PR-004 (`human-review` label) for one open GitHub pull request
/// and adds or removes the label to match the verdict.
async fn handle_human_review(env: &Env, number: u64) -> Result<()> {
    if !crate::github_glue::enabled(env) {
        return Ok(());
    }
    let mut hub = Hub::sign_in_with(
        env,
        json!({"contents": "read", "pull_requests": "write", "metadata": "read"}),
    )
    .await?;
    let pr = hub.get(&format!("pulls/{number}")).await?;
    if s(&pr, "state") != "open" {
        return Ok(());
    }
    let body = s(&pr, "body");
    let author = pr
        .pointer("/user/login")
        .and_then(Value::as_str)
        .unwrap_or("");
    let author_association = s(&pr, "author_association");
    let head = pr
        .pointer("/head/sha")
        .and_then(Value::as_str)
        .unwrap_or("");
    let base = pr
        .pointer("/base/sha")
        .and_then(Value::as_str)
        .unwrap_or("");
    let labels: Vec<String> = pr
        .get("labels")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|l| l.get("name").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let files = hub
        .pages(&format!("pulls/{number}/files"), crate::hub::FILE_PAGES)
        .await?;
    let paths: Vec<String> = files
        .iter()
        .flat_map(|f| {
            // Both names of a moved file, so one can't move out of a rule.
            ["filename", "previous_filename"]
                .into_iter()
                .filter_map(|key| f.get(key).and_then(Value::as_str))
                .map(str::to_string)
        })
        .collect();
    let cost_files: Vec<String> = paths
        .iter()
        .filter(|p| crate::human_review::is_cost_file(p))
        .cloned()
        .collect();
    let mut must_reqs = Vec::new();
    let (read, unread) = crate::human_review::requirements_files(&paths);
    for path in read {
        let before = read_file_at(&mut hub, path, base).await?;
        let after = read_file_at(&mut hub, path, head).await?;
        must_reqs.extend(crate::human_review::changed_must_requirements(
            path, &before, &after,
        ));
    }
    must_reqs.extend(unread.into_iter().cloned());
    must_reqs.sort();
    must_reqs.dedup();
    let preliminary = crate::human_review::reasons(&must_reqs, &cost_files, body, &labels);
    let human_author = crate::human_review::is_human(author)
        && crate::human_review::is_collaborator(Some(author_association));
    let reviews: Vec<crate::human_review::Review> = if !preliminary.is_empty() && !human_author {
        let raw = hub.pages(&format!("pulls/{number}/reviews"), 3).await?;
        raw.into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect()
    } else {
        Vec::new()
    };
    let decision = crate::human_review::decide(&crate::human_review::Input {
        must_reqs: &must_reqs,
        cost_files: &cost_files,
        body,
        labels: &labels,
        author,
        author_association,
        head,
        reviews: &reviews,
    });
    let has_label = labels.iter().any(|l| l == crate::human_review::LABEL);
    if decision.want_label && !has_label {
        hub.write(
            Method::Post,
            &format!("issues/{number}/labels"),
            &json!({ "labels": [crate::human_review::LABEL] }),
        )
        .await?;
    } else if !decision.want_label && has_label {
        hub.delete_ignore_404(&format!(
            "issues/{number}/labels/{}",
            crate::human_review::LABEL
        ))
        .await?;
    }
    console_log!("human-review: #{number}: {}", decision.line);
    Ok(())
}

async fn read_file_at(hub: &mut Hub, path: &str, git_ref: &str) -> Result<String> {
    if git_ref.is_empty() {
        return Ok(String::new());
    }
    let Some(file) = hub
        .get_or_none(&format!("contents/{path}?ref={git_ref}"))
        .await?
    else {
        return Ok(String::new());
    };
    let content = file.get("content").and_then(Value::as_str).unwrap_or("");
    let bytes = crate::app::b64_decode(content).map_err(err)?;
    String::from_utf8(bytes).map_err(err)
}

/// Closes landed changes that are still open, and says on an approved
/// change why it isn't landing (merges are stopped, a conflict with main and
/// the like; live only, on the closing minutes): at most 3 a run, each a note and, for a landed one, a
/// close. `true` when there was anything to do.
pub async fn close_landed(env: &Env) -> Result<bool> {
    let mut r = call_do(env, Method::Get, "/closing", None).await?;
    let v: Value = r.json().await?;
    let closing: Vec<(String, String, String)> =
        serde_json::from_value(v["closing"].clone()).unwrap_or_default();
    let alert: Vec<(String, String)> =
        serde_json::from_value(v["alert"].clone()).unwrap_or_default();
    let stopped = s(&v, "stopped").to_string();
    let refuse: Vec<(String, String, String)> =
        serde_json::from_value(v["refuse"].clone()).unwrap_or_default();
    // (forge, reference, note, close it, the coordinator route to record it,
    // who added a refused label)
    let mut items: Vec<(String, String, String, bool, &str, String)> = closing
        .into_iter()
        .map(|(forge, reference, sha)| {
            let note = format!(
                "Landed on main as {sha} by the gate, the same commit on GitHub and GitLab.\n\n---\n_Generated by the jimhillr-gate coordinator_"
            );
            (forge, reference, note, true, "/closed", String::new())
        })
        .collect();
    items.extend(alert.into_iter().map(|(forge, reference)| {
        (
            forge,
            reference,
            stop_note(&stopped),
            false,
            "/alerted",
            String::new(),
        )
    }));
    // The page goes first: it is the one Jim must see.
    let page: Option<(String, String, String)> =
        serde_json::from_value(v["page"].clone()).unwrap_or_default();
    if let Some((forge, reference, why)) = page {
        let login = env
            .var("PAGE_LOGIN")
            .map_or_else(|_| "jimhillr".to_string(), |v| v.to_string());
        let note = page_note(&why, &login);
        items.insert(0, (forge, reference, note, false, "/paged", String::new()));
    }
    items.extend(refuse.into_iter().map(|(forge, reference, login)| {
        let note = front::refusal_note(&login);
        (forge, reference, note, false, "/refused", login)
    }));
    let stacked: Vec<(String, String, String, Vec<String>)> =
        serde_json::from_value(v["stacked"].clone()).unwrap_or_default();
    // The head rides in the last slot; the record call sends it as `head`.
    items.extend(stacked.into_iter().map(|(forge, reference, head, lower)| {
        let note = crate::stack::stacked_note(&lower);
        (forge, reference, note, false, "/told-stacked", head)
    }));
    let lfs: Vec<(String, String, String, String)> =
        serde_json::from_value(v["lfs"].clone()).unwrap_or_default();
    items.extend(
        lfs.into_iter().map(|(forge, reference, head, note)| {
            (forge, reference, note, false, "/told-lfs", head)
        }),
    );
    let blocked: Vec<(String, String, String, String)> =
        serde_json::from_value(v["blocked"].clone()).unwrap_or_default();
    items.extend(blocked.into_iter().map(|(forge, reference, head, note)| {
        (forge, reference, note, false, "/told-blocked", head)
    }));
    if items.is_empty() {
        return Ok(false);
    }
    let mut gl = GitLab::new(env)?;
    let mut hub: Option<Hub> = None;
    for (forge, reference, note, close, done, login) in items.into_iter().take(3) {
        if forge == "gitlab" {
            let iid = reference.trim_start_matches('!');
            gl.write(
                Method::Post,
                &format!("merge_requests/{iid}/notes"),
                Some(&json!({ "body": note })),
            )
            .await?;
            // With SHOW_MERGED the landing push moved the branch too, so
            // GitLab already shows the MR merged: note it, don't close it.
            let merged = close && is_merged(&gl.get(&format!("merge_requests/{iid}")).await?);
            if close && !merged {
                gl.write(
                    Method::Put,
                    &format!("merge_requests/{iid}"),
                    Some(&json!({ "state_event": "close" })),
                )
                .await?;
            }
        } else {
            if hub.is_none() {
                hub = Some(
                    Hub::sign_in_with(env, json!({"pull_requests": "write", "metadata": "read"}))
                        .await?,
                );
            }
            let Some(h) = hub.as_mut() else { break };
            let n = reference.trim_start_matches('#');
            // With SHOW_MERGED the landing push moved the branch too, so
            // GitHub already shows the pull request merged: note it, and
            // don't close it (a merged pull request can't be closed).
            let merged = close && is_merged(&h.get(&format!("pulls/{n}")).await?);
            h.write(
                Method::Post,
                &format!("issues/{n}/comments"),
                &json!({ "body": note }),
            )
            .await?;
            if close && !merged {
                h.write(
                    Method::Patch,
                    &format!("pulls/{n}"),
                    &json!({ "state": "closed" }),
                )
                .await?;
            }
        }
        call_do(
            env,
            Method::Post,
            done,
            Some(&json!({ "forge": forge, "reference": reference, "login": login, "head": login })),
        )
        .await?;
        console_log!("coordinator: {done} {forge} {reference}");
    }
    Ok(true)
}

/// The page that the gate is broken: a mention, so GitHub Mobile notifies
/// the person on call (operate decision 0002's pager) on GitHub, or GitLab's
/// to-do and email on GitLab.
#[must_use]
pub fn page_note(why: &str, login: &str) -> String {
    format!(
        "@{login} **The merge gate is broken: an approved change has waited \
         {} minutes or more without landing.**\n\n\
         {why}.\n\n\
         Follow the break-glass runbook \
         reliability/docs/runbooks/break-glass-gate-stopped.md; the state is at \
         https://jimhillr-forge-merger.jim-hill-r.workers.dev/v1/coordinator. \
         This page is sent once per outage.\n\n\
         ---\n_Generated by the jimhillr-gate coordinator_",
        coord::PAGE_AFTER_MS / 60_000
    )
}

/// What a held-up pull request or MR is told when merges stop.
#[must_use]
pub fn stop_note(why: &str) -> String {
    format!(
        "**The merge gate is stopped, so this approved change can't land yet.**\n\n\
         Why: {why}\n\n\
         Nothing lands on either forge until a person clears the stop. See \
         \"The gate coordinator\" in forge/merger/README.md; the state is at \
         https://jimhillr-forge-merger.jim-hill-r.workers.dev/v1/coordinator. \
         This approval still counts once merges start again.\n\n\
         ---\n_Generated by the jimhillr-gate coordinator_"
    )
}
