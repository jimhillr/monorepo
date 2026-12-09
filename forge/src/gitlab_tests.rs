//! The GitLab adapter against a fake GitLab API, through real `curl` calls.

use serde_json::json;

use super::*;
use crate::test_http::Server;

const P: &str = "/api/v4/projects/group%2Fproj";

fn cfg(api: &str, token_env: &str) -> HostConfig {
    HostConfig {
        name: "fake".into(),
        kind: "gitlab".into(),
        api: format!("{api}/api/v4"),
        web: "https://gitlab.example".into(),
        project: "group/proj".into(),
        main: "main".into(),
        // Any variable every test machine has stands in for the token.
        token_env: token_env.into(),
        owners: vec!["owner".into()],
        mergers: vec!["merger".into()],
        expected_ci: "ci.yml".into(),
        max_writes: 20,
        gate_standing_change: None,
    }
}

/// A GitLab that answers the way a well-configured project does.
fn good_gitlab(method: &str, path: &str) -> (u16, String) {
    let rest = path.strip_prefix(P).unwrap_or(path);
    let body = match (method, rest) {
        ("GET", "/repository/branches/main") => json!({"commit": {"id": "abc123"}}),
        ("GET", "/protected_branches/main") => json!({
            "allow_force_push": false,
            "push_access_levels": [{"access_level": 40}, {"access_level": 0, "user_id": 9}],
            "merge_access_levels": [{"access_level": 40}, {"access_level": 0, "group_id": 3, "access_level_description": "devs"}],
        }),
        ("GET", "/members/all?per_page=100") => json!([
            {"username": "owner", "access_level": 50, "state": "active"},
            {"username": "project_1_bot_abc", "access_level": 30, "state": "active"},
            {"username": "gone", "access_level": 40, "state": "blocked"},
        ]),
        ("GET", "") => json!({
            "permissions": {"project_access": {"access_level": 30}, "group_access": null},
            "only_allow_merge_if_pipeline_succeeds": true,
            "allow_merge_on_skipped_pipeline": false,
            "ci_config_path": "gitlab-ci.yml@group/ci",
            "merge_method": "ff",
            "squash_option": "always",
            "squash_commit_template": SQUASH_TEMPLATE,
        }),
        ("GET", "/repository/files/.gitlab-ci.yml/raw?ref=main") => {
            return (200, "stages: [test]\n".into());
        }
        ("GET", "/merge_requests/5") => json!({
            "sha": "def456",
            "web_url": "https://gitlab.example/group/proj/-/merge_requests/5",
            "source_branch": "feature",
            "head_pipeline": {"id": 77, "status": "failed"},
            "detailed_merge_status": "ci_must_pass",
            "user": {"can_merge": false},
        }),
        ("GET", "/merge_requests/6") => json!({"detailed_merge_status": "checking"}),
        ("POST", "/merge_requests") => {
            json!({"iid": 5, "web_url": "https://gitlab.example/group/proj/-/merge_requests/5"})
        }
        ("PUT", "/merge_requests/5") | ("POST", "/merge_requests/5/approve") => json!({}),
        ("GET", "/pipelines/77/jobs?per_page=100") => json!([
            {"id": 1, "name": "ci", "status": "success"},
            {"id": 2, "name": "jimhillr-gate", "status": "manual"},
        ]),
        ("GET", "/jobs/1/trace") => return (200, "all green\n".into()),
        ("GET", "/jobs/404/trace") | ("DELETE", "/repository/branches/gone") => {
            return (404, "{}".into());
        }
        ("GET", "/merge_requests?state=opened&source_branch=feature") => json!([{"iid": 5}]),
        ("GET", "/merge_requests?state=opened&source_branch=lonely") => json!([]),
        ("POST", "/merge_requests/5/pipelines") => json!({"id": 78}),
        ("POST", "/pipeline?ref=lonely") => json!({"id": 79}),
        ("POST", "/jobs/2/play") => json!({"id": 2}),
        ("GET", "/pipelines/77") => json!({"status": "running"}),
        ("DELETE", "/repository/branches/feature") => return (204, String::new()),
        ("DELETE", "/repository/branches/locked") => return (403, "{}".into()),
        _ => return external_ci(method, path),
    };
    (200, body.to_string())
}

/// The central CI project, for `ci_on_main` with an external source.
fn external_ci(method: &str, path: &str) -> (u16, String) {
    match (method, path) {
        ("GET", "/api/v4/projects/group%2Fci") => {
            (200, json!({"default_branch": "trunk"}).to_string())
        }
        (
            "GET",
            "/api/v4/projects/group%2Fci/repository/files/gitlab-ci.yml/raw?ref=trunk"
            | "/api/v4/projects/group%2Fci/repository/files/gitlab-ci.yml/raw?ref=v1",
        ) => (200, "central: yes\n".into()),
        ("GET", "/api/v4/projects/group%2Fmissing") => (404, "{}".into()),
        ("GET", "/api/v4/projects/group%2Fbroken") => (500, "{}".into()),
        _ => (404, json!({"message": "404 Not Found"}).to_string()),
    }
}

fn adapter(server: &Server) -> GitLab {
    GitLab::new(&cfg(&server.base, "PATH")).unwrap()
}

#[test]
fn needs_its_token_in_the_environment() {
    let err = GitLab::new(&cfg("http://x", "FORGE_TEST_TOKEN_THAT_IS_NEVER_SET"))
        .err()
        .unwrap();
    assert!(format!("{err:#}").contains("FORGE_TEST_TOKEN_THAT_IS_NEVER_SET"));
}

#[test]
fn reads_main_protection_members_and_roles() {
    let server = Server::start(good_gitlab);
    let mut g = adapter(&server);
    assert_eq!(g.name(), "fake");
    assert_eq!(g.main_head().unwrap(), "abc123");
    let p = g.protection().unwrap();
    assert!(p.protected && !p.force_push_allowed);
    assert_eq!(p.push_min_role, Some(Role::Maintain));
    assert_eq!(p.merge_min_role, Some(Role::Maintain));
    assert_eq!(
        p.named_users,
        vec!["devs".to_string(), "user:9".to_string()]
    );
    let m = g.members().unwrap();
    assert_eq!(m.len(), 2, "blocked members don't count");
    assert!(m[1].bot && !m[0].bot);
    assert_eq!(m[0].role, Role::Owner);
    assert_eq!(g.agent_role().unwrap(), Role::Write);
    // Every request carries the token in a header, never in the URL.
    let seen = server.seen();
    assert!(
        seen.iter()
            .all(|s| s.headers.iter().any(|h| h.starts_with("PRIVATE-TOKEN:")))
    );
    assert!(seen.iter().all(|s| !s.path.contains("token")));
}

#[test]
fn an_unprotected_main_reads_as_open_to_writers() {
    let server = Server::start(|_, _| (404, "{}".into()));
    let p = adapter(&server).protection().unwrap();
    assert!(!p.protected && p.force_push_allowed);
    assert_eq!(p.push_min_role, Some(Role::Write));
}

#[test]
fn a_server_error_is_an_error_not_a_setting() {
    let server = Server::start(|_, _| (500, "oops".into()));
    let mut g = adapter(&server);
    assert!(g.protection().is_err());
    assert!(g.main_head().is_err());
    assert!(
        g.ci_on_main(&MergeRules {
            pipeline_must_succeed: true,
            skipped_counts_as_success: false,
            ci_source: CiSource::Branch {
                path: ".gitlab-ci.yml".into()
            },
        })
        .is_err()
    );
    assert!(g.job_log(1).is_err());
    let e = g.close_change(&change(5)).unwrap_err();
    assert!(format!("{e:#}").contains("HTTP 500 oops"), "{e:#}");
}

#[test]
fn reads_merge_rules_policy_and_the_ci_file() {
    let server = Server::start(good_gitlab);
    let mut g = adapter(&server);
    let rules = g.merge_rules().unwrap();
    assert!(rules.pipeline_must_succeed && !rules.skipped_counts_as_success);
    assert_eq!(
        rules.ci_source,
        CiSource::External {
            project: "group/ci".into(),
            path: "gitlab-ci.yml".into()
        }
    );
    assert!(g.merge_policy().unwrap().commit_format_ok);
    // External, on the project's default branch.
    assert_eq!(
        g.ci_on_main(&rules).unwrap().as_deref(),
        Some("central: yes\n")
    );
    // External, pinned to a ref.
    let pinned = with_source(CiSource::External {
        project: "group/ci:v1".into(),
        path: "gitlab-ci.yml".into(),
    });
    assert_eq!(
        g.ci_on_main(&pinned).unwrap().as_deref(),
        Some("central: yes\n")
    );
    // A project the agent can't see means no usable CI file.
    let missing = with_source(CiSource::External {
        project: "group/missing".into(),
        path: "x.yml".into(),
    });
    assert_eq!(g.ci_on_main(&missing).unwrap(), None);
    let broken = with_source(CiSource::External {
        project: "group/broken".into(),
        path: "x.yml".into(),
    });
    assert!(g.ci_on_main(&broken).is_err());
    // On the branch, present and absent.
    let branch = with_source(CiSource::Branch {
        path: ".gitlab-ci.yml".into(),
    });
    assert_eq!(
        g.ci_on_main(&branch).unwrap().as_deref(),
        Some("stages: [test]\n")
    );
    let absent = with_source(CiSource::Branch {
        path: "nope.yml".into(),
    });
    assert_eq!(g.ci_on_main(&absent).unwrap(), None);
}

fn with_source(ci_source: CiSource) -> MergeRules {
    MergeRules {
        pipeline_must_succeed: true,
        skipped_counts_as_success: false,
        ci_source,
    }
}

fn change(id: u64) -> Change {
    Change {
        id,
        url: String::new(),
        branch: "feature".into(),
    }
}

#[test]
fn opens_watches_and_closes_a_change() {
    let server = Server::start(good_gitlab);
    let mut g = adapter(&server);
    let c = g.open_change("feature", "Title", "Body").unwrap();
    assert_eq!(c.id, 5);
    assert!(c.url.ends_with("/merge_requests/5"));
    let s = g.change_state(&c).unwrap();
    assert_eq!(s.head_sha, "def456");
    assert_eq!(s.pipeline, Some((77, RunStatus::Failed)));
    assert_eq!(s.blocker, Blocker::CiMustPass);
    assert!(!s.agent_can_merge);
    let pending = g.change_state(&change(6)).unwrap();
    assert_eq!(pending.pipeline, None);
    assert_eq!(pending.blocker, Blocker::Pending);
    let jobs = g.jobs(77).unwrap();
    assert_eq!(jobs[1].status, RunStatus::Other("manual".into()));
    assert_eq!(g.job_log(1).unwrap(), "all green\n");
    assert!(g.job_log(404).is_err());
    g.play_job(2).unwrap();
    assert_eq!(g.pipeline_status(77).unwrap(), RunStatus::Running);
    g.approve_change(&c).unwrap();
    assert_eq!(g.get_change(5).unwrap().branch, "feature");
    g.close_change(&c).unwrap();

    let seen = server.seen();
    let open = seen
        .iter()
        .find(|s| s.method == "POST" && s.path.ends_with("/merge_requests"))
        .unwrap();
    let req: serde_json::Value = serde_json::from_str(&open.body).unwrap();
    assert_eq!(req["target_branch"], "main");
    assert_eq!(req["remove_source_branch"], true);
    let close = seen.iter().find(|s| s.method == "PUT").unwrap();
    assert!(close.body.contains("\"state_event\":\"close\""));
    // open, play, approve and close were writes.
    assert_eq!(g.writes().log.len(), 4);
}

#[test]
fn prefers_a_merge_request_pipeline() {
    let server = Server::start(good_gitlab);
    let mut g = adapter(&server);
    assert_eq!(g.run_pipeline("feature").unwrap(), 78);
    assert_eq!(g.run_pipeline("lonely").unwrap(), 79);
}

#[test]
fn deleting_a_branch_that_is_gone_is_fine() {
    let server = Server::start(good_gitlab);
    let mut g = adapter(&server);
    g.delete_branch("feature").unwrap();
    g.delete_branch("gone").unwrap();
    assert!(g.delete_branch("locked").is_err());
    assert_eq!(g.writes().log.len(), 3);
}

#[test]
fn a_rate_limit_stops_every_later_write() {
    let server = Server::start(|_, _| (429, "slow down".into()));
    let mut g = adapter(&server);
    assert!(g.main_head().is_err());
    let e = g.delete_branch("x").unwrap_err();
    assert!(format!("{e:#}").contains("stopped"), "{e:#}");
    assert!(g.spend("anything").is_err());
}

#[test]
fn the_write_budget_caps_the_run() {
    let server = Server::start(good_gitlab);
    let mut c = cfg(&server.base, "PATH");
    c.max_writes = 1;
    let mut g = GitLab::new(&c).unwrap();
    g.play_job(2).unwrap();
    assert!(g.play_job(2).is_err());
    assert_eq!(
        server.seen().len(),
        1,
        "the refused write never reached the host"
    );
}

#[test]
fn names_git_access_and_owner_steps() {
    let g = GitLab::new(&cfg("http://x", "PATH")).unwrap();
    assert_eq!(g.git_url(), "https://gitlab.example/group/proj.git");
    assert!(g.git_auth_header().starts_with("Authorization: Basic "));
    assert_eq!(
        g.push_variable_option("A", "b").as_deref(),
        Some("ci.variable=A=b")
    );
    for h in [
        Hint::ProtectMain,
        Hint::NoForcePush,
        Hint::OnlyOwnersMaintain,
        Hint::PipelinesMustSucceed,
        Hint::CentralCiConfig,
        Hint::RestrictPipelineVariables,
        Hint::SquashOnly,
        Hint::ApproveStanding,
    ] {
        let text = g.hint(h);
        assert!(
            text.contains("https://gitlab.example/group/proj"),
            "{h:?}: {text}"
        );
    }
    assert!(g.hint(Hint::OnlyOwnersMaintain).contains("owner, merger"));
}

#[test]
fn maps_every_run_and_merge_status() {
    for s in ["created", "pending", "running", "scheduled", "preparing"] {
        assert_eq!(run_status(s), RunStatus::Running);
    }
    assert_eq!(run_status("success"), RunStatus::Success);
    assert_eq!(run_status("canceling"), RunStatus::Canceled);
    assert_eq!(run_status("skipped"), RunStatus::Skipped);
    assert_eq!(run_status("manual"), RunStatus::Other("manual".into()));
    assert_eq!(blocker("not_approved"), Blocker::NotApproved);
    assert_eq!(
        blocker("draft_status"),
        Blocker::Other("draft_status".into())
    );
    assert_eq!(role(10), Role::Read);
    assert_eq!(role(0), Role::None);
    assert_eq!(
        ci_source("ci/custom.yml"),
        CiSource::Branch {
            path: "ci/custom.yml".into()
        }
    );
}
