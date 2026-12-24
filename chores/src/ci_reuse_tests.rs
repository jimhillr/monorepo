use serde_json::json;

use super::*;
use crate::ci_passes::tests::{BRANCH, Fixture, REPO, jobs, run as run_json};

/// The answer for run 2, whose first push (run 1) passed `lib` and `solo`.
fn second_push(f: &Fixture, first: &str) -> Reuse {
    let head = f.git(&["rev-parse", BRANCH]);
    f.merge(BRANCH);
    let runs =
        json!({"workflow_runs": [run_json(1, first, 9, None), run_json(2, &head, 10, None)]});
    let list = [("plan", "success"), ("lib", "success"), ("solo", "success")];
    let runs = f.save("runs.json", &runs);
    let page = f.save("jobs-1.json", &jobs(1, &list));
    let history = History::read(&runs, &[page], REPO, BRANCH).unwrap();
    let affected = ["app", "lib", "solo"].map(str::to_string).to_vec();
    decide(f.root(), affected, &history, 2).unwrap()
}

#[test]
fn a_second_push_runs_only_what_it_changed_and_what_depends_on_it() {
    let f = Fixture::new();
    let first = f.change(BRANCH, "solo/src/lib.rs", "// one\n");
    f.change(BRANCH, "lib/src/lib.rs", "// two\n");
    let reuse = second_push(&f, &first);
    assert_eq!(reuse.projects, ["app", "lib"]);
    let covered: Vec<&str> = reuse.reused.iter().map(|p| p.project.as_str()).collect();
    assert_eq!(covered, ["solo"]);
    assert_eq!(reuse.reused[0].head, first);
    let text = render(&reuse);
    assert!(
        text.contains("| `solo` |") && text.contains("actions/runs/1"),
        "{text}"
    );
    assert!(text.contains("Still to run: 2."), "{text}");
}

#[test]
fn a_change_to_ci_itself_runs_everything() {
    let f = Fixture::new();
    let path = ".github/workflows/mise-projects.yml";
    let first = f.change(BRANCH, path, "run: affected.sh # changed\n");
    f.change(BRANCH, "lib/src/lib.rs", "// two\n");
    let reuse = second_push(&f, &first);
    assert_eq!(reuse.projects, ["app", "lib", "solo"]);
    assert!(render(&reuse).contains("CI's own definition"));
}

#[test]
fn a_run_or_merge_that_cannot_be_placed_runs_everything() {
    let f = Fixture::new();
    let first = f.change(BRANCH, "solo/src/lib.rs", "// one\n");
    let runs = json!({"workflow_runs": [run_json(1, &first, 9, None)]});
    let runs = f.save("runs.json", &runs);
    let page = f.save("jobs-1.json", &jobs(1, &[("solo", "success")]));
    let history = History::read(&runs, &[page], REPO, BRANCH).unwrap();
    let solo = || vec!["solo".to_string()];
    // HEAD is a branch commit, not a merge.
    assert_eq!(
        decide(f.root(), solo(), &history, 1).unwrap().projects,
        solo()
    );
    // This run isn't listed.
    f.merge(BRANCH);
    assert_eq!(
        decide(f.root(), solo(), &history, 2).unwrap().projects,
        solo()
    );
}
