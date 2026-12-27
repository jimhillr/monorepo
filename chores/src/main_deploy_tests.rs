use serde_json::json;

use super::*;
use crate::ci_passes::tests::{BRANCH, Fixture, REPO, jobs, run as run_json};

const BEFORE: &str = "1111111111111111111111111111111111111111";
const HEAD: &str = "2222222222222222222222222222222222222222";

fn pull(number: u64) -> Pull {
    Pull {
        number,
        html_url: format!("https://github.com/{REPO}/pull/{number}"),
        head: Head {
            branch: BRANCH.to_string(),
        },
    }
}

fn mrs(n: u64) -> Vec<String> {
    vec![format!("https://github.com/{REPO}/pull/{n}")]
}

fn gate_run() -> Vec<String> {
    vec![format!("forge coordinator lease 1684 on {HEAD}")]
}

fn head_of(
    parents: &[&str],
    merge_requests: &[String],
    gate_runs: &[String],
    pr: Option<&Pull>,
) -> Result<String, String> {
    let parents: Vec<String> = parents.iter().map(ToString::to_string).collect();
    landed_head(&Input {
        repo: REPO,
        before: BEFORE,
        parents: &parents,
        merge_requests,
        gate_runs,
        pr,
    })
}

#[test]
fn the_approved_head_comes_from_the_gates_trailer() {
    let pr = pull(7);
    let head = head_of(&[BEFORE], &mrs(7), &gate_run(), Some(&pr));
    assert_eq!(head.as_deref(), Ok(HEAD));
    for bad in [
        vec![],
        vec!["forge coordinator lease 1".to_string()],
        vec!["lease 1 on main".to_string()],
        [gate_run(), gate_run()].concat(),
    ] {
        assert!(
            head_of(&[BEFORE], &mrs(7), &bad, Some(&pr)).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn batch_or_direct_pushes_run_full_ci() {
    let pr = pull(7);
    let err =
        |parents: &[&str], mrs: &[String]| head_of(parents, mrs, &gate_run(), Some(&pr)).is_err();
    assert!(err(&["3333333333333333333333333333333333333333"], &mrs(7)));
    assert!(err(&[BEFORE, HEAD], &mrs(7)));
    assert!(err(&[BEFORE], &[mrs(7), mrs(8)].concat()));
    assert!(err(&[BEFORE], &[]), "no Merge-request trailer");
}

#[test]
fn the_pr_must_be_the_one_the_trailer_names_on_this_repo() {
    assert!(head_of(&[BEFORE], &mrs(7), &gate_run(), Some(&pull(8))).is_err());
    assert!(head_of(&[BEFORE], &mrs(7), &gate_run(), None).is_err());
    let gitlab = vec!["https://gitlab.com/jim.hill.r/monorepo/-/merge_requests/7".to_string()];
    assert!(head_of(&[BEFORE], &gitlab, &gate_run(), Some(&pull(7))).is_err());
}

#[test]
fn a_new_branch_runs_full_ci() {
    let landed = landed_head(&Input {
        repo: REPO,
        before: &"0".repeat(40),
        parents: &["0".repeat(40)],
        merge_requests: &mrs(7),
        gate_runs: &gate_run(),
        pr: Some(&pull(7)),
    });
    assert!(landed.is_err());
}

/// Lands `BRANCH` the way the gate does (one squash on main, naming the
/// approved head), then plans the deploy. The PR's runs are the ones given,
/// and the skipped one GitHub makes when the gate moves the branch.
fn land(f: &Fixture, runs: &[(u64, &str, u32)], pages: &[serde_json::Value]) -> Plan {
    let head = f.git(&["rev-parse", BRANCH]);
    f.git(&["checkout", "-q", "main"]);
    let before = f.git(&["rev-parse", "main"]);
    f.git(&["merge", "-q", "--squash", BRANCH]);
    let landed = f.commit(&format!(
        "change (#7)\n\nMerge-request: https://github.com/{REPO}/pull/7\nGate-run: forge coordinator lease 1 on {head}"
    ));
    let mut list: Vec<_> = runs
        .iter()
        .map(|(id, head, hour)| run_json(*id, head, *hour, None))
        .collect();
    list.push(run_json(99, &landed, 23, None));
    let mut files: Vec<PathBuf> = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        files.push(f.save(&format!("jobs-{i}.json"), page));
    }
    files.push(f.save("jobs-99.json", &jobs(99, &[("plan", "skipped")])));
    let pr = json!({"number": 7, "html_url": "https://github.com/x/pull/7",
        "head": {"ref": BRANCH, "sha": landed}});
    decide(
        f.root(),
        &Args {
            landed: "HEAD".to_string(),
            before,
            repo: REPO.to_string(),
            pr: Some(f.save("pr.json", &pr)),
            runs: Some(f.save("runs.json", &json!({"workflow_runs": list}))),
            jobs: files,
            json: None,
        },
    )
    .unwrap()
}

const GREEN: &[(&str, &str)] = &[("plan", "success"), ("lib", "success"), ("solo", "success")];

/// The gate moves the PR's branch onto the landing before main moves (forge
/// decision 0018), which hid the PR's passes and ran the full ci on every
/// landing from 2026-12-23.
#[test]
fn a_landing_whose_branch_already_moved_skips_ci() {
    let f = Fixture::new();
    let head = f.change(BRANCH, "lib/src/lib.rs", "// new\n");
    let plan = land(&f, &[(1, &head, 9)], &[jobs(1, GREEN)]);
    assert_eq!(plan.mode, Mode::DeployOnly, "{:?}", plan.reasons);
    assert_eq!(plan.verified, ["lib", "solo"]);
    assert_eq!(plan.head, head);
    let out = render(&plan);
    assert!(
        out.contains("deploy-only") && out.contains("[`lib`]("),
        "{out}"
    );
}

#[test]
fn a_project_main_changed_since_the_head_runs_ci_again() {
    let f = Fixture::new();
    let head = f.change(BRANCH, "lib/src/lib.rs", "// new\n");
    f.change("main", "solo/src/lib.rs", "// main\n");
    let plan = land(&f, &[(1, &head, 9)], &[jobs(1, GREEN)]);
    assert_eq!(plan.verified, ["lib"]);
    // What it scored is still kept, from the run that checked it.
    let tested: Vec<_> = plan
        .tested
        .iter()
        .map(|t| (t.project.as_str(), t.run))
        .collect();
    assert_eq!(tested, [("solo", 1)]);
}

#[test]
fn a_pass_the_head_reused_counts_and_one_it_could_not_does_not() {
    let f = Fixture::new();
    let first = f.change(BRANCH, "solo/src/lib.rs", "// one\n");
    let head = f.change(BRANCH, "lib/src/lib.rs", "// two\n");
    let last = [("plan", "success")];
    let plan = land(
        &f,
        &[(1, &first, 9), (2, &head, 10)],
        &[jobs(1, GREEN), jobs(2, &last)],
    );
    // `lib` changed after run 1, and run 2 has no pass for it.
    assert_eq!(plan.verified, ["solo"]);
    assert_eq!(plan.tested.len(), 1);
}

#[test]
fn a_change_to_ci_itself_counts_only_the_heads_own_passes() {
    let f = Fixture::new();
    let path = ".github/workflows/pull-request-ci.yml";
    let first = f.change(BRANCH, path, "name: changed\n");
    let head = f.change(BRANCH, "lib/src/lib.rs", "// two\n");
    let last = [("plan", "success"), ("lib", "success")];
    let plan = land(
        &f,
        &[(1, &first, 9), (2, &head, 10)],
        &[jobs(1, GREEN), jobs(2, &last)],
    );
    assert_eq!(plan.verified, ["lib"]);
}

#[test]
fn no_passing_audit_means_full_ci() {
    for plan_job in ["failure", "cancelled"] {
        let f = Fixture::new();
        let head = f.change(BRANCH, "lib/src/lib.rs", "// new\n");
        let list = [("plan", plan_job), ("lib", "success")];
        let plan = land(&f, &[(1, &head, 9)], &[jobs(1, &list)]);
        assert_eq!(plan.mode, Mode::Full, "{plan_job}");
        assert!(plan.verified.is_empty());
    }
}
