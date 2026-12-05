//! End-to-end tests of `chores forge mr` against a fake host.

use std::cell::RefCell;

use anyhow::Result;
use clap::Parser;

use super::http::{Method, Request, Response, Transport};
use super::{Command, Env, run_with};

/// Answers each request with the first route whose method and URL fragment
/// match, and records what was sent.
struct Fake {
    routes: Vec<(Method, &'static str, u16, String)>,
    sent: RefCell<Vec<Request>>,
}

impl Fake {
    fn new(routes: &[(Method, &'static str, u16, serde_json::Value)]) -> Self {
        Self {
            routes: routes
                .iter()
                .map(|(m, u, s, b)| (*m, *u, *s, b.to_string()))
                .collect(),
            sent: RefCell::new(Vec::new()),
        }
    }

    fn sent(&self) -> Vec<(Method, String, Option<serde_json::Value>)> {
        self.sent
            .borrow()
            .iter()
            .map(|r| (r.method, r.url.clone(), r.body.clone()))
            .collect()
    }
}

impl Transport for Fake {
    fn send(&self, request: &Request, token: &str) -> Result<Response> {
        assert_eq!(token, "t0ken");
        self.sent.borrow_mut().push(request.clone());
        let (_, _, status, body) = self
            .routes
            .iter()
            .find(|(m, u, _, _)| *m == request.method && request.url.contains(u))
            .unwrap_or_else(|| panic!("no route for {:?} {}", request.method, request.url));
        Ok(Response {
            status: *status,
            headers: Vec::new(),
            body: body.clone(),
        })
    }
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

struct Repo {
    dir: tempfile::TempDir,
}

impl Repo {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("standards")).unwrap();
        std::fs::write(
            dir.path().join("standards/reviewers.toml"),
            "never = []\n[people.jim]\ngithub = \"jimhillr\"\ngitlab = \"jim.hill.r\"\n\
             [budgets]\nthreads = 5\nprs_per_day = 20\nwrites_per_hour = 150\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("body.md"), "## What changed\n\nStuff.\n").unwrap();
        Self { dir }
    }

    fn run(&self, fake: &Fake, args: &[&str]) -> Result<bool> {
        let body = self.dir.path().join("body.md");
        let args: Vec<String> = std::iter::once("forge".to_string())
            .chain(
                args.iter()
                    .map(|a| a.replace("BODY", &body.display().to_string())),
            )
            .collect();
        let cli = Cli::try_parse_from(args)?;
        let env = Env {
            root: self.dir.path(),
            transport: fake,
            token: &|_| Ok("t0ken".to_string()),
            ledger: self.dir.path().join("ledger.json"),
            on_stop: |_| {},
        };
        run_with(&env, cli.command)
    }
}

use Method::{Get, Patch, Post, Put};
use serde_json::json;

#[test]
fn gitlab_create_opens_a_draft_with_jim_assigned() {
    let repo = Repo::new();
    let fake = Fake::new(&[
        (Get, "/merge_requests?state=opened", 200, json!([])),
        (Get, "/users?username=jim.hill.r", 200, json!([{"id": 42}])),
        (
            Post,
            "/projects/jim.hill.r%2Fmonorepo/merge_requests",
            201,
            json!({"iid": 60, "web_url": "https://gitlab.com/jim.hill.r/monorepo/-/merge_requests/60"}),
        ),
    ]);
    let ok = repo
        .run(
            &fake,
            &[
                "mr",
                "create",
                "--repo",
                "gitlab",
                "--title",
                "forge: mr",
                "--body-file",
                "BODY",
                "--source",
                "claude/x",
                "--label",
                "forge",
            ],
        )
        .unwrap();
    assert!(ok);
    let sent = fake.sent();
    assert_eq!(sent.len(), 3, "{sent:#?}");
    let (method, url, body) = &sent[2];
    assert_eq!(*method, Post);
    assert!(url.starts_with("https://gitlab.com/api/v4/projects/"));
    let body = body.as_ref().unwrap();
    assert_eq!(body["title"], "Draft: forge: mr");
    assert_eq!(body["source_branch"], "claude/x");
    assert_eq!(body["target_branch"], "main");
    assert_eq!(body["assignee_ids"], json!([42]));
    assert_eq!(body["labels"], "forge");
    assert_eq!(body["squash"], true);
}

#[test]
fn create_returns_the_open_mr_instead_of_a_duplicate() {
    let repo = Repo::new();
    let fake = Fake::new(&[(
        Get,
        "/pulls?state=open&head=jimhillr%3Aclaude%2Fx",
        200,
        json!([{"number": 7, "html_url": "https://github.com/jimhillr/monorepo/pull/7"}]),
    )]);
    repo.run(
        &fake,
        &[
            "mr",
            "create",
            "--repo",
            "github",
            "--title",
            "t",
            "--body-file",
            "BODY",
            "--source",
            "claude/x",
        ],
    )
    .unwrap();
    assert!(fake.sent().iter().all(|(m, _, _)| *m == Get));
}

#[test]
fn create_on_both_forges() {
    let repo = Repo::new();
    let fake = Fake::new(&[
        (Get, "/merge_requests?state=opened", 200, json!([])),
        (Get, "/pulls?state=open", 200, json!([])),
        (Get, "/users?username=", 200, json!([{"id": 1}])),
        (
            Post,
            "/merge_requests",
            201,
            json!({"iid": 3, "web_url": "gl"}),
        ),
        (
            Post,
            "/repos/jimhillr/monorepo/pulls",
            201,
            json!({"number": 9, "html_url": "gh"}),
        ),
        (Post, "/issues/9/assignees", 201, json!({})),
    ]);
    repo.run(
        &fake,
        &[
            "mr",
            "create",
            "--repo",
            "gitlab",
            "--repo",
            "github",
            "--title",
            "t",
            "--body-file",
            "BODY",
            "--source",
            "b",
        ],
    )
    .unwrap();
    let sent = fake.sent();
    let gh_pr = sent
        .iter()
        .find(|(m, u, _)| *m == Post && u.ends_with("/pulls"))
        .unwrap();
    assert_eq!(gh_pr.2.as_ref().unwrap()["draft"], true);
    assert_eq!(gh_pr.2.as_ref().unwrap()["title"], "t");
    let assign = sent
        .iter()
        .find(|(_, u, _)| u.ends_with("/assignees"))
        .unwrap();
    assert_eq!(assign.2.as_ref().unwrap()["assignees"], json!(["jimhillr"]));
}

#[test]
fn gitlab_ready_drops_the_draft_prefix() {
    let repo = Repo::new();
    let fake = Fake::new(&[
        (
            Get,
            "/merge_requests/60",
            200,
            json!({"title": "Draft: forge: mr", "draft": true}),
        ),
        (
            Put,
            "/merge_requests/60",
            200,
            json!({"iid": 60, "web_url": "u"}),
        ),
    ]);
    repo.run(
        &fake,
        &["mr", "update", "60", "--repo", "gitlab", "--ready"],
    )
    .unwrap();
    let sent = fake.sent();
    assert_eq!(sent[1].2.as_ref().unwrap()["title"], "forge: mr");
}

#[test]
fn github_draft_goes_through_graphql() {
    let repo = Repo::new();
    let fake = Fake::new(&[
        (
            Patch,
            "/pulls/9",
            200,
            json!({"number": 9, "html_url": "u", "draft": false, "node_id": "PR_x"}),
        ),
        (Post, "/graphql", 200, json!({"data": {}})),
    ]);
    repo.run(
        &fake,
        &[
            "mr", "update", "9", "--repo", "github", "--draft", "--title", "new",
        ],
    )
    .unwrap();
    let sent = fake.sent();
    assert_eq!(sent[0].2.as_ref().unwrap()["title"], "new");
    let gql = sent[1].2.as_ref().unwrap();
    assert!(
        gql["query"]
            .as_str()
            .unwrap()
            .contains("convertPullRequestToDraft")
    );
    assert_eq!(gql["variables"]["id"], "PR_x");
}

#[test]
fn gitlab_status_reports_failed_jobs() {
    let repo = Repo::new();
    let fake = Fake::new(&[
        (
            Get,
            "/merge_requests/60/approvals",
            200,
            json!({"approved_by": [{"user": {"username": "jim.hill.r"}}]}),
        ),
        (Get, "/pipelines/5/bridges", 200, json!([])),
        (
            Get,
            "/pipelines/5/jobs",
            200,
            json!([
                {"name": "ci", "status": "failed", "allow_failure": false, "web_url": "j1"},
                {"name": "lint", "status": "failed", "allow_failure": true, "web_url": "j2"}
            ]),
        ),
        (
            Get,
            "/merge_requests/60",
            200,
            json!({
                "iid": 60, "state": "opened", "draft": false, "title": "x", "web_url": "u",
                "source_branch": "b", "target_branch": "main", "sha": "abc",
                "labels": ["forge"], "detailed_merge_status": "ci_must_pass",
                "head_pipeline": {"id": 5, "status": "failed"}
            }),
        ),
    ]);
    let ok = repo
        .run(&fake, &["mr", "status", "60", "--repo", "gitlab", "--json"])
        .unwrap();
    assert!(!ok, "failed checks exit 1");
}

#[test]
fn github_status_passes_when_every_check_passed() {
    let repo = Repo::new();
    let fake = Fake::new(&[
        (
            Get,
            "/check-runs",
            200,
            json!({"check_runs": [
                {"name": "ci", "status": "completed", "conclusion": "success"}
            ]}),
        ),
        (Get, "/commits/abc/status", 200, json!({"statuses": []})),
        (Get, "/pulls/9/reviews", 200, json!([])),
        (
            Get,
            "/pulls/9",
            200,
            json!({"number": 9, "state": "open", "draft": false, "merged": false,
                   "merged_at": null, "title": "x", "html_url": "u",
                   "head": {"sha": "abc", "ref": "b"}, "base": {"ref": "main"}, "labels": []}),
        ),
    ]);
    assert!(
        repo.run(&fake, &["mr", "status", "9", "--repo", "github"])
            .unwrap()
    );
}

#[test]
fn a_rate_limit_answer_stops_later_writes() {
    let repo = Repo::new();
    let fake = Fake::new(&[(Post, "/notes", 429, json!({"message": "slow down"}))]);
    let err = repo
        .run(
            &fake,
            &[
                "mr",
                "comment",
                "60",
                "--repo",
                "gitlab",
                "--body-file",
                "BODY",
            ],
        )
        .unwrap_err();
    assert!(err.to_string().contains("rate-limited"), "{err}");
    let err = repo
        .run(
            &fake,
            &[
                "mr",
                "comment",
                "60",
                "--repo",
                "gitlab",
                "--body-file",
                "BODY",
            ],
        )
        .unwrap_err();
    assert!(err.to_string().contains("stopped"), "{err}");
    assert_eq!(
        fake.sent().len(),
        1,
        "the second write never reached the host"
    );
}

#[test]
fn numbered_commands_need_one_repo() {
    let repo = Repo::new();
    let fake = Fake::new(&[]);
    let err = repo
        .run(
            &fake,
            &[
                "mr", "update", "1", "--repo", "gitlab", "--repo", "github", "--close",
            ],
        )
        .unwrap_err();
    assert!(err.to_string().contains("exactly one"), "{err}");
}

#[test]
fn gitlab_a_waiting_gate_job_does_not_hold_the_checks() {
    let repo = Repo::new();
    let fake = Fake::new(&[
        (
            Get,
            "/merge_requests/58/approvals",
            200,
            json!({"approved_by": []}),
        ),
        (
            Get,
            "/pipelines/6/jobs",
            200,
            json!([
                {"name": "jimhillr-gate", "status": "manual", "web_url": "g"}
            ]),
        ),
        (
            Get,
            "/pipelines/6/bridges",
            200,
            json!([
                {"name": "checks", "status": "success", "web_url": "c"}
            ]),
        ),
        (
            Get,
            "/merge_requests/58",
            200,
            json!({
                "iid": 58, "state": "opened", "draft": false, "title": "x", "web_url": "u",
                "source_branch": "b", "target_branch": "main", "sha": "abc", "labels": [],
                "head_pipeline": {"id": 6, "status": "manual"}
            }),
        ),
    ]);
    assert!(
        repo.run(&fake, &["mr", "status", "58", "--repo", "gitlab"])
            .unwrap()
    );
}
