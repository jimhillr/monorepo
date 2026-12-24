use std::path::PathBuf;

use serde_json::{Value, json};

use super::*;

pub const REPO: &str = "jimhillr/monorepo";
pub const BRANCH: &str = "claude/x";

/// A repository with the real `affected.sh` and a few small projects:
/// `lib`, `app` (which depends on it), `ws` with the member `ws/web`, `solo`
/// and `evals`.
pub struct Fixture {
    dir: tempfile::TempDir,
}

impl Fixture {
    pub fn new() -> Self {
        let f = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        f.git(&["init", "-q", "-b", "main"]);
        f.git(&["config", "user.name", "Test"]);
        f.git(&["config", "user.email", "test@example.com"]);
        f.git(&["config", "commit.gpgsign", "false"]);
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../standards/scripts/affected.sh");
        f.write(
            "standards/scripts/affected.sh",
            &std::fs::read_to_string(real).unwrap(),
        );
        f.write("standards/scripts/helper.sh", "echo helper\n");
        f.write("standards/scripts/wrap.sh", "bash helper.sh\n");
        f.write("standards/scripts/unused.sh", "echo unused\n");
        f.write("standards/tasks/rust.toml", "[ci]\nrun = 'true'\n");
        f.write(
            PROJECTS_WORKFLOW,
            "run: bash standards/scripts/affected.sh\n",
        );
        f.write(WORKFLOW, "name: Pull Request CI\n");
        f.write(".github/dependabot.yml", "version: 2\n");
        f.write(".gitattributes", "* text=auto\n");
        f.write(
            "mise.toml",
            "[monorepo]\nconfig_roots = [\"lib\"]\n[tasks.a]\nrun = 'a'\n",
        );
        for p in ["lib", "app", "ws", "ws/web", "solo", "evals", "standards"] {
            let tasks = "../".repeat(p.split('/').count());
            f.write(
                &format!("{p}/mise.toml"),
                &format!("includes = [\"{tasks}standards/tasks/rust.toml\"]\n"),
            );
            f.write(&format!("{p}/src/lib.rs"), "\n");
        }
        f.write(
            "app/Cargo.toml",
            "[dependencies]\nlib = { path = \"../lib\" }\n",
        );
        f.write(
            "solo/mise.toml",
            "[t]\nrun = 'bash standards/scripts/wrap.sh'\n",
        );
        f.write("ws/Cargo.lock", "1\n");
        f.commit("start");
        f
    }

    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(self.root(), args).unwrap()
    }

    pub fn write(&self, path: &str, text: &str) {
        let path = self.root().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn commit(&self, message: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// Commits one file on `branch`, which is made from main if missing.
    pub fn change(&self, branch: &str, path: &str, text: &str) -> String {
        if self.git(&["branch", "--list", branch]).is_empty() {
            self.git(&["branch", branch, "main"]);
        }
        self.git(&["checkout", "-q", branch]);
        self.write(path, text);
        self.commit(path)
    }

    /// What GitHub checks out for a pull request: `head` merged into main.
    pub fn merge(&self, head: &str) -> String {
        self.git(&["checkout", "-q", "--detach", "main"]);
        self.git(&["merge", "-q", "--no-ff", "-m", "merge", head]);
        self.git(&["rev-parse", "HEAD"])
    }

    pub fn save(&self, name: &str, value: &Value) -> PathBuf {
        let path = self.root().join(".git").join(name);
        std::fs::write(&path, value.to_string()).unwrap();
        path
    }
}

/// A run of Pull Request CI, `hour` o'clock on one day, that tested `merge`.
pub fn run(id: u64, head: &str, hour: u32, merge: Option<&str>) -> Value {
    let used = merge.map(|sha| {
        json!([{
            "path": format!("{REPO}/{PROJECTS_WORKFLOW}@refs/pull/7/merge"),
            "sha": sha, "ref": "refs/pull/7/merge",
        }])
    });
    json!({
        "id": id, "path": WORKFLOW, "event": "pull_request",
        "head_branch": BRANCH, "head_sha": head,
        "created_at": format!("2026-12-24T{hour:02}:00:00Z"),
        "html_url": format!("https://github.com/{REPO}/actions/runs/{id}"),
        "head_repository": {"full_name": REPO},
        "referenced_workflows": used,
    })
}

/// Jobs by name (`plan`, or a project) and conclusion.
pub fn jobs(run: u64, list: &[(&str, &str)]) -> Value {
    let jobs: Vec<Value> = list
        .iter()
        .map(|(name, conclusion)| {
            let name = match *name {
                "plan" => PLAN_JOB.to_string(),
                p => format!("ci / ci ({p})"),
            };
            json!({"run_id": run, "name": name, "conclusion": conclusion})
        })
        .collect();
    json!({"total_count": jobs.len(), "jobs": jobs})
}

const ALL: &[(&str, &str)] = &[
    ("plan", "success"),
    ("app", "success"),
    ("evals", "success"),
    ("lib", "success"),
    ("solo", "success"),
    ("ws", "success"),
    ("ws/web", "success"),
];
const NAMES: &[&str] = &["app", "evals", "lib", "solo", "ws", "ws/web"];

fn history(runs: &[Value], pages: &[Value]) -> History {
    let list = serde_json::from_value(json!({"workflow_runs": runs})).unwrap();
    let jobs = pages
        .iter()
        .flat_map(|p| serde_json::from_value::<JobPage>(p.clone()).unwrap().jobs)
        .collect();
    History::new(list, jobs, REPO, BRANCH)
}

/// Projects reused on HEAD, a merge into main, at noon.
fn reused(f: &Fixture, history: &History) -> Vec<String> {
    let commit = f.git(&["rev-parse", "HEAD"]);
    let main = f.git(&["rev-parse", "HEAD^1"]);
    let target = Target {
        root: f.root(),
        commit: &commit,
        main: &main,
    };
    let candidates: Vec<&Run> = history.runs.iter().collect();
    find(history, &candidates, &target, "2026-12-24T12:00:00Z", None)
        .unwrap()
        .into_iter()
        .map(|p| p.project)
        .collect()
}

/// What is reused after an all-green first push, a change to `path` on the
/// branch or on main, and a new merge.
fn after(on: &str, path: &str, text: &str, with_merge: bool) -> Vec<String> {
    let f = Fixture::new();
    let first = f.change(BRANCH, "notes.md", "first\n");
    let merge = f.merge(&first);
    f.change(on, path, text);
    f.merge(BRANCH);
    let tested = with_merge.then_some(merge.as_str());
    reused(&f, &history(&[run(1, &first, 11, tested)], &[jobs(1, ALL)]))
}

#[test]
fn a_change_reruns_its_project_and_what_depends_on_it() {
    for on in [BRANCH, "main"] {
        for with_merge in [true, false] {
            let kept = after(on, "lib/src/lib.rs", "// new\n", with_merge);
            assert_eq!(kept, ["evals", "solo", "ws", "ws/web"], "{on} {with_merge}");
        }
    }
}

#[test]
fn nothing_changed_reuses_everything() {
    assert_eq!(after(BRANCH, "lib/README.md", "docs\n", true), NAMES);
    // Files no project's ci reads.
    assert_eq!(after("main", ".github/dependabot.yml", "x\n", true), NAMES);
    assert_eq!(after("main", "issues/a.md", "x\n", true), NAMES);
}

#[test]
fn a_change_to_ci_or_an_unknown_shared_file_reuses_nothing() {
    for path in [
        WORKFLOW,
        PROJECTS_WORKFLOW,
        "standards/scripts/affected.sh",
        "chores/src/ci_passes.rs",
        ".gitattributes",
        "rust-toolchain.toml",
        "new-folder/data.json",
        "evals/src/lib.rs",
        // The evals CLI is built with the shared tasks too.
        "standards/tasks/rust.toml",
    ] {
        let kept = after("main", path, "# affected.sh\n", true);
        assert_eq!(kept, Vec::<String>::new(), "{path}");
    }
}

#[test]
fn a_shared_script_reruns_the_projects_that_run_it_through_another() {
    let kept = after("main", "standards/scripts/helper.sh", "echo new\n", true);
    assert_eq!(kept, ["app", "evals", "lib", "ws", "ws/web"]);
    let kept = after("main", "standards/scripts/unused.sh", "echo new\n", true);
    assert_eq!(kept, NAMES);
}

#[test]
fn a_workspace_lockfile_or_budget_reruns_its_members() {
    for path in ["ws/Cargo.lock", "ws/evals.toml", "ws/.cargo/config.toml"] {
        let kept = after("main", path, "2\n", true);
        assert_eq!(kept, ["app", "evals", "lib", "solo"], "{path}");
    }
}

#[test]
fn the_list_of_projects_changes_nothing_but_other_settings_do() {
    let list = "[monorepo]\nconfig_roots = [\"lib\", \"new\"]\n[tasks.a]\nrun = 'a'\n";
    assert_eq!(after("main", "mise.toml", list, true), NAMES);
    let task = "[monorepo]\nconfig_roots = [\"lib\"]\n[tasks.a]\nrun = 'b'\n";
    assert_eq!(after("main", "mise.toml", task, true), Vec::<String>::new());
}

#[test]
fn a_file_moved_out_of_a_project_changes_it() {
    let f = Fixture::new();
    let first = f.change(
        BRANCH,
        "solo/data.txt",
        "a long enough line to look moved\n",
    );
    let merge = f.merge(&first);
    f.git(&["checkout", "-q", BRANCH]);
    f.git(&["mv", "solo/data.txt", "ws/data.txt"]);
    f.commit("move");
    f.merge(BRANCH);
    let h = history(&[run(1, &first, 11, Some(&merge))], &[jobs(1, ALL)]);
    assert_eq!(reused(&f, &h), ["app", "evals", "lib", "ws/web"]);
}

/// Main changed `solo`, the run met that change, and main changed it back:
/// the pass is for inputs nobody has now.
#[test]
fn a_change_main_made_and_took_back_still_counts() {
    for with_merge in [true, false] {
        let f = Fixture::new();
        let first = f.change(BRANCH, "notes.md", "first\n");
        f.change("main", "solo/src/lib.rs", "// other\n");
        let merge = f.merge(&first);
        f.change("main", "solo/src/lib.rs", "\n");
        f.merge(BRANCH);
        let tested = with_merge.then_some(merge.as_str());
        let h = history(&[run(1, &first, 11, tested)], &[jobs(1, ALL)]);
        assert!(
            !reused(&f, &h).contains(&"solo".to_string()),
            "{with_merge}"
        );
    }
}

#[test]
fn a_named_merge_counts_only_when_its_parents_prove_it() {
    let f = Fixture::new();
    let first = f.change(BRANCH, "notes.md", "first\n");
    let real = f.merge(&first);
    f.change("main", "solo/src/lib.rs", "// main\n");
    let main = f.git(&["rev-parse", "main"]);
    let last = f.merge(BRANCH);
    let target = Target {
        root: f.root(),
        commit: &last,
        main: &main,
    };
    let named = |sha: &str| {
        let run: Run = serde_json::from_value(run(1, &first, 11, Some(sha))).unwrap();
        tested_merge(&target, &run)
    };
    assert_eq!(named(&real), Some(real.clone()));
    // Not a merge, not a commit, and a merge of something else.
    assert_eq!(named(&main), None);
    assert_eq!(named(&"0".repeat(40)), None);
    let other = f.change("claude/y", "other.md", "y\n");
    assert_eq!(named(&f.merge(&other)), None);
    // A merge into a branch that never was main.
    f.git(&["checkout", "-q", "claude/y"]);
    f.git(&["merge", "-q", "--no-ff", "-m", "merge", &first]);
    assert_eq!(named(&f.git(&["rev-parse", "HEAD"])), None);
}

#[test]
fn the_newest_finished_run_decides() {
    let f = Fixture::new();
    let first = f.change(BRANCH, "notes.md", "first\n");
    let second = f.change(BRANCH, "notes.md", "second\n");
    f.merge(BRANCH);
    let runs = [run(1, &first, 9, None), run(2, &second, 10, None)];
    let older = jobs(
        1,
        &[("app", "success"), ("lib", "success"), ("ws", "failure")],
    );
    let newer = jobs(
        2,
        &[("app", "failure"), ("lib", "cancelled"), ("ws", "success")],
    );
    // A later failure on the same inputs wins; a cancelled job says nothing.
    assert_eq!(reused(&f, &history(&runs, &[older, newer])), ["lib", "ws"]);
}

#[test]
fn only_pull_request_ci_runs_in_this_repository_count() {
    let f = Fixture::new();
    let first = f.change(BRANCH, "notes.md", "first\n");
    f.merge(BRANCH);
    let good = run(1, &first, 11, None);
    let kept = |r: Value| reused(&f, &history(&[r], &[jobs(1, ALL)])).len();
    assert_eq!(kept(good.clone()), NAMES.len());
    for (field, value) in [
        ("path", json!(".github/workflows/forged.yml")),
        ("event", json!("workflow_dispatch")),
        ("head_branch", json!("claude/y")),
        ("head_repository", json!({"full_name": "someone/monorepo"})),
        ("head_repository", Value::Null),
        // Too old, later than the run it would stand in for, unreadable.
        ("created_at", json!("2026-12-23T11:59:59Z")),
        ("created_at", json!("2026-12-24T12:00:01Z")),
        ("created_at", json!("yesterday")),
        // Its head is gone.
        ("head_sha", json!("0".repeat(40))),
    ] {
        let mut bad = good.clone();
        bad[field] = value;
        assert_eq!(kept(bad), 0, "{field}");
    }
    // Another run's jobs.
    assert!(reused(&f, &history(&[good], &[jobs(2, ALL)])).is_empty());
}

#[test]
fn timestamps_read_as_seconds() {
    assert_eq!(seconds("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(seconds("2024-02-29T00:00:00Z"), Some(1_709_164_800));
    assert_eq!(seconds("2026-12-24T07:32:13Z"), Some(1_798_097_533));
    assert_eq!(seconds("2026-13-24T07:32:13Z"), None);
    assert!(recent("2026-12-31T23:00:00Z", "2027-01-01T22:00:00Z"));
}

#[test]
fn jobs_read_one_page_after_another() {
    let f = Fixture::new();
    let path = f.root().join(".git/jobs.json");
    let text = format!(
        "{}\n{}",
        jobs(1, &[("app", "success")]),
        jobs(1, &[("lib", "success")])
    );
    std::fs::write(&path, text).unwrap();
    assert_eq!(read_jobs(&path).unwrap().len(), 2);
    std::fs::write(&path, "{\"message\": \"Not Found\"}").unwrap();
    assert!(read_jobs(&path).is_err());
}
