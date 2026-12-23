//! `/changes`, the forge-neutral change API (forge decision 0014). An agent
//! opens, edits, comments on and reads the PR (GitHub) or MR (GitLab) for
//! one of its `claude/*` branches, on whichever forge the branch was pushed
//! to. Nothing else: no review or approval writes, no merges, no labels that
//! skip checks, no settings. Pure, so `cargo test` checks every call it can
//! make; `glue_relay` sends them with the forge token.
//!
//! | Route | Does |
//! | --- | --- |
//! | `POST /changes` `{"branch","title","body","draft"}` | Opens the change (a draft unless `"draft": false`), or returns the open one |
//! | `GET /changes/<branch>` | The change's number, URL, state, draft flag and head |
//! | `PATCH /changes/<branch>` `{"title","body","draft","close"}` | Edits it; `"close": true` closes it unmerged |
//! | `POST /changes/<branch>/comments` `{"body"}` | Adds a comment |
//! | `GET /changes/<branch>/checks` | The head commit's checks |
//! | `GET /changes/<branch>/reviews` | Who approved or asked for changes, on which commit (never the text) |
//! | `POST /changes/<branch>/owner` `{"session","thread"}` | Records the Claude session (`session_...`) and project thread (`cmsg_...`) that own the branch, for thread events (no forge call) |

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::git_relay::branch_allowed;
use crate::github::{GITLAB_PROJECT, OWNER, REPO};
use crate::routing::Forge;

pub const MAX_TITLE: usize = 256;
pub const MAX_BODY: usize = 64 * 1024;

/// One call to a forge's REST (or GitHub's GraphQL) API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub method: &'static str,
    /// Below the API base: `https://api.github.com` or
    /// `https://gitlab.com/api/v4`.
    pub path: String,
    pub body: Option<Value>,
}

impl Call {
    fn get(path: String) -> Self {
        Self {
            method: "GET",
            path,
            body: None,
        }
    }

    fn with(method: &'static str, path: String, body: Value) -> Self {
        Self {
            method,
            path,
            body: Some(body),
        }
    }

    pub fn is_write(&self) -> bool {
        self.method != "GET"
    }
}

pub fn api_base(forge: Forge) -> &'static str {
    match forge {
        Forge::GitHub => "https://api.github.com",
        Forge::GitLab => "https://gitlab.com/api/v4",
    }
}

/// A `/changes` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Create(NewChange),
    Get,
    Update(Edit),
    Comment(String),
    Checks,
    Reviews,
    /// Records which Claude session and thread own the branch, so its
    /// thread events reach them (`crate::thread_events`). No forge call.
    Own(crate::thread_events::Owner),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct NewChange {
    pub branch: String,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default = "yes")]
    pub draft: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Edit {
    pub title: Option<String>,
    pub body: Option<String>,
    pub draft: Option<bool>,
    #[serde(default)]
    pub close: bool,
}

#[derive(Deserialize)]
struct CommentBody {
    body: String,
}

/// Read a `/changes` request into its branch and operation.
pub fn parse(method: &str, path: &str, body: &[u8]) -> Result<(String, Op), String> {
    let rest = path
        .strip_prefix("/changes")
        .ok_or("not a /changes route")?;
    let json = |b: &[u8]| serde_json::from_slice::<Value>(b).map_err(|_| "body must be JSON");
    let (branch, op) = match (method, rest) {
        ("POST", "" | "/") => {
            let n: NewChange =
                serde_json::from_value(json(body)?).map_err(|_| "body needs branch and title")?;
            (n.branch.clone(), Op::Create(n))
        }
        (_, r) => {
            let r = r.strip_prefix('/').ok_or("not found")?;
            match method {
                "GET" => match (r.strip_suffix("/checks"), r.strip_suffix("/reviews")) {
                    (Some(b), _) => (b.to_string(), Op::Checks),
                    (_, Some(b)) => (b.to_string(), Op::Reviews),
                    _ => (r.to_string(), Op::Get),
                },
                "PATCH" => {
                    let e: Edit = serde_json::from_value(json(body)?)
                        .map_err(|_| "body fields are title, body, draft, close")?;
                    (r.to_string(), Op::Update(e))
                }
                "POST" => match (r.strip_suffix("/comments"), r.strip_suffix("/owner")) {
                    (Some(b), _) => {
                        let c: CommentBody =
                            serde_json::from_value(json(body)?).map_err(|_| "body needs body")?;
                        (b.to_string(), Op::Comment(c.body))
                    }
                    (_, Some(b)) => (
                        b.to_string(),
                        Op::Own(crate::thread_events::parse_owner(&json(body)?)?),
                    ),
                    _ => return Err("not found".to_string()),
                },
                _ => return Err("method not allowed".to_string()),
            }
        }
    };
    let branch = decode(&branch);
    if !branch_allowed(&branch) {
        return Err(format!(
            "changes are only for claude/* branches, not {branch:?}"
        ));
    }
    check_sizes(&op)?;
    Ok((branch, op))
}

/// `%2F` in a branch path segment, for clients that encode the slashes.
fn decode(s: &str) -> String {
    s.replace("%2F", "/").replace("%2f", "/")
}

fn check_sizes(op: &Op) -> Result<(), String> {
    let (title, body) = match op {
        Op::Create(n) => (Some(&n.title), Some(&n.body)),
        Op::Update(e) => (e.title.as_ref(), e.body.as_ref()),
        Op::Comment(b) => (None, Some(b)),
        Op::Get | Op::Checks | Op::Reviews | Op::Own(_) => (None, None),
    };
    if title.is_some_and(|t| t.trim().is_empty() || t.len() > MAX_TITLE) {
        return Err(format!("a title is 1 to {MAX_TITLE} bytes"));
    }
    if body.is_some_and(|b| b.len() > MAX_BODY) {
        return Err(format!("a body is at most {MAX_BODY} bytes"));
    }
    if let Op::Comment(b) = op
        && b.trim().is_empty()
    {
        return Err("a comment needs text".to_string());
    }
    Ok(())
}

/// A change as the relay reports it, the same shape on every forge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    pub forge: Forge,
    pub number: u64,
    pub url: String,
    pub state: String,
    pub draft: bool,
    pub title: String,
    pub head_sha: String,
    /// GitHub's GraphQL id, needed to change the draft state.
    #[serde(skip)]
    pub node_id: String,
}

fn github_repo() -> String {
    format!("/repos/{OWNER}/{REPO}")
}

fn gitlab_project() -> String {
    format!("/projects/{GITLAB_PROJECT}")
}

fn enc(s: &str) -> String {
    s.replace('%', "%25").replace('/', "%2F")
}

/// The call that lists the branch's changes, newest first.
pub fn find_call(forge: Forge, branch: &str) -> Call {
    match forge {
        Forge::GitHub => Call::get(format!(
            "{}/pulls?state=all&head={OWNER}:{}&per_page=5",
            github_repo(),
            enc(branch)
        )),
        Forge::GitLab => Call::get(format!(
            "{}/merge_requests?source_branch={}&order_by=created_at&per_page=5",
            gitlab_project(),
            enc(branch)
        )),
    }
}

/// The newest open change in a list answer, else the newest of any state.
pub fn pick(forge: Forge, list: &Value) -> Option<Change> {
    let items: Vec<Change> = list
        .as_array()?
        .iter()
        .filter_map(|v| read_change(forge, v))
        .collect();
    items
        .iter()
        .find(|c| c.state == "open")
        .or_else(|| items.first())
        .cloned()
}

/// One PR or MR, read into a [`Change`].
pub fn read_change(forge: Forge, v: &Value) -> Option<Change> {
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    match forge {
        Forge::GitHub => Some(Change {
            forge,
            number: v["number"].as_u64()?,
            url: s("html_url"),
            state: if v["merged_at"].is_string() {
                "merged".to_string()
            } else {
                s("state")
            },
            draft: v["draft"].as_bool().unwrap_or(false),
            title: s("title"),
            head_sha: v["head"]["sha"].as_str().unwrap_or_default().to_string(),
            node_id: s("node_id"),
        }),
        Forge::GitLab => Some(Change {
            forge,
            number: v["iid"].as_u64()?,
            url: s("web_url"),
            state: match v["state"].as_str()? {
                "opened" => "open".to_string(),
                other => other.to_string(),
            },
            draft: v["draft"].as_bool().unwrap_or(false),
            title: s("title"),
            head_sha: s("sha"),
            node_id: String::new(),
        }),
    }
}

fn draft_title(title: &str, draft: bool) -> String {
    let bare = title
        .strip_prefix("Draft: ")
        .or_else(|| title.strip_prefix("Draft:"))
        .unwrap_or(title)
        .trim_start();
    if draft {
        format!("Draft: {bare}")
    } else {
        bare.to_string()
    }
}

/// The call that opens a change into main.
pub fn create_call(forge: Forge, n: &NewChange) -> Call {
    match forge {
        Forge::GitHub => Call::with(
            "POST",
            format!("{}/pulls", github_repo()),
            json!({
                "title": n.title,
                "body": n.body,
                "head": n.branch,
                "base": "main",
                "draft": n.draft,
                "maintainer_can_modify": false,
            }),
        ),
        Forge::GitLab => Call::with(
            "POST",
            format!("{}/merge_requests", gitlab_project()),
            json!({
                "title": draft_title(&n.title, n.draft),
                "description": n.body,
                "source_branch": n.branch,
                "target_branch": "main",
                "remove_source_branch": true,
            }),
        ),
    }
}

/// The calls that apply an edit, in order.
pub fn update_calls(c: &Change, e: &Edit) -> Vec<Call> {
    let mut calls = Vec::new();
    match c.forge {
        Forge::GitHub => {
            let mut fields = serde_json::Map::new();
            if let Some(t) = &e.title {
                fields.insert("title".into(), json!(t));
            }
            if let Some(b) = &e.body {
                fields.insert("body".into(), json!(b));
            }
            if e.close {
                fields.insert("state".into(), json!("closed"));
            }
            if !fields.is_empty() {
                calls.push(Call::with(
                    "PATCH",
                    format!("{}/pulls/{}", github_repo(), c.number),
                    Value::Object(fields),
                ));
            }
            // REST can't change the draft state; GraphQL can.
            if let Some(d) = e.draft.filter(|d| *d != c.draft) {
                let m = if d {
                    "convertPullRequestToDraft"
                } else {
                    "markPullRequestReadyForReview"
                };
                calls.push(Call::with(
                    "POST",
                    "/graphql".to_string(),
                    json!({
                        "query": format!("mutation($id: ID!) {{ {m}(input: {{pullRequestId: $id}}) {{ clientMutationId }} }}"),
                        "variables": { "id": c.node_id },
                    }),
                ));
            }
        }
        Forge::GitLab => {
            let mut fields = serde_json::Map::new();
            let title = e.title.clone().unwrap_or_else(|| c.title.clone());
            let draft = e.draft.unwrap_or(c.draft);
            if e.title.is_some() || e.draft.is_some() {
                fields.insert("title".into(), json!(draft_title(&title, draft)));
            }
            if let Some(b) = &e.body {
                fields.insert("description".into(), json!(b));
            }
            if e.close {
                fields.insert("state_event".into(), json!("close"));
            }
            if !fields.is_empty() {
                calls.push(Call::with(
                    "PUT",
                    format!("{}/merge_requests/{}", gitlab_project(), c.number),
                    Value::Object(fields),
                ));
            }
        }
    }
    calls
}

pub fn comment_call(c: &Change, body: &str) -> Call {
    match c.forge {
        Forge::GitHub => Call::with(
            "POST",
            format!("{}/issues/{}/comments", github_repo(), c.number),
            json!({ "body": body }),
        ),
        Forge::GitLab => Call::with(
            "POST",
            format!("{}/merge_requests/{}/notes", gitlab_project(), c.number),
            json!({ "body": body }),
        ),
    }
}

/// The call that reads a branch, to see whether it already exists there
/// (200) or not (404).
pub fn branch_call(forge: Forge, branch: &str) -> Call {
    match forge {
        Forge::GitHub => Call::get(format!("{}/git/ref/heads/{}", github_repo(), branch)),
        Forge::GitLab => Call::get(format!(
            "{}/repository/branches/{}",
            gitlab_project(),
            enc(branch)
        )),
    }
}

pub fn checks_call(c: &Change) -> Call {
    match c.forge {
        Forge::GitHub => Call::get(format!(
            "{}/commits/{}/check-runs?per_page=100",
            github_repo(),
            c.head_sha
        )),
        Forge::GitLab => Call::get(format!(
            "{}/merge_requests/{}/pipelines?per_page=5",
            gitlab_project(),
            c.number
        )),
    }
}

/// One check on the head commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Check {
    pub name: String,
    /// `queued`, `in_progress` or `completed`.
    pub status: String,
    /// When completed: `success`, `failure`, `skipped`, `cancelled`, ...
    pub conclusion: String,
    pub url: String,
}

pub fn read_checks(forge: Forge, v: &Value) -> Vec<Check> {
    let s = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    match forge {
        Forge::GitHub => v["check_runs"]
            .as_array()
            .map(|runs| {
                runs.iter()
                    .map(|r| Check {
                        name: s(r, "name"),
                        status: s(r, "status"),
                        conclusion: s(r, "conclusion"),
                        url: s(r, "html_url"),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        Forge::GitLab => v
            .as_array()
            .and_then(|p| p.first())
            .map(|p| {
                let st = s(p, "status");
                let (status, conclusion) = match st.as_str() {
                    "success" | "failed" | "canceled" | "skipped" => (
                        "completed",
                        if st == "failed" {
                            "failure".to_string()
                        } else {
                            st.clone()
                        },
                    ),
                    "running" => ("in_progress", String::new()),
                    _ => ("queued", String::new()),
                };
                vec![Check {
                    name: "pipeline".to_string(),
                    status: status.to_string(),
                    conclusion,
                    url: s(p, "web_url"),
                }]
            })
            .unwrap_or_default(),
    }
}

/// The call that reads a change's reviews (GitHub) or approvals (GitLab).
/// A read only: the relay never writes a review or an approval.
pub fn reviews_call(c: &Change) -> Call {
    match c.forge {
        Forge::GitHub => Call::get(format!(
            "{}/pulls/{}/reviews?per_page=100",
            github_repo(),
            c.number
        )),
        Forge::GitLab => Call::get(format!(
            "{}/merge_requests/{}/approvals",
            gitlab_project(),
            c.number
        )),
    }
}

/// Reviews kept or reported per change.
pub const MAX_REVIEWS: usize = 100;

/// One review decision: who, what and on which commit. Never the text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Review {
    /// The forge's review id (0 on GitLab, whose approvals have none).
    #[serde(default)]
    pub id: u64,
    pub login: String,
    /// `APPROVED`, `CHANGES_REQUESTED`, `COMMENTED` or `DISMISSED`.
    pub state: String,
    /// The head commit the review was on; empty on GitLab, whose approvals
    /// list holds only the approvals that still stand.
    #[serde(default)]
    pub commit: String,
    #[serde(default)]
    pub at: String,
}

pub fn read_reviews(forge: Forge, v: &Value) -> Vec<Review> {
    let s = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    let list = match forge {
        Forge::GitHub => v.as_array().map(|rs| {
            rs.iter()
                .filter_map(|r| {
                    Some(Review {
                        id: r["id"].as_u64()?,
                        login: r["user"]["login"].as_str()?.to_string(),
                        state: s(r, "state"),
                        commit: s(r, "commit_id"),
                        at: s(r, "submitted_at"),
                    })
                })
                .collect::<Vec<_>>()
        }),
        Forge::GitLab => v["approved_by"].as_array().map(|rs| {
            rs.iter()
                .filter_map(|a| {
                    Some(Review {
                        id: 0,
                        login: a["user"]["username"].as_str()?.to_string(),
                        state: "APPROVED".to_string(),
                        commit: String::new(),
                        at: String::new(),
                    })
                })
                .collect()
        }),
    };
    let mut list = list.unwrap_or_default();
    list.truncate(MAX_REVIEWS);
    list
}

/// Who stands where on a change, from its reviews in the order given
/// (oldest first). Only each reviewer's latest decision counts; a comment
/// decides nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Approval {
    /// Approved the change's current head: what the gate needs.
    pub approved_by: Vec<String>,
    /// Approved an older head: the change needs a new approval to land.
    pub approved_older_head: Vec<String>,
    /// Latest decision asks for changes.
    pub changes_requested_by: Vec<String>,
}

pub fn approval(head_sha: &str, reviews: &[Review]) -> Approval {
    let mut latest: Vec<&Review> = Vec::new();
    for r in reviews.iter().filter(|r| r.state != "COMMENTED") {
        match latest.iter_mut().find(|l| l.login == r.login) {
            Some(l) => *l = r,
            None => latest.push(r),
        }
    }
    let mut out = Approval::default();
    for r in latest {
        let login = r.login.clone();
        match r.state.as_str() {
            "APPROVED" if r.commit.is_empty() || r.commit == head_sha => {
                out.approved_by.push(login);
            }
            "APPROVED" => out.approved_older_head.push(login),
            "CHANGES_REQUESTED" => out.changes_requested_by.push(login),
            _ => {}
        }
    }
    out
}

/// Whether a forge's answer is a rate limit, so the relay stops that forge
/// for an hour (Jim, 2026-11-28: stop all writes on any rate-limit answer).
pub fn is_rate_limit(status: u16, remaining: Option<&str>, body: &str) -> bool {
    status == 429
        || (status == 403
            && (remaining == Some("0") || body.to_ascii_lowercase().contains("rate limit")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gh_change() -> Change {
        Change {
            forge: Forge::GitHub,
            number: 7,
            url: "u".into(),
            state: "open".into(),
            draft: true,
            title: "T".into(),
            head_sha: "abc".into(),
            node_id: "PR_1".into(),
        }
    }

    fn gl_change() -> Change {
        Change {
            forge: Forge::GitLab,
            title: "Draft: T".into(),
            ..gh_change()
        }
    }

    #[test]
    fn parses_every_route() {
        let (b, op) = parse("POST", "/changes", br#"{"branch":"claude/x","title":"T"}"#)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(b, "claude/x");
        assert!(matches!(op, Op::Create(NewChange { draft: true, .. })));
        assert_eq!(
            parse("GET", "/changes/claude/x", b"").map(|p| p.1),
            Ok(Op::Get)
        );
        assert_eq!(
            parse("GET", "/changes/claude%2Fx", b"").map(|p| p.0),
            Ok("claude/x".to_string())
        );
        assert_eq!(
            parse("GET", "/changes/claude/x/checks", b"").map(|p| p.1),
            Ok(Op::Checks)
        );
        assert_eq!(
            parse("POST", "/changes/claude/x/comments", br#"{"body":"hi"}"#).map(|p| p.1),
            Ok(Op::Comment("hi".into()))
        );
        assert!(matches!(
            parse("PATCH", "/changes/claude/x", br#"{"draft":false}"#).map(|p| p.1),
            Ok(Op::Update(Edit {
                draft: Some(false),
                ..
            }))
        ));
    }

    #[test]
    fn refuses_other_branches_methods_and_fields() {
        assert!(parse("POST", "/changes", br#"{"branch":"main","title":"T"}"#).is_err());
        assert!(parse("GET", "/changes/feature/x", b"").is_err());
        assert!(parse("DELETE", "/changes/claude/x", b"").is_err());
        assert!(parse("PUT", "/changes/claude/x/merge", b"{}").is_err());
        assert!(parse("POST", "/changes/claude/x/reviews", br#"{"body":"x"}"#).is_err());
        assert!(parse("POST", "/changes/claude/x/merge", br#"{"body":"x"}"#).is_err());
        assert!(parse("POST", "/changes", br#"{"branch":"claude/x","title":""}"#).is_err());
        assert!(parse("POST", "/changes/claude/x/comments", br#"{"body":" "}"#).is_err());
        let big = format!(r#"{{"body":"{}"}}"#, "a".repeat(MAX_BODY + 1));
        assert!(parse("POST", "/changes/claude/x/comments", big.as_bytes()).is_err());
    }

    #[test]
    fn no_call_merges_approves_or_leaves_the_repo() {
        let n = NewChange {
            branch: "claude/x".into(),
            title: "T".into(),
            body: String::new(),
            draft: true,
        };
        let e = Edit {
            title: Some("U".into()),
            body: Some("b".into()),
            draft: Some(false),
            close: true,
        };
        for (forge, c) in [(Forge::GitHub, gh_change()), (Forge::GitLab, gl_change())] {
            let mut calls = vec![find_call(forge, "claude/x"), create_call(forge, &n)];
            calls.extend(update_calls(&c, &e));
            calls.push(comment_call(&c, "hi"));
            calls.push(checks_call(&c));
            calls.push(branch_call(forge, "claude/x"));
            for call in calls {
                let p = &call.path;
                assert!(
                    p.starts_with("/repos/jimhillr/monorepo/")
                        || p.starts_with("/projects/jim.hill.r%2Fmonorepo/")
                        || p == "/graphql",
                    "{p}"
                );
                assert!(!p.ends_with("/merge"), "{p}");
                for bad in [
                    "/merge?", "/reviews", "/approv", "rulesets", "secrets", "/actions", "hooks",
                ] {
                    assert!(!p.contains(bad), "{p}");
                }
                let body = call.body.map(|b| b.to_string()).unwrap_or_default();
                for bad in [
                    "merge_when",
                    "auto_merge",
                    "enablePullRequestAutoMerge",
                    "approve",
                ] {
                    assert!(!body.contains(bad), "{body}");
                }
            }
        }
    }

    #[test]
    fn github_drafts_change_through_graphql() {
        let calls = update_calls(
            &gh_change(),
            &Edit {
                draft: Some(false),
                ..Edit::default()
            },
        );
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].path, "/graphql");
        let q = calls[0]
            .body
            .as_ref()
            .map(|b| b["query"].to_string())
            .unwrap_or_default();
        assert!(q.contains("markPullRequestReadyForReview"));
        // No call when the draft state already matches.
        assert!(
            update_calls(
                &gh_change(),
                &Edit {
                    draft: Some(true),
                    ..Edit::default()
                }
            )
            .is_empty()
        );
    }

    #[test]
    fn gitlab_drafts_are_a_title_prefix() {
        let calls = update_calls(
            &gl_change(),
            &Edit {
                draft: Some(false),
                ..Edit::default()
            },
        );
        assert_eq!(
            calls[0].body.as_ref().map(|b| b["title"].clone()),
            Some(json!("T"))
        );
        let n = NewChange {
            branch: "claude/x".into(),
            title: "T".into(),
            body: String::new(),
            draft: true,
        };
        let c = create_call(Forge::GitLab, &n);
        assert_eq!(c.body.map(|b| b["title"].clone()), Some(json!("Draft: T")));
    }

    #[test]
    fn reads_changes_from_both_forges() {
        let gh = json!([{"number": 3, "html_url": "h", "state": "closed", "merged_at": "x", "draft": false, "title": "t", "head": {"sha": "s"}, "node_id": "n"},
                        {"number": 4, "html_url": "h4", "state": "open", "draft": true, "title": "t", "head": {"sha": "s4"}, "node_id": "n4"}]);
        let c = pick(Forge::GitHub, &gh).map(|c| (c.number, c.state));
        assert_eq!(c, Some((4, "open".to_string())));
        let gl = json!([{"iid": 9, "web_url": "w", "state": "merged", "draft": false, "title": "t", "sha": "s"}]);
        let c = pick(Forge::GitLab, &gl).map(|c| (c.number, c.state));
        assert_eq!(c, Some((9, "merged".to_string())));
        assert_eq!(pick(Forge::GitLab, &json!([])), None);
    }

    #[test]
    fn reads_checks_from_both_forges() {
        let gh = json!({"check_runs": [{"name": "ci", "status": "completed", "conclusion": "success", "html_url": "u"}]});
        assert_eq!(read_checks(Forge::GitHub, &gh)[0].conclusion, "success");
        let gl = json!([{"status": "failed", "web_url": "u"}]);
        let c = &read_checks(Forge::GitLab, &gl)[0];
        assert_eq!(
            (c.status.as_str(), c.conclusion.as_str()),
            ("completed", "failure")
        );
    }

    #[test]
    fn spots_rate_limits() {
        assert!(is_rate_limit(429, None, ""));
        assert!(is_rate_limit(403, Some("0"), ""));
        assert!(is_rate_limit(403, None, "API rate limit exceeded"));
        assert!(!is_rate_limit(403, Some("10"), "Resource not accessible"));
    }

    #[test]
    fn branch_names_are_encoded_in_queries() {
        assert!(
            find_call(Forge::GitLab, "claude/x")
                .path
                .contains("source_branch=claude%2Fx")
        );
        assert!(
            find_call(Forge::GitHub, "claude/x")
                .path
                .contains("head=jimhillr:claude%2Fx")
        );
    }

    #[test]
    fn reviews_are_a_read_of_this_change_only() {
        assert_eq!(
            parse("GET", "/changes/claude/x/reviews", b"").map(|p| p.1),
            Ok(Op::Reviews)
        );
        let gh = reviews_call(&gh_change());
        assert_eq!(
            (gh.method, gh.path.as_str()),
            (
                "GET",
                "/repos/jimhillr/monorepo/pulls/7/reviews?per_page=100"
            )
        );
        assert!(!gh.is_write());
        let gl = reviews_call(&gl_change());
        assert_eq!(
            (gl.method, gl.path.as_str()),
            (
                "GET",
                "/projects/jim.hill.r%2Fmonorepo/merge_requests/7/approvals"
            )
        );
    }

    #[test]
    fn reads_reviews_without_their_text() {
        let gh = json!([
            {"id": 1, "user": {"login": "jimhillr"}, "state": "APPROVED", "commit_id": "old", "submitted_at": "t1", "body": "words"},
            {"id": 2, "user": {"login": "bot"}, "state": "COMMENTED", "commit_id": "abc", "body": "more"},
            {"id": 3, "user": null, "state": "APPROVED"}
        ]);
        let rs = read_reviews(Forge::GitHub, &gh);
        assert_eq!(rs.len(), 2);
        assert_eq!(
            (rs[0].login.as_str(), rs[0].commit.as_str()),
            ("jimhillr", "old")
        );
        assert!(!json!(rs).to_string().contains("words"));
        let gl = json!({"approved_by": [{"user": {"username": "jim.hill.r"}}]});
        let rs = read_reviews(Forge::GitLab, &gl);
        assert_eq!(rs.len(), 1);
        assert_eq!(rs[0].state, "APPROVED");
    }

    fn rv(id: u64, login: &str, state: &str, commit: &str) -> Review {
        Review {
            id,
            login: login.into(),
            state: state.into(),
            commit: commit.into(),
            at: String::new(),
        }
    }

    #[test]
    fn only_each_reviewers_latest_decision_counts() {
        let a = approval(
            "h2",
            &[
                rv(1, "jim", "APPROVED", "h1"),
                rv(2, "bot", "APPROVED", "h2"),
                rv(3, "bot", "COMMENTED", "h2"),
                rv(4, "ann", "APPROVED", "h2"),
                rv(5, "ann", "CHANGES_REQUESTED", "h2"),
                rv(6, "dee", "APPROVED", "h2"),
                rv(6, "dee", "DISMISSED", "h2"),
            ],
        );
        assert_eq!(a.approved_by, vec!["bot".to_string()]);
        assert_eq!(a.approved_older_head, vec!["jim".to_string()]);
        assert_eq!(a.changes_requested_by, vec!["ann".to_string()]);
        // GitLab approvals carry no commit: they stand on the head.
        let gl = approval("h2", &[rv(0, "jim", "APPROVED", "")]);
        assert_eq!(gl.approved_by, vec!["jim".to_string()]);
    }
}
