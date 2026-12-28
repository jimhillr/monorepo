//! The coordinator lands a lease itself on Workers (forge decision 0007):
//! takes the lease, reads the head's history, builds the commit, moves main
//! on each forge, and reports. The rules are in [`crate::land`]; this file
//! only talks to the forges.
//!
//! GitLab is spoken to over git's HTTP protocol. GitHub only through its
//! REST API (forge decision 0019, rule 2: no git smart HTTP to github.com
//! from Cloudflare's shared addresses; [`crate::github_api`]): history
//! comes from GitLab when it has the head, objects are made one call each
//! and checked to be git's own IDs, and main moves by a ref call without
//! force.
//!
//! On when `COORD_LIVE` and `COORD_PUSH` are both `1`, from the coordinator's
//! alarm, set as soon as a lease is ready, with the every-2-minutes cron as
//! the backstop. Each run has [`crate::land::SUBREQUESTS`] subrequests: up
//! to [`crate::land::LEASES_PER_RUN`] leases one after another, while a
//! worst-case lease ([`crate::land::LEASE_WORST`]) still fits. A plain
//! landing is about 17 (lease, history, GitHub's main read, commit, the last
//! look at the pull request, ref and branch calls, the note before the
//! push, GitLab's main read and push, report, the event hub), plus the
//! GitHub token once a run.
//!
//! Reads before writes (2026-12-21, #1831): everything a forge lacks is
//! read before any main moves, so a run that can't finish its reads moves
//! nothing. The change's branches move (`SHOW_MERGED`) only once main moved
//! on every forge in the lease, so no forge shows a change merged while
//! another forge's main lacks it.

use futures_util::future::{Either, select};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;
use worker::{Env, Fetch, Headers, Method, Request, RequestInit, Result, console_log};

use crate::changed::{self, Diff};
use crate::coord::{Lease, LeaseKind, RUNNERS, Report, SELF_RUNNER};
use crate::coord_glue::{Coordinator, GitLab, call_do};
use crate::fetch::{Ask, fetch_request, parse_fetch, unpack};
use crate::github_api::{self, Made, Step};
use crate::github_glue::Hub;
use crate::land::{
    AGENT, API_PAGE, Base, HEAD_WAIT_READS, MAIN, Node, Outcome, SUBREQUESTS, WALK_DEPTH, another,
    api_pages, base, basic_auth, before_push, branch_update, header, landing_commit, merge_base,
    nodes, objects, outcome, stopped_short, summary, tree_of, unfinished, update,
};
use crate::signing_glue::for_landing;
use crate::stack::{stack_base, stacked_on};
use crate::trees::{Entry, Merged, merge, parse_tree};
use crate::wire::{
    Id, Kind, Object, Update, hex, parse_advertisement, parse_id, parse_report, push_request,
};
use crate::withdrawn::{self, Withdrawn};

/// Fetch rounds a tree swap may take: one per directory level of the
/// deepest changed path.
const SWAP_ROUNDS: usize = 8;

/// How long a landing's report waits for the list of files it changed.
const CHANGED_PATIENCE: Duration = Duration::from_secs(5);

/// Subrequests this invocation has made (forge HTTP and coordinator calls).
static CALLS: AtomicU32 = AtomicU32::new(0);

pub(crate) fn count() {
    CALLS.fetch_add(1, Ordering::Relaxed);
}

fn calls() -> u32 {
    CALLS.load(Ordering::Relaxed)
}

/// When this invocation last wrote to GitHub, in ms since the epoch.
static LAST_WRITE_MS: AtomicU64 = AtomicU64::new(0);

/// A forge that rate limited this run, with how long it asked us to wait
/// in seconds: the run stops and the coordinator holds leases (see
/// [`crate::coord::State::git_wait`]).
static RATE_LIMITED: std::sync::Mutex<Option<(String, Option<String>)>> =
    std::sync::Mutex::new(None);

fn rate_limited() -> Option<(String, Option<String>)> {
    RATE_LIMITED.lock().ok().and_then(|g| g.clone())
}

fn set_rate_limited(v: Option<(String, Option<String>)>) {
    if let Ok(mut g) = RATE_LIMITED.lock() {
        *g = v;
    }
}

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

fn now_ms() -> u64 {
    worker::Date::now().as_millis()
}

/// One forge: its name and how the gate reaches it.
struct Remote {
    forge: String,
    door: Door,
}

enum Door {
    /// Git over HTTPS (GitLab).
    Git(Git),
    /// The REST API (GitHub).
    Api(Api),
}

/// A forge's git remote.
struct Git {
    forge: String,
    url: String,
    auth: String,
}

impl Git {
    async fn post(&self, service: &str, body: Vec<u8>, v2: bool) -> Result<Vec<u8>> {
        let h = Headers::new();
        h.set("Authorization", &self.auth)?;
        h.set("User-Agent", AGENT)?;
        h.set("Content-Type", &format!("application/x-{service}-request"))?;
        h.set("Accept", &format!("application/x-{service}-result"))?;
        if v2 {
            h.set("Git-Protocol", "version=2")?;
        }
        let mut init = RequestInit::new();
        init.with_method(Method::Post);
        init.with_headers(h);
        let bytes = worker::js_sys::Uint8Array::from(body.as_slice());
        init.with_body(Some(bytes.into()));
        let req = Request::new_with_init(&format!("{}/{service}", self.url), &init)?;
        count();
        let mut r = Fetch::Request(req).send().await?;
        let code = r.status_code();
        let retry_after = r.headers().get("retry-after").ok().flatten();
        let out = r.bytes().await?;
        if code == 429 {
            set_rate_limited(Some((self.forge.clone(), retry_after)));
            return Err(err(format!(
                "{} rate-limited the push or fetch",
                self.forge
            )));
        }
        if !(200..300).contains(&code) && service == "git-upload-pack" {
            return Err(err(format!(
                "{} fetch: {code} {}",
                self.forge,
                String::from_utf8_lossy(&out[..out.len().min(200)])
            )));
        }
        // A refused push (403 with text) reads as a bad report: Failed.
        Ok(out)
    }

    async fn fetch(&self, ask: &Ask<'_>) -> Result<Vec<Object>> {
        let body = fetch_request(ask, AGENT).map_err(err)?;
        let answer = self.post("git-upload-pack", body, true).await?;
        let pack = parse_fetch(&answer).map_err(err)?;
        unpack(&pack).map_err(err)
    }

    /// Main on this forge right now, from its ref advertisement; `None` if
    /// it can't be read.
    async fn main_now(&self) -> Option<String> {
        let h = Headers::new();
        h.set("Authorization", &self.auth).ok()?;
        h.set("User-Agent", AGENT).ok()?;
        let mut init = RequestInit::new();
        init.with_method(Method::Get);
        init.with_headers(h);
        let url = format!("{}/info/refs?service=git-receive-pack", self.url);
        let req = Request::new_with_init(&url, &init).ok()?;
        count();
        let mut r = Fetch::Request(req).send().await.ok()?;
        if r.status_code() != 200 {
            return None;
        }
        let body = r.bytes().await.ok()?;
        parse_advertisement(&body)
            .ok()?
            .into_iter()
            .find(|(name, _)| name == MAIN)
            .map(|(_, id)| hex(&id))
    }

    /// Pushes `u` unless main already says how it ends: at the new commit
    /// (landed) or somewhere else (diverged). With `branch` (`SHOW_MERGED`),
    /// first tries main and the change's branch in one atomic push, so the
    /// forge shows the change merged; if the forge answers that main wasn't
    /// taken, main is pushed alone, exactly as without it. With `last_look`,
    /// nothing is pushed for a change that was pulled back.
    async fn land_one(
        &self,
        u: &Update,
        objects: &[Object],
        branch: Option<&Update>,
        last_look: Option<&LastLook<'_>>,
    ) -> Result<Outcome> {
        let now = self.main_now().await;
        if let Some(o) = before_push(now.as_deref(), &hex(&u.old), &hex(&u.new)) {
            return Ok(o);
        }
        if let Some(l) = last_look
            && let Some(o) = l.stops().await
        {
            return Ok(o);
        }
        if let Some(b) = branch {
            let body = push_request(&[u.clone(), b.clone()], objects, AGENT).map_err(err)?;
            // A failed request may have been applied: leave it to the next
            // run's main read, as for a plain push.
            let answer = self.post("git-receive-pack", body, false).await?;
            let got = outcome(&parse_report(&answer), u);
            if got == Outcome::Landed {
                console_log!("land: {} took main and {} together", self.forge, b.name);
                return Ok(got);
            }
            console_log!(
                "land: {} refused main with {} ({got:?}); pushing main alone",
                self.forge,
                b.name
            );
        }
        self.push(u, objects).await
    }

    async fn push(&self, u: &Update, objects: &[Object]) -> Result<Outcome> {
        let body = push_request(std::slice::from_ref(u), objects, AGENT).map_err(err)?;
        let answer = self.post("git-receive-pack", body, false).await?;
        Ok(outcome(&parse_report(&answer), u))
    }
}

/// GitHub through its REST API, as the gate App (forge decision 0019).
struct Api {
    api: String,
    repo: String,
    token: String,
}

impl Api {
    /// One call. Writes wait until a second after the last one (rule 5). A
    /// limit answer (rule 3) stops this run's calls and holds leases.
    async fn call(&self, method: Method, path: &str, body: Option<&Value>) -> Result<(u16, Value)> {
        if rate_limited().is_some() {
            return Err(err("GitHub limited this run: no more calls to it"));
        }
        // Leave one subrequest for the report.
        if calls() + 1 >= SUBREQUESTS {
            return Err(err(
                "this run's subrequests are used up; the lease is tried again",
            ));
        }
        let write = method != Method::Get;
        if write {
            let since = now_ms().saturating_sub(LAST_WRITE_MS.load(Ordering::Relaxed));
            if since < github_api::PACE_MS {
                worker::Delay::from(Duration::from_millis(github_api::PACE_MS - since)).await;
            }
        }
        let h = Headers::new();
        h.set("Authorization", &format!("Bearer {}", self.token))?;
        h.set("Accept", "application/vnd.github+json")?;
        h.set("X-GitHub-Api-Version", "2022-11-28")?;
        h.set("User-Agent", AGENT)?;
        let mut init = RequestInit::new();
        init.with_method(method.clone());
        if let Some(b) = body {
            h.set("Content-Type", "application/json")?;
            init.with_body(Some(b.to_string().into()));
        }
        init.with_headers(h);
        let url = format!("{}/repos/{}/{path}", self.api, self.repo);
        count();
        let sent = Fetch::Request(Request::new_with_init(&url, &init)?)
            .send()
            .await;
        if write {
            LAST_WRITE_MS.store(now_ms(), Ordering::Relaxed);
        }
        let mut r = sent?;
        let status = r.status_code();
        let header = |k: &str| r.headers().get(k).ok().flatten();
        let retry_after = header("retry-after");
        let remaining = header("x-ratelimit-remaining");
        let reset = header("x-ratelimit-reset");
        let request_id = header("x-github-request-id").unwrap_or_default();
        let text = r.text().await.unwrap_or_default();
        if let Some(wait) = github_api::limit_wait(
            status,
            retry_after.as_deref(),
            remaining.as_deref(),
            reset.as_deref(),
            &text,
            i64::try_from(now_ms() / 1000).unwrap_or(i64::MAX),
        ) {
            console_log!(
                "land: GitHub limit answer {status} to {method:?} {path} (request {request_id}, wait {wait:?} s): {}",
                text.chars().take(200).collect::<String>()
            );
            set_rate_limited(Some(("github".into(), wait.map(|s| s.to_string()))));
            return Err(err(format!("GitHub limited {method:?} {path}")));
        }
        Ok((
            status,
            serde_json::from_str(&text).unwrap_or(Value::String(text)),
        ))
    }

    /// GET; `None` when GitHub has no such thing (404, or 422 for a SHA it
    /// can't find).
    async fn get(&self, path: &str) -> Result<Option<Value>> {
        match self.call(Method::Get, path, None).await? {
            (200, v) => Ok(Some(v)),
            (404 | 422, _) => Ok(None),
            (status, v) => Err(err(format!(
                "GitHub GET {path}: HTTP {status}: {}",
                github_api::message(&v)
            ))),
        }
    }

    /// Where a ref points (`heads/main`), `None` if there is no such ref.
    async fn ref_sha(&self, short: &str) -> Result<Option<String>> {
        Ok(self
            .get(&format!("git/ref/{short}"))
            .await?
            .and_then(|v| v["object"]["sha"].as_str().map(str::to_string)))
    }

    /// Up to [`WALK_DEPTH`] commits of `sha`'s history from GitHub's
    /// commit list, [`API_PAGE`] a call, stopping at a short page; `None`
    /// when GitHub doesn't have `sha`.
    async fn commit_list(&self, sha: &str) -> Result<Option<Vec<Value>>> {
        let mut out = vec![];
        for page in 1..=api_pages() {
            let Some(v) = self
                .get(&format!(
                    "commits?sha={sha}&per_page={API_PAGE}&page={page}"
                ))
                .await?
            else {
                return Ok((page > 1).then_some(out));
            };
            let batch = v
                .as_array()
                .ok_or_else(|| err("GitHub's commit list isn't a list"))?;
            let n = batch.len();
            out.extend(batch.iter().cloned());
            if n < API_PAGE as usize {
                break;
            }
        }
        Ok(Some(out))
    }

    /// Up to [`WALK_DEPTH`] commits of `head`'s history; empty when GitHub
    /// doesn't have it.
    async fn history(&self, head: &str) -> Result<Vec<Node>> {
        match self.commit_list(head).await? {
            Some(list) => github_api::history(&Value::Array(list)).map_err(err),
            None => Ok(vec![]),
        }
    }

    async fn tree_json(&self, id: &Id) -> Result<Value> {
        self.get(&format!("git/trees/{}", hex(id)))
            .await?
            .ok_or_else(|| err(format!("GitHub has no tree {}", hex(id))))
    }

    async fn tree(&self, id: &Id) -> Result<Vec<Entry>> {
        github_api::entries(&self.tree_json(id).await?).map_err(err)
    }

    async fn blob(&self, id: &Id) -> Result<Object> {
        let v = self
            .get(&format!("git/blobs/{}", hex(id)))
            .await?
            .ok_or_else(|| err(format!("GitHub has no file {}", hex(id))))?;
        github_api::blob_object(id, &v).map_err(err)
    }

    /// A commit's tree.
    async fn commit_tree(&self, sha: &str) -> Result<Id> {
        let v = self
            .get(&format!("git/commits/{sha}"))
            .await?
            .ok_or_else(|| err(format!("GitHub has no commit {sha}")))?;
        v["tree"]["sha"]
            .as_str()
            .and_then(|s| parse_id(s).ok())
            .ok_or_else(|| err(format!("GitHub's commit {sha} has no tree")))
    }

    /// Makes each step's object, in order; the first that didn't come out
    /// as planned ends it.
    async fn create(&self, steps: &[Step]) -> Result<Made> {
        for s in steps {
            let (status, v) = self.call(Method::Post, s.path(), Some(&s.body)).await?;
            match github_api::made(status, &v, &s.sha) {
                Made::Same => {}
                Made::Other(got) if !s.fallback.is_empty() => {
                    console_log!(
                        "land: GitHub made tree {got} for {} with files inline; making them one by one",
                        s.sha
                    );
                    for f in &s.fallback {
                        let (status, v) = self.call(Method::Post, f.path(), Some(&f.body)).await?;
                        match github_api::made(status, &v, &f.sha) {
                            Made::Same => {}
                            other => return Ok(other),
                        }
                    }
                }
                other => return Ok(other),
            }
        }
        Ok(Made::Same)
    }

    /// Makes `objects` and moves main from `u.old` to `u.new` without
    /// force, unless main is already there. With `branch` (`SHOW_MERGED`),
    /// the change's branch moves to the landing commit first, while it is
    /// still the approved head, and main second: GitHub marks a pull request
    /// merged only when a push to its base makes its head reachable, never
    /// when its head moves onto a commit main already has (2026-12-22: #1916
    /// landed as 8295c84, its branch moved after main, and it stayed
    /// Closed). If main doesn't take the commit, the branch goes back. With
    /// `last_look`, no ref moves for a change that was pulled back: it comes
    /// after the objects are made, which takes a second each.
    async fn land_one(
        &self,
        u: &Update,
        objects: &[Object],
        branch: Option<&Update>,
        last_look: Option<&LastLook<'_>>,
    ) -> Result<Outcome> {
        let new = hex(&u.new);
        let now = self.ref_sha("heads/main").await.ok().flatten();
        if let Some(o) = before_push(now.as_deref(), &hex(&u.old), &new) {
            return Ok(o);
        }
        let steps = match github_api::plan(objects) {
            Ok(s) => s,
            // GitHub's API can't make these objects as git would: landing
            // the change elsewhere alone would split main.
            Err(why) => return Ok(Outcome::Refused(why)),
        };
        match self.create(&steps).await? {
            Made::Same => {}
            Made::Missing(why) => return Ok(Outcome::Missing(why)),
            Made::Other(got) => {
                return Ok(Outcome::Refused(format!(
                    "GitHub made object {got} where git makes another, and main must match on both forges"
                )));
            }
            Made::Refused(why) => return Ok(Outcome::Refused(why)),
            Made::Failed(why) => return Ok(Outcome::Failed(why)),
        }
        if let Some(l) = last_look
            && let Some(o) = l.stops().await
        {
            return Ok(o);
        }
        let moved = match branch {
            Some(b) if self.move_branch(b).await => {
                self.wait_for_head(b).await;
                Some(b)
            }
            _ => None,
        };
        let answer = self
            .call(
                Method::Patch,
                "git/refs/heads/main",
                Some(&json!({ "sha": new, "force": false })),
            )
            .await;
        let out = match &answer {
            Ok((status, v)) => github_api::ref_outcome(*status, v, &new),
            // No answer: main may have moved anyway. Read it before
            // deciding about the branch; the error still ends this run.
            Err(_) => {
                let now = self.ref_sha("heads/main").await.ok().flatten();
                if now.as_deref() == Some(new.as_str()) {
                    Outcome::Landed
                } else {
                    Outcome::Failed("main's move went unanswered".into())
                }
            }
        };
        if let Some(b) = moved {
            if out == Outcome::Landed {
                console_log!("land: github took main and {} together", b.name);
            } else {
                self.put_branch_back(b).await;
            }
        }
        answer?;
        Ok(out)
    }

    /// Moves the change's branch to the landing commit while it is still
    /// the approved head; a branch that moved on is left as it is, and the
    /// change shows closed. Never stops the landing. True when it moved.
    async fn move_branch(&self, b: &Update) -> bool {
        self.set_branch(&b.name, &hex(&b.old), &hex(&b.new)).await
    }

    /// Waits, up to [`HEAD_WAIT_READS`] reads a second apart, until GitHub's
    /// pull request for the moved branch has the landing commit as its
    /// head: GitHub syncs a pull request's head after the push, and main's
    /// push only marks it merged once that head is the landing commit.
    /// Main moves after the last read either way.
    async fn wait_for_head(&self, b: &Update) {
        let branch = b.name.trim_start_matches("refs/heads/");
        let owner = self.repo.split('/').next().unwrap_or_default();
        let new = hex(&b.new);
        for _ in 0..HEAD_WAIT_READS {
            worker::Delay::from(Duration::from_millis(github_api::PACE_MS)).await;
            let path = format!("pulls?head={owner}:{branch}&state=open&per_page=1");
            match self.get(&path).await {
                Ok(Some(v)) if v.pointer("/0/head/sha").and_then(Value::as_str) == Some(&new) => {
                    return;
                }
                Ok(_) => {}
                Err(e) => {
                    console_log!("land: github {branch}'s pull request not read: {e}");
                    return;
                }
            }
        }
        console_log!("land: github {branch}'s pull request doesn't show {new} yet; moving main");
    }

    /// Main didn't take the landing commit: the branch goes back to the
    /// approved head, if it is still on the landing commit, so the change
    /// stays as it was for the next try.
    async fn put_branch_back(&self, b: &Update) {
        if self.set_branch(&b.name, &hex(&b.new), &hex(&b.old)).await {
            console_log!(
                "land: github main didn't move; {} is back on the approved head",
                b.name
            );
        }
    }

    /// Moves branch `name` (`refs/heads/...`) from `from` to `to`, only
    /// while it is still at `from`.
    async fn set_branch(&self, name: &str, from: &str, to: &str) -> bool {
        let short = name.trim_start_matches("refs/");
        match self.ref_sha(short).await {
            Ok(Some(now)) if now == from => {}
            Ok(now) => {
                console_log!("land: github {name} is at {now:?}, not {from}; left as is");
                return false;
            }
            Err(e) => {
                console_log!("land: github {name} not read: {e}");
                return false;
            }
        }
        let body = json!({ "sha": to, "force": true });
        match self
            .call(Method::Patch, &format!("git/refs/{short}"), Some(&body))
            .await
        {
            Ok((200, _)) => true,
            Ok((status, v)) => {
                console_log!(
                    "land: github kept {name} at {from} ({status}: {})",
                    github_api::message(&v)
                );
                false
            }
            Err(e) => {
                console_log!("land: github {name} not moved: {e}");
                false
            }
        }
    }

    /// What another forge needs to take a commit with tree `root` onto a
    /// main whose tree is `main_root`, which it has: the trees along changed
    /// paths and their new files, read from GitHub and rebuilt as git
    /// objects. Trees and files in `local` (the gate's own, merged ones)
    /// aren't read: GitHub doesn't have them yet. With `pointers_only`, of
    /// the files only those the size of a Git LFS pointer are read.
    async fn missing(
        &self,
        root: Id,
        main_root: Id,
        local: &[Object],
        pointers_only: bool,
    ) -> Result<Vec<Object>> {
        let ours = local;
        let local: HashMap<Id, &Object> = local
            .iter()
            .filter(|o| o.kind == Kind::Tree)
            .map(|o| (o.id(), o))
            .collect();
        let mut out = vec![];
        let mut blobs: Vec<Id> = vec![];
        let mut small: HashSet<Id> = HashSet::new();
        let mut seen: HashSet<Id> = HashSet::new();
        let mut todo = vec![(root, Some(main_root))];
        while let Some((t, old)) = todo.pop() {
            if old == Some(t) || !seen.insert(t) {
                continue;
            }
            let new_entries = match local.get(&t) {
                Some(o) => parse_tree(&o.data).ok_or_else(|| err("a merged tree can't be read"))?,
                None => {
                    let v = self.tree_json(&t).await?;
                    small.extend(github_api::pointer_sized(&v));
                    let es = github_api::entries(&v).map_err(err)?;
                    out.push(github_api::tree_object(&t, &es).map_err(err)?);
                    es
                }
            };
            let old_entries = match old {
                Some(o) => match local.get(&o) {
                    Some(lo) => parse_tree(&lo.data).unwrap_or_default(),
                    None => self.tree(&o).await?,
                },
                None => vec![],
            };
            let (trees, files) = github_api::tree_diff(&new_entries, &old_entries);
            todo.extend(trees);
            // A merged tree (`local`) comes with no sizes: read its files.
            let sized = !local.contains_key(&t);
            blobs.extend(
                files
                    .into_iter()
                    .filter(|b| !(pointers_only && sized) || small.contains(b)),
            );
        }
        for b in github_api::files_to_read(&blobs, ours) {
            out.push(self.blob(&b).await?);
        }
        Ok(out)
    }

    /// GitHub's main from `old` to `main` as git objects, for a forge that
    /// is behind: the gate's own commits rebuilt from GitHub's commit list
    /// ([`github_api::gate_commit`]) and the trees and files each one adds.
    async fn since(&self, main: &str, old: &str) -> Result<Vec<Object>> {
        let items = self
            .commit_list(main)
            .await?
            .ok_or_else(|| err(format!("GitHub has no commit {main}")))?;
        let by_sha: HashMap<&str, &Value> = items
            .iter()
            .filter_map(|c| Some((c["sha"].as_str()?, c)))
            .collect();
        let mut chain = vec![];
        let mut at = main.to_string();
        while at != old {
            let c = by_sha.get(at.as_str()).ok_or_else(|| {
                err(format!(
                    "GitHub's main is more than {WALK_DEPTH} commits past {old}"
                ))
            })?;
            let o = github_api::gate_commit(c).map_err(err)?;
            let h = header(&o.data).ok_or_else(|| err("a rebuilt commit can't be read"))?;
            let [parent] = h.parents.as_slice() else {
                return Err(err(format!(
                    "commit {at} on GitHub is a merge; the gate copies only its own landings"
                )));
            };
            chain.push((o, h.tree.clone(), parent.clone()));
            at = parent.clone();
        }
        let mut out = vec![];
        for (commit, tree, parent) in chain.into_iter().rev() {
            let parent_tree = match by_sha.get(parent.as_str()) {
                Some(c) => c["commit"]["tree"]["sha"]
                    .as_str()
                    .and_then(|s| parse_id(s).ok())
                    .ok_or_else(|| err(format!("GitHub's commit {parent} has no tree")))?,
                None => self.commit_tree(&parent).await?,
            };
            let tree = parse_id(&tree).map_err(err)?;
            out.extend(self.missing(tree, parent_tree, &[], false).await?);
            out.push(commit);
        }
        Ok(out)
    }
}

impl Remote {
    fn is_git(&self) -> bool {
        matches!(self.door, Door::Git(_))
    }

    /// The head's history, [`WALK_DEPTH`] deep; empty when the forge
    /// doesn't have it.
    async fn history(&self, head: &[u8; 20]) -> Result<Vec<Node>> {
        match &self.door {
            Door::Git(g) => Ok(nodes(&g.fetch(&history(std::slice::from_ref(head))).await?)),
            Door::Api(a) => a.history(&hex(head)).await,
        }
    }

    /// The root trees of two commits.
    async fn roots(&self, old: &str, new: &str) -> Result<(Id, Id)> {
        match &self.door {
            Door::Git(g) => {
                let wants = [parse_id(old).map_err(err)?, parse_id(new).map_err(err)?];
                let ask = Ask {
                    depth: Some(1),
                    ..history(&wants)
                };
                let commits = nodes(&g.fetch(&ask).await?);
                let root = |sha: &str| {
                    tree_of(&commits, sha)
                        .and_then(|t| parse_id(&t).ok())
                        .ok_or_else(|| err(format!("{} didn't send {sha}", self.forge)))
                };
                Ok((root(old)?, root(new)?))
            }
            Door::Api(a) => Ok((a.commit_tree(old).await?, a.commit_tree(new).await?)),
        }
    }

    /// Tree objects' entries by ID.
    async fn trees(&self, ids: &[Id]) -> Result<HashMap<Id, Vec<Entry>>> {
        let mut out = HashMap::new();
        match &self.door {
            Door::Git(g) => {
                let ask = Ask {
                    wants: ids,
                    filter: Some("tree:0"),
                    ..Ask::default()
                };
                for o in g.fetch(&ask).await? {
                    if o.kind == Kind::Tree
                        && let Some(entries) = parse_tree(&o.data)
                    {
                        out.insert(o.id(), entries);
                    }
                }
            }
            Door::Api(a) => {
                for id in ids {
                    out.insert(*id, a.tree(id).await?);
                }
            }
        }
        Ok(out)
    }

    /// File contents by ID. A blob has nothing below it, so no filter.
    async fn blobs(&self, ids: &[Id]) -> Result<HashMap<Id, Vec<u8>>> {
        let mut out = HashMap::new();
        match &self.door {
            Door::Git(g) => {
                let ask = Ask {
                    wants: ids,
                    ..Ask::default()
                };
                for o in g.fetch(&ask).await? {
                    if o.kind == Kind::Blob {
                        out.insert(o.id(), o.data);
                    }
                }
            }
            Door::Api(a) => {
                for id in ids {
                    out.insert(*id, a.blob(id).await?.data);
                }
            }
        }
        Ok(out)
    }

    /// Everything main gained from `old` to `main`, for a forge behind.
    async fn since(&self, main: &str, old: &str) -> Result<Vec<Object>> {
        match &self.door {
            Door::Git(g) => {
                let ask = Ask {
                    wants: &[parse_id(main).map_err(err)?],
                    haves: &[parse_id(old).map_err(err)?],
                    ..Ask::default()
                };
                g.fetch(&ask).await
            }
            Door::Api(a) => a.since(main, old).await,
        }
    }

    /// Moves main with `objects`, without the branch.
    async fn push(
        &self,
        u: &Update,
        objects: &[Object],
        last_look: Option<&LastLook<'_>>,
    ) -> Result<Outcome> {
        match &self.door {
            // Its first push, moments ago, took the last look.
            Door::Git(g) => g.push(u, objects).await,
            Door::Api(a) => a.land_one(u, objects, None, last_look).await,
        }
    }

    async fn land_one(
        &self,
        u: &Update,
        objects: &[Object],
        branch: Option<&Update>,
        last_look: Option<&LastLook<'_>>,
    ) -> Result<Outcome> {
        match &self.door {
            Door::Git(g) => g.land_one(u, objects, branch, last_look).await,
            Door::Api(a) => a.land_one(u, objects, branch, last_look).await,
        }
    }
}

/// The last look before a landing's first main moves: every forge whose
/// approval it rests on ([`Lease::approved_on`]) says whether the change
/// is still up ([`crate::withdrawn`]). One read for each. A forge that is
/// down isn't in the lease and isn't asked, so its last answer stands.
struct LastLook<'a> {
    env: &'a Env,
    lease: &'a Lease,
    remotes: &'a [&'a Remote],
}

impl LastLook<'_> {
    /// Why nothing may be written, if so.
    async fn stops(&self) -> Option<Outcome> {
        let mut gone = vec![];
        for r in self.remotes {
            let Some(reference) = self.lease.approved_on.get(&r.forge) else {
                continue;
            };
            match self.ask(r, reference).await {
                Ok(None) => {}
                Ok(Some(why)) => gone.push(Withdrawn {
                    forge: r.forge.clone(),
                    why,
                }),
                Err(e) => return Some(Outcome::Unasked(e.to_string())),
            }
        }
        (!gone.is_empty()).then_some(Outcome::Withdrawn(gone))
    }

    async fn ask(&self, r: &Remote, reference: &str) -> Result<Option<String>> {
        let number = reference.trim_start_matches(['#', '!']);
        let head = &self.lease.head_sha;
        match &r.door {
            Door::Api(a) => {
                let pr = a
                    .get(&format!("pulls/{number}"))
                    .await?
                    .ok_or_else(|| err(format!("GitHub has no pull request {reference}")))?;
                withdrawn::github(reference, &pr, head).map_err(err)
            }
            Door::Git(_) => {
                count();
                let mr = GitLab::new(self.env)?
                    .get(&format!("merge_requests/{number}"))
                    .await?;
                withdrawn::gitlab(reference, &mr, head).map_err(err)
            }
        }
    }
}

/// `SHOW_MERGED` is `1`: a landing also moves the change's branch to the
/// landing commit, so GitHub shows the pull request merged rather than
/// closed (forge/docs/research/2026-12-merged-not-closed.md).
fn show_merged(env: &Env) -> bool {
    env.var("SHOW_MERGED")
        .is_ok_and(|v| v.to_string().trim() == "1")
}

/// The gate App's token for GitHub: contents and workflows write, and pull
/// requests read for the last look before main moves ([`LastLook`]).
/// GitHub declines any App write that changes `.github/workflows/` without
/// the workflows permission (2026-12-08: GH013 "refusing to allow a GitHub
/// App to create or update workflow ... without `workflows` permission",
/// #1193). Until Jim grants the App that permission the mint fails, so it
/// falls back to contents only, as before, and such changes are refused
/// on GitHub and land nowhere.
async fn push_token(env: &Env) -> Result<Hub> {
    match Hub::sign_in_with(
        env,
        json!({"contents": "write", "workflows": "write", "pull_requests": "read",
            "metadata": "read"}),
    )
    .await
    {
        Ok(hub) => Ok(hub),
        Err(e) => {
            console_log!("land: no workflows-write token ({e}); pushing with contents only");
            Hub::sign_in_with(
                env,
                json!({"contents": "write", "pull_requests": "read", "metadata": "read"}),
            )
            .await
        }
    }
}

/// Every forge, in runner order. GitHub gets a one-hour token from the gate
/// App ([`push_token`]), which main's ruleset lets move main; GitLab the
/// merger's Maintainer token.
async fn remotes(env: &Env) -> Result<Vec<Remote>> {
    let var = |k: &str, d: &str| env.var(k).map_or_else(|_| d.into(), |v| v.to_string());
    let mut out = vec![];
    for forge in RUNNERS {
        let door = if forge == "github" {
            if !crate::github_glue::enabled(env) {
                continue;
            }
            let hub = push_token(env).await.inspect_err(|e| {
                // GitHub's limit answer to the sign-in holds leases too.
                if e.to_string().contains(crate::github_glue::RATE_LIMITED) {
                    set_rate_limited(Some((forge.to_string(), None)));
                }
            })?;
            Door::Api(Api {
                api: var("GITHUB_API", "https://api.github.com"),
                repo: var("GITHUB_REPO", "jimhillr/monorepo"),
                token: hub.token().to_string(),
            })
        } else {
            Door::Git(Git {
                forge: forge.into(),
                url: format!(
                    "https://gitlab.com/{}.git",
                    var("GITLAB_PROJECT_PATH", "jim.hill.r/monorepo")
                ),
                auth: basic_auth("oauth2", &env.secret("MERGE_TOKEN")?.to_string()),
            })
        };
        out.push(Remote {
            forge: forge.into(),
            door,
        });
    }
    Ok(out)
}

/// How a landing run reaches the coordinator: through its binding from the
/// cron, or directly from inside the object when its alarm runs.
pub enum Coord<'a> {
    Stub(&'a Env),
    Here(&'a Coordinator),
}

impl Coord<'_> {
    pub(crate) fn env(&self) -> &Env {
        match self {
            Coord::Stub(env) => env,
            Coord::Here(c) => c.env(),
        }
    }

    /// One coordinator call. Not an external subrequest either way (calls
    /// to Durable Objects count toward the separate 1,000), but counted, to
    /// keep the budget on the safe side.
    pub(crate) async fn call(&self, path: &str, body: &Value) -> Result<Value> {
        self.ask(Method::Post, path, Some(body)).await
    }

    /// One coordinator read, counted like [`Self::call`].
    pub(crate) async fn get(&self, path: &str) -> Result<Value> {
        self.ask(Method::Get, path, None).await
    }

    async fn ask(&self, method: Method, path: &str, body: Option<&Value>) -> Result<Value> {
        count();
        match self {
            Coord::Stub(env) => call_do(env, method, path, body).await?.json().await,
            Coord::Here(c) => c
                .handle(method, path, body.cloned())
                .await?
                .ok_or_else(|| err(format!("no coordinator route {path}"))),
        }
    }
}

/// One landing run: take a lease if there is one for the coordinator, land
/// or catch up, and report. A landing that fails before it writes to a main
/// reports that, so its turn ends and the next change can land; only one
/// whose pushes no forge confirmed reports nothing and keeps its turn until
/// the lease runs out.
pub async fn run(coord: &Coord<'_>) -> Result<()> {
    CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
    set_rate_limited(None);
    // The LFS store being away never stops the landings that don't need it.
    if let Err(e) = recheck_lfs(coord).await {
        console_log!("land: asking about held LFS files failed: {e}");
    }
    // What an earlier run landed and couldn't tell the event hub.
    let hub_answers = crate::outbox_glue::run(coord).await;
    let mut done = 0;
    let out = take_leases(coord, &mut done).await;
    if done > 0 && hub_answers {
        crate::outbox_glue::run(coord).await;
    }
    out
}

/// Lands one lease after another while they fit this run, counting them in
/// `done`.
async fn take_leases(coord: &Coord<'_>, done: &mut u32) -> Result<()> {
    let mut remotes: Option<Vec<Remote>> = None;
    while another(*done, calls()) {
        let Some(ran) = run_one(coord, &mut remotes).await? else {
            break;
        };
        *done += 1;
        if !ran || rate_limited().is_some() {
            break;
        }
    }
    Ok(())
}

/// A forge rate limited us: no lease until it says, instead of the next
/// cron trying again in 2 minutes and re-arming the limit. Said before the
/// lease is reported, so no other run takes one in between.
async fn hold_if_limited(coord: &Coord<'_>) -> Result<()> {
    if let Some((forge, retry_after)) = rate_limited() {
        let wait = crate::coord::git_wait_ms(retry_after.as_deref());
        let until = worker::Date::now().as_millis() as i64 + wait;
        let why = format!("{forge} rate limited the gate");
        console_log!("land: {why}; no leases for {} s", wait / 1000);
        coord
            .call("/git-wait", &json!({ "until_ms": until, "why": why }))
            .await?;
    }
    Ok(())
}

/// Takes and lands one lease. `None` when there was none; `Some(false)`
/// when it didn't finish, so the run stops.
async fn run_one(coord: &Coord<'_>, remotes: &mut Option<Vec<Remote>>) -> Result<Option<bool>> {
    let v = coord
        .call("/lease", &json!({ "runner": SELF_RUNNER }))
        .await?;
    let Some(lease) = v.get("lease").filter(|l| !l.is_null()) else {
        return Ok(None);
    };
    let lease: Lease = serde_json::from_value(lease.clone()).map_err(err)?;
    if remotes.is_none() {
        // The GitHub token: about 2 subrequests, once a run.
        CALLS.fetch_add(2, std::sync::atomic::Ordering::Relaxed);
        match self::remotes(coord.env()).await {
            Ok(rs) => *remotes = Some(rs),
            Err(e) => {
                // No sign-in, no landing for any change: end the run too.
                report(coord, &unfinished(&lease, &e.to_string())).await?;
                return Ok(Some(false));
            }
        }
    }
    let rs = remotes.as_deref().unwrap_or_default();
    let done = match lease.kind {
        LeaseKind::Land => land(coord, &lease, rs, show_merged(coord.env())).await,
        LeaseKind::CatchUp => catch_up(&lease, rs).await,
    };
    let mut done = match done {
        Ok(Some(r)) => r,
        Ok(None) => {
            console_log!(
                "land: lease {}: no forge confirmed the push; it is held until it runs out",
                lease.lease_id
            );
            hold_if_limited(coord).await?;
            return Ok(Some(false));
        }
        // Only what comes before the first push returns an error.
        Err(e) => unfinished(&lease, &e.to_string()),
    };
    if lease.kind == LeaseKind::Land
        && let Some(new) = &done.new_sha
    {
        done.changed = changed_files(rs, &done.forges, &lease.main_sha, new).await;
    }
    report(coord, &done).await?;
    Ok(Some(true))
}

/// The files that differ between main before a landing and after it, from
/// the forges that took it, the one that speaks git first. The landing is
/// already on main, so nothing here fails it or holds its report longer
/// than [`CHANGED_PATIENCE`]: what couldn't be read is told as its folder,
/// and `None` means anything may have changed.
async fn changed_files(
    remotes: &[Remote],
    took_it: &[String],
    old: &str,
    new: &str,
) -> Option<Vec<String>> {
    let mut from: Vec<&Remote> = remotes
        .iter()
        .filter(|r| took_it.contains(&r.forge))
        .collect();
    from.sort_by_key(|r| !r.is_git());
    let mut late = std::pin::pin!(worker::Delay::from(CHANGED_PATIENCE));
    let mut found = None;
    for r in from {
        let read = std::pin::pin!(read_changed(r, old, new, &mut found));
        match select(read, late.as_mut()).await {
            Either::Left((Ok(()), _)) => break,
            Either::Left((Err(e), _)) => {
                console_log!(
                    "land: what {new} changed can't be read from {}: {e}",
                    r.forge
                );
            }
            Either::Right(_) => {
                console_log!("land: reading what {new} changed took too long");
                break;
            }
        }
    }
    found.and_then(Diff::told)
}

/// Reads trees from `r` until `found` names every changed file, or the
/// limits of [`crate::changed`] are reached. After each round `found` is
/// true, if less exact.
async fn read_changed(r: &Remote, old: &str, new: &str, found: &mut Option<Diff>) -> Result<()> {
    let (old, new) = r.roots(old, new).await?;
    let most = changed::most_trees(r.is_git());
    let mut have = HashMap::new();
    for _ in 0..=changed::ROUNDS {
        let diff = found.insert(changed::diff(old, new, &have));
        if diff.need.is_empty() || have.len() + diff.need.len() > most {
            break;
        }
        have.extend(r.trees(&diff.need).await?);
    }
    Ok(())
}

/// Reports on a lease, which ends its turn.
async fn report(coord: &Coord<'_>, r: &Report) -> Result<()> {
    hold_if_limited(coord).await?;
    console_log!("land: lease {} report {r:?}", r.lease_id);
    let body = serde_json::to_value(r).map_err(err)?;
    coord.call("/report", &body).await?;
    Ok(())
}

fn failed(lease: &Lease, why: String) -> Report {
    Report {
        lease_id: lease.lease_id,
        new_sha: None,
        forges: vec![],
        error: Some(why),
        ..Default::default()
    }
}

/// Lands `lease`. An error always comes before the first push, so no main
/// moved; what a push answers never becomes one. `None` when it was pushed
/// and no forge confirmed it ([`summary`]).
async fn land(
    coord: &Coord<'_>,
    lease: &Lease,
    remotes: &[Remote],
    show_merged: bool,
) -> Result<Option<Report>> {
    let head = parse_id(&lease.head_sha).map_err(err)?;
    let main = parse_id(&lease.main_sha).map_err(err)?;
    let in_lease: Vec<&Remote> = remotes
        .iter()
        .filter(|r| lease.forges.contains(&r.forge))
        .collect();
    // The head's history from the first forge that has it: a forge that
    // speaks git first (GitLab), then the change's own forge. A git forge
    // that holds the head holds every object under it, so the forges that
    // speak the API are sent only the gate's new commit and trees, and no
    // file of the change is read one API call each for GitLab. A head
    // GitLab lacks costs one refused fetch there. Dec 22, 2026: #1881's
    // 703 new files would have taken about 700 GitHub reads, past
    // `SUBREQUESTS`, had GitLab not been sent its branch.
    let mut readers = in_lease.clone();
    readers.sort_by_key(|r| (!r.is_git(), !lease.branches.contains_key(&r.forge)));
    let mut found = None;
    for r in &readers {
        match r.history(&head).await {
            Ok(commits) => match base(&commits, &lease.head_sha, &lease.main_sha) {
                Base::NoHead => console_log!("land: {} has no {}", r.forge, lease.head_sha),
                b => {
                    found = Some((*r, commits, b));
                    break;
                }
            },
            Err(e) => console_log!("land: fetch from {} failed: {e}", r.forge),
        }
    }
    let Some((source, commits, b)) = found else {
        return Err(err(format!("no forge sent {}'s history", lease.head_sha)));
    };
    // Stacked on open changes (forge decision 0011): wait for them, unless
    // Jim's merge-next asks to land them together here.
    let landed_heads: Vec<String> = lease.landed.iter().map(|(h, _)| h.clone()).collect();
    let lower = stacked_on(
        &commits,
        &lease.head_sha,
        &lease.main_sha,
        &lease.open_heads,
        &landed_heads,
    );
    if !lower.is_empty() && !lease.fold {
        return Ok(Some(Report {
            lease_id: lease.lease_id,
            waits_for: lower,
            ..Default::default()
        }));
    }
    let (tree, new_trees) = match b {
        Base::OnMain { tree } => (tree, vec![]),
        // A depth-limited walk that misses main almost always ends at the
        // fetch's cut (TooDeep), since main's history is longer than the
        // walk: both mean main moved, and the swap finds the merge base.
        Base::Moved | Base::TooDeep => match swap(lease, source, &commits).await? {
            Ok(t) => t,
            Err(why) => return Ok(Some(failed(lease, why))),
        },
        Base::NoHead => return Err(err(format!("no forge has {}", lease.head_sha))),
    };
    let commit = landing_commit(lease, &tree, for_landing(coord.env()).as_ref()).map_err(err)?;
    let new = hex(&commit.id());
    let u = update(&lease.main_sha, &new).map_err(err)?;
    let ours = objects(commit, new_trees);
    // Reads before writes: what each forge lacks is read now, so a run that
    // can't finish its reads (its subrequest budget, a GitHub limit) moves
    // no main at all. 2026-12-21: #1831's branch was only on GitHub, GitHub
    // took main, then the run ran out of subrequests reading the change's
    // files for GitLab, and main split.
    let mut sends: HashMap<String, Vec<Object>> = HashMap::new();
    for r in &in_lease {
        if r.forge == source.forge || lease.branches.contains_key(&r.forge) || !r.is_git() {
            continue;
        }
        match lacking(source, &ours, main, false).await {
            Ok(extra) => {
                sends.insert(r.forge.clone(), with_extra(&ours, extra));
            }
            Err(e) => {
                let why = format!(
                    "{} can't be sent what it lacks from {} ({e}); no forge's main moved",
                    r.forge, source.forge
                );
                return Ok(Some(unfinished(lease, &why)));
            }
        }
    }
    // Every LFS file the change adds must be in the LFS store before any
    // main names it (forge decision 0021 point 7).
    match lfs_files(source, &ours, sends.values().next(), head, main).await {
        Ok(files) if files.is_empty() => {}
        Ok(files) => {
            let answers = crate::lfs_glue::ask(coord.env(), &files).await;
            if let Some(hold) = crate::lfs::decide(&files, answers) {
                return Ok(Some(Report {
                    lease_id: lease.lease_id,
                    lfs: Some(hold),
                    ..Default::default()
                }));
            }
            // GitLab refuses pointers while its own LFS is on, and GitHub takes
            // main first, so ask before either moves.
            if in_lease.iter().any(|r| r.is_git()) {
                CALLS.fetch_add(
                    crate::gitlab_settings_glue::CALLS,
                    std::sync::atomic::Ordering::Relaxed,
                );
                if let Err(e) = crate::gitlab_settings_glue::keep(coord.env()).await {
                    let why = format!(
                        "it adds Git LFS files and GitLab's LFS setting couldn't be checked ({e}); no forge's main moved"
                    );
                    return Ok(Some(unfinished(lease, &why)));
                }
            }
        }
        Err(e) => {
            let why = format!(
                "its new files can't be read from {} to check for Git LFS pointers ({e}); no forge's main moved",
                source.forge
            );
            return Ok(Some(unfinished(lease, &why)));
        }
    }
    // Written down before any main moves, so a run that stops after its push
    // still tells the event hub (`crate::outbox`).
    let noted = coord
        .call(
            "/landing",
            &json!({ "lease_id": lease.lease_id, "sha": new, "carried": lower }),
        )
        .await?;
    if let Some(why) = noted.get("refused").and_then(Value::as_str) {
        return Err(err(why));
    }
    let mut landed = vec![];
    let mut diverged = vec![];
    let look = LastLook {
        env: coord.env(),
        lease,
        remotes: &in_lease,
    };
    for (i, r) in in_lease.iter().enumerate() {
        // Once one main has moved, the others must follow.
        let last_look = landed.is_empty().then_some(&look);
        // The change's branch moves on a git forge (GitLab) only when it is
        // the last to take main, in its atomic push. On GitHub it moves just
        // before GitHub's main, which goes first: GitHub shows a pull request
        // merged only when main's push brings its head (`Api::land_one`). A
        // later forge that fails leaves a split either way, loud below.
        let all_before = landed.len() + 1 == in_lease.len();
        let branch = (show_merged && (all_before || !r.is_git()))
            .then(|| branch_update(lease, &r.forge, &new))
            .flatten();
        let send = sends.get(&r.forge).unwrap_or(&ours);
        let mut out = r.land_one(&u, send, branch.as_ref(), last_look).await;
        if let Ok(Outcome::Missing(why)) = &out {
            console_log!("land: {} is missing objects ({why}); sending them", r.forge);
            out = send_missing(r, &in_lease, &u, &ours, head, main, last_look).await;
        }
        if let Ok(o) = &out
            && let Some(short) = stopped_short(lease, o)
        {
            // An earlier forge's push went unconfirmed: its main may have
            // moved, so the lease is held until it runs out ([`summary`]).
            console_log!("land: lease {} stopped short: {o:?}", lease.lease_id);
            if i == 0 {
                return Ok(Some(short));
            }
            break;
        }
        match out {
            Ok(Outcome::Landed) => landed.push(r.forge.clone()),
            Ok(Outcome::Diverged(why)) => diverged.push(format!("{} ({why})", r.forge)),
            Ok(Outcome::Refused(why)) if landed.is_empty() && diverged.is_empty() => {
                // GitHub goes first (RUNNERS): a forge that declines the
                // commit by its own rules will decline the catch-up too, so
                // landing it on the others alone would split main.
                console_log!("land: {} refused main: {why}", r.forge);
                return Ok(Some(failed(
                    lease,
                    format!("{} refused main: {why}", r.forge),
                )));
            }
            Ok(o) => console_log!("land: push to {} failed: {o:?}", r.forge),
            Err(e) => console_log!("land: push to {} failed: {e}", r.forge),
        }
    }
    if !landed.is_empty() && landed.len() < in_lease.len() {
        // Loud: the coordinator keeps the change open on every forge until
        // a catch-up brings the rest to this main (`State::to_close`).
        console_log!(
            "land: SPLIT: lease {} landed {new} on {} only; the others wait for a catch-up and the change stays open",
            lease.lease_id,
            landed.join(", ")
        );
    }
    Ok(summary(lease, new, landed, &diverged).map(|mut r| {
        if r.new_sha.is_some() {
            r.carried = lower;
        }
        r
    }))
}

/// What a forge that doesn't hold the change's branch lacks to take the
/// landing commit, read from `source`'s API (GitHub): the trees along the
/// landing's changed paths and their new files ([`Api::missing`]). Empty
/// when `source` speaks git, whose pack the push's own `Missing` answer
/// fetches in one call ([`send_missing`]).
async fn lacking(
    source: &Remote,
    ours: &[Object],
    main: Id,
    pointers_only: bool,
) -> Result<Vec<Object>> {
    let Door::Api(a) = &source.door else {
        return Ok(vec![]);
    };
    let root = ours
        .first()
        .and_then(|c| header(&c.data))
        .and_then(|h| parse_id(&h.tree).ok())
        .ok_or_else(|| err("the landing commit can't be read"))?;
    let main_root = a.commit_tree(&hex(&main)).await?;
    a.missing(root, main_root, ours, pointers_only).await
}

/// The Git LFS files the landing adds or changes ([`crate::lfs::files`]).
/// `sent` is what a forge without the branch is sent, already read from
/// GitHub, so nothing is read again. Otherwise one fetch from GitLab's git
/// (the head's trees and small files main lacks) or, with GitLab down,
/// GitHub's API for the changed trees and pointer-sized files.
async fn lfs_files(
    source: &Remote,
    ours: &[Object],
    sent: Option<&Vec<Object>>,
    head: Id,
    main: Id,
) -> Result<Vec<crate::lfs::File>> {
    let root = ours
        .first()
        .and_then(|c| header(&c.data))
        .and_then(|h| parse_id(&h.tree).ok())
        .ok_or_else(|| err("the landing commit can't be read"))?;
    let read = match (sent, &source.door) {
        (Some(_), _) => vec![],
        (None, Door::Git(g)) => {
            let ask = Ask {
                wants: &[head],
                haves: &[main],
                filter: Some(crate::lfs::SMALL_FILES),
                ..Ask::default()
            };
            g.fetch(&ask).await?
        }
        (None, Door::Api(_)) => lacking(source, ours, main, true).await?,
    };
    let new: Vec<&Object> = ours
        .iter()
        .chain(sent.into_iter().flatten())
        .chain(&read)
        .collect();
    Ok(crate::lfs::files(root, &new))
}

/// Asks the LFS store again about the changes held for objects it lacked.
/// No forge is read, so a held change costs nothing but this until its
/// objects arrive.
async fn recheck_lfs(coord: &Coord<'_>) -> Result<()> {
    let v = coord.get("/lfs-held").await?;
    let held: Vec<(String, crate::lfs::Hold)> =
        serde_json::from_value(v["held"].clone()).map_err(err)?;
    for (head, hold) in held {
        let now = crate::lfs_glue::ask_again(coord.env(), &hold).await;
        if now.as_ref() != Some(&hold) {
            coord
                .call("/lfs-asked", &json!({ "head": head, "hold": now }))
                .await?;
        }
    }
    Ok(())
}

/// The landing commit first, then the gate's own trees and `extra`, without
/// repeats.
fn with_extra(ours: &[Object], extra: Vec<Object>) -> Vec<Object> {
    let mut all = ours.to_vec();
    all.extend(extra);
    if all.is_empty() {
        return all;
    }
    let first = all.remove(0);
    objects(first, all)
}

/// Commits only, [`WALK_DEPTH`] deep.
fn history(wants: &[[u8; 20]]) -> Ask<'_> {
    Ask {
        wants,
        filter: Some("tree:0"),
        depth: Some(WALK_DEPTH),
        ..Ask::default()
    }
}

/// Main moved since the branch's base: merge the trees (`crate::trees`),
/// fetching only the trees along changed paths. `Ok(Err(why))` holds the
/// change: both sides changed a file, or the histories don't meet.
async fn swap(
    lease: &Lease,
    source: &Remote,
    head_commits: &[Node],
) -> Result<std::result::Result<(String, Vec<Object>), String>> {
    let main = parse_id(&lease.main_sha).map_err(err)?;
    let main_commits = source.history(&main).await?;
    let shared = merge_base(
        head_commits,
        &main_commits,
        &lease.head_sha,
        &lease.main_sha,
    );
    let all: Vec<Node> = head_commits.iter().chain(&main_commits).cloned().collect();
    // A stack whose lower change landed merges from that change's head,
    // whose changes main already has (forge decision 0011).
    let Some(mb) = stack_base(&all, &lease.head_sha, shared.as_deref(), &lease.landed) else {
        return Ok(Err(format!(
            "this branch and main don't meet within {WALK_DEPTH} commits: update the branch onto main"
        )));
    };
    let tree = |c: &str| -> Result<[u8; 20]> {
        let t = tree_of(&all, c).ok_or_else(|| err(format!("no tree for {c}")))?;
        parse_id(&t).map_err(err)
    };
    let (tb, th, tm) = (tree(&mb)?, tree(&lease.head_sha)?, tree(&lease.main_sha)?);
    let mut have: HashMap<[u8; 20], Vec<Entry>> = HashMap::new();
    let mut blobs: HashMap<[u8; 20], Vec<u8>> = HashMap::new();
    for _ in 0..SWAP_ROUNDS {
        match merge(tb, th, tm, &have, &blobs) {
            Merged::Done { root, new } => return Ok(Ok((hex(&root), new))),
            Merged::Conflict(path) => {
                return Ok(Err(format!(
                    "this branch and main both changed {path} since {}, {} {}: update the branch onto main",
                    &mb[..8],
                    crate::coord::BASE_NOTE,
                    crate::coord::LINES_NOTE
                )));
            }
            Merged::Need { trees, blobs: want } => {
                if !trees.is_empty() {
                    have.extend(source.trees(&trees).await?);
                }
                // Files both sides changed.
                if !want.is_empty() {
                    blobs.extend(source.blobs(&want).await?);
                    for id in &want {
                        if !blobs.contains_key(id) {
                            return Ok(Err(format!(
                                "{} didn't send file {}: update the branch onto main",
                                source.forge,
                                &hex(id)[..8]
                            )));
                        }
                    }
                }
            }
        }
    }
    Ok(Err(format!(
        "the changed paths are more than {SWAP_ROUNDS} directories deep: update the branch onto main"
    )))
}

/// Reads what a forge lacks from another forge and sends it with the
/// commit: from GitLab's git, everything the head reaches that main doesn't
/// (no branch commits for GitHub, whose API would make each one); from
/// GitHub's API, the trees along the landing's changed paths and their new
/// files ([`Api::missing`]).
async fn send_missing(
    to: &Remote,
    all: &[&Remote],
    u: &Update,
    ours: &[Object],
    head: [u8; 20],
    main: [u8; 20],
    last_look: Option<&LastLook<'_>>,
) -> Result<Outcome> {
    let root = ours
        .first()
        .and_then(|c| header(&c.data))
        .and_then(|h| parse_id(&h.tree).ok())
        .ok_or_else(|| err("the landing commit can't be read"))?;
    for from in all.iter().filter(|r| r.forge != to.forge) {
        let extra = match &from.door {
            Door::Git(g) => {
                let ask = Ask {
                    wants: &[head],
                    haves: &[main],
                    ..Ask::default()
                };
                g.fetch(&ask).await.map(|mut objs| {
                    if !to.is_git() {
                        objs.retain(|o| o.kind != Kind::Commit);
                    }
                    objs
                })
            }
            Door::Api(a) => match a.commit_tree(&hex(&main)).await {
                Ok(main_root) => a.missing(root, main_root, ours, false).await,
                Err(e) => Err(e),
            },
        };
        match extra {
            Ok(extra) => {
                let mut all = ours.to_vec();
                all.extend(extra);
                let first = all.remove(0);
                return to.push(u, &objects(first, all), last_look).await;
            }
            Err(e) => console_log!("land: reading from {} failed: {e}", from.forge),
        }
    }
    Ok(Outcome::Failed(
        "no other forge could send the missing objects".into(),
    ))
}

async fn catch_up(lease: &Lease, remotes: &[Remote]) -> Result<Option<Report>> {
    let sources: Vec<&Remote> = remotes
        .iter()
        .filter(|r| !lease.forges.contains(&r.forge))
        .collect();
    let mut landed = vec![];
    let mut diverged = vec![];
    for to in remotes.iter().filter(|r| lease.forges.contains(&r.forge)) {
        let Some(old) = lease.forge_main.get(&to.forge) else {
            console_log!("land: no main known for {}", to.forge);
            continue;
        };
        let u = update(old, &lease.main_sha).map_err(err)?;
        for from in &sources {
            let objs = match from.since(&lease.main_sha, old).await {
                Ok(o) => o,
                Err(e) => {
                    console_log!("land: reading from {} failed: {e}", from.forge);
                    continue;
                }
            };
            match to.land_one(&u, &objs, None, None).await {
                Ok(Outcome::Landed) => landed.push(to.forge.clone()),
                Ok(Outcome::Diverged(why)) => diverged.push(format!("{} ({why})", to.forge)),
                Ok(o) => console_log!("land: catch-up push to {} failed: {o:?}", to.forge),
                Err(e) => console_log!("land: catch-up push to {} failed: {e}", to.forge),
            }
            break;
        }
    }
    // A catch-up that reached nothing ends its lease now (it blocks no
    // change), so the next run tries again.
    Ok(summary(lease, lease.main_sha.clone(), landed, &diverged)
        .or_else(|| Some(failed(lease, "catch-up reached no forge".into()))))
}
