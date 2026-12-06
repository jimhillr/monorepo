use std::collections::BTreeSet;

use super::*;

const REPO: &str = "jimhillr/monorepo";
const BEFORE: &str = "1111111111111111111111111111111111111111";
const HEAD: &str = "2222222222222222222222222222222222222222";

fn pull(number: u64) -> Pull {
    Pull {
        number,
        html_url: format!("https://github.com/{REPO}/pull/{number}"),
        head: Head {
            sha: HEAD.to_string(),
        },
    }
}

fn check(name: &str, conclusion: &str) -> CheckRun {
    CheckRun {
        name: name.to_string(),
        head_sha: HEAD.to_string(),
        conclusion: Some(conclusion.to_string()),
        app: Some(App {
            slug: "github-actions".to_string(),
        }),
    }
}

fn green() -> Vec<CheckRun> {
    vec![
        check("ci / plan", "success"),
        check("ci / ci (bear_down/cloudflare)", "success"),
        check("ci / ci (cookbook/cloudflare)", "success"),
        check("PR summary", "success"),
    ]
}

fn mrs(n: u64) -> Vec<String> {
    vec![format!("https://github.com/{REPO}/pull/{n}")]
}

fn plan(
    parents: &[String],
    merge_requests: &[String],
    pr: Option<&Pull>,
    checks: &[CheckRun],
    stale: Option<&BTreeSet<String>>,
) -> Plan {
    decide(&Input {
        repo: REPO,
        before: BEFORE,
        parents,
        merge_requests,
        pr,
        checks,
        stale,
    })
}

fn one_parent() -> Vec<String> {
    vec![BEFORE.to_string()]
}

#[test]
fn single_landing_with_green_checks_skips_ci() {
    let pr = pull(7);
    let stale = BTreeSet::new();
    let p = plan(&one_parent(), &mrs(7), Some(&pr), &green(), Some(&stale));
    assert_eq!(p.mode, Mode::DeployOnly);
    assert_eq!(p.verified, ["bear_down/cloudflare", "cookbook/cloudflare"]);
    assert_eq!(p.head, HEAD);
}

#[test]
fn a_project_main_changed_since_the_head_runs_ci_again() {
    let pr = pull(7);
    let stale: BTreeSet<String> = ["cookbook/cloudflare".to_string()].into();
    let p = plan(&one_parent(), &mrs(7), Some(&pr), &green(), Some(&stale));
    assert_eq!(p.mode, Mode::DeployOnly);
    assert_eq!(p.verified, ["bear_down/cloudflare"]);
    assert!(p.reasons.iter().any(|r| r.contains("cookbook/cloudflare")));
}

#[test]
fn a_failed_or_missing_project_check_is_not_verified() {
    let pr = pull(7);
    let stale = BTreeSet::new();
    let mut checks = green();
    checks[1] = check("ci / ci (bear_down/cloudflare)", "failure");
    let p = plan(&one_parent(), &mrs(7), Some(&pr), &checks, Some(&stale));
    assert_eq!(p.verified, ["cookbook/cloudflare"]);
}

#[test]
fn checks_from_another_app_or_commit_do_not_count() {
    let pr = pull(7);
    let stale = BTreeSet::new();
    let mut checks = green();
    checks[1].app = Some(App {
        slug: "someone-else".to_string(),
    });
    checks[2].head_sha = BEFORE.to_string();
    let p = plan(&one_parent(), &mrs(7), Some(&pr), &checks, Some(&stale));
    assert_eq!(p.verified, Vec::<String>::new());
}

#[test]
fn no_passing_plan_check_means_full_ci() {
    let pr = pull(7);
    let stale = BTreeSet::new();
    let mut checks = green();
    checks[0] = check("ci / plan", "failure");
    let p = plan(&one_parent(), &mrs(7), Some(&pr), &checks, Some(&stale));
    assert_eq!(p.mode, Mode::Full);
    assert_eq!(p.verified, Vec::<String>::new());
}

#[test]
fn batch_or_direct_pushes_run_full_ci() {
    let pr = pull(7);
    let stale = BTreeSet::new();
    let other = vec!["3333333333333333333333333333333333333333".to_string()];
    let p = plan(&other, &mrs(7), Some(&pr), &green(), Some(&stale));
    assert_eq!(p.mode, Mode::Full);
    let merge = vec![BEFORE.to_string(), HEAD.to_string()];
    assert_eq!(
        plan(&merge, &mrs(7), Some(&pr), &green(), Some(&stale)).mode,
        Mode::Full
    );
    let two = vec![mrs(7)[0].clone(), mrs(8)[0].clone()];
    assert_eq!(
        plan(&one_parent(), &two, Some(&pr), &green(), Some(&stale)).mode,
        Mode::Full
    );
    assert_eq!(
        plan(&one_parent(), &[], None, &[], None).mode,
        Mode::Full,
        "no Merge-request trailer"
    );
}

#[test]
fn the_pr_must_be_the_one_the_trailer_names_on_this_repo() {
    let pr = pull(8);
    let stale = BTreeSet::new();
    assert_eq!(
        plan(&one_parent(), &mrs(7), Some(&pr), &green(), Some(&stale)).mode,
        Mode::Full
    );
    let gitlab = vec!["https://gitlab.com/jim.hill.r/monorepo/-/merge_requests/7".to_string()];
    assert_eq!(
        plan(
            &one_parent(),
            &gitlab,
            Some(&pull(7)),
            &green(),
            Some(&stale)
        )
        .mode,
        Mode::Full
    );
}

#[test]
fn an_unknown_head_or_new_branch_runs_full_ci() {
    let pr = pull(7);
    assert_eq!(
        plan(&one_parent(), &mrs(7), Some(&pr), &green(), None).mode,
        Mode::Full
    );
    let zeros = "0".repeat(40);
    let stale = BTreeSet::new();
    let p = decide(&Input {
        repo: REPO,
        before: &zeros,
        parents: &one_parent(),
        merge_requests: &mrs(7),
        pr: Some(&pr),
        checks: &green(),
        stale: Some(&stale),
    });
    assert_eq!(p.mode, Mode::Full);
}

#[test]
fn render_lists_the_verified_projects() {
    let pr = pull(7);
    let stale = BTreeSet::new();
    let p = plan(&one_parent(), &mrs(7), Some(&pr), &green(), Some(&stale));
    let out = render(&p);
    assert!(out.contains("deploy-only"));
    assert!(out.contains("`bear_down/cloudflare`"));
}
