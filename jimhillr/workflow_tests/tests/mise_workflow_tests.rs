//! Tests for the mise-based CI/CD workflows: pull-request-ci.yml,
//! push-main.yml, nightly-ci.yml and weekly-cd.yml, which all call
//! mise-projects.yml, and evals-store.yml, which stores their eval results.

use std::fs;
use workflow_tests::*;

fn load(name: &str) -> (String, serde_yaml::Value) {
    let path = get_workflow_path(name);
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {}", path.display(), e));
    let parsed = serde_yaml::from_str(&content)
        .unwrap_or_else(|e| panic!("Failed to parse {}: {}", path.display(), e));
    (content, parsed)
}

fn calls_mise_projects(parsed: &serde_yaml::Value) -> serde_yaml::Value {
    let jobs = parsed["jobs"]
        .as_mapping()
        .unwrap_or_else(|| panic!("workflow has no jobs"));
    let callers: Vec<&serde_yaml::Value> = jobs
        .values()
        .filter(|job| job["uses"].as_str() == Some("./.github/workflows/mise-projects.yml"))
        .collect();
    assert_eq!(
        callers.len(),
        1,
        "exactly one job should call mise-projects.yml"
    );
    for (name, job) in jobs {
        let uses = job["uses"].as_str();
        assert!(
            uses == Some("./.github/workflows/mise-projects.yml")
                || uses == Some("./.github/workflows/evals-store.yml")
                || matches!(name.as_str(), Some("guard" | "decide" | "hand-over")),
            "job {name:?} should call mise-projects.yml or evals-store.yml (or be push-main's guard, decide or hand-over)"
        );
    }
    callers[0].clone()
}

#[test]
fn test_mise_projects_is_reusable_and_runs_mise_ci() {
    let (content, parsed) = load("mise-projects.yml");
    assert!(
        !parsed["on"]["workflow_call"].is_null(),
        "mise-projects.yml should be a reusable workflow"
    );
    assert!(
        content.contains("mise run //:audit"),
        "should run the audit"
    );
    assert!(content.contains("mise run ci"), "should run `mise run ci`");
    assert!(
        content.contains("mise run deploy"),
        "should run `mise run deploy` when asked"
    );
    assert!(
        parsed["jobs"]["project"]["strategy"]["fail-fast"].as_bool() == Some(false),
        "one failing project should not cancel the others"
    );
}

#[test]
fn test_no_workflow_uses_cast() {
    let dir = get_repo_root().join(".github/workflows");
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("read_dir: {}", e)) {
        let path = entry.unwrap_or_else(|e| panic!("entry: {}", e)).path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let content = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read: {}", e));
        assert!(
            !content.contains("cast ci") && !content.contains("cast cd"),
            "{} still runs Cast",
            path.display()
        );
    }
}

#[test]
fn test_pull_request_ci_checks_affected_projects() {
    let (_, parsed) = load("pull-request-ci.yml");
    assert!(!parsed["on"]["pull_request"].is_null());
    let job = parsed["jobs"]["ci"].clone();
    assert_eq!(
        job["uses"].as_str(),
        Some("./.github/workflows/mise-projects.yml"),
        "the ci job should call mise-projects.yml"
    );
    let base = job["with"]["base"].as_str().unwrap_or_default();
    assert!(
        base.contains("github.base_ref"),
        "should diff against the PR base"
    );
    assert!(job["with"]["deploy"].is_null(), "PRs must never deploy");
}

#[test]
fn test_pull_request_ci_writes_the_cost_summary_and_labels() {
    let (_, parsed) = load("pull-request-ci.yml");
    let job = &parsed["jobs"]["checks"];
    assert_eq!(job["name"].as_str(), Some("PR checks"));
    assert_eq!(
        job["permissions"]["pull-requests"].as_str(),
        Some("write"),
        "the job labels the PR"
    );
    let steps = serde_yaml::to_string(&job["steps"]).unwrap_or_default();
    assert!(
        steps.contains("summary --base") && steps.contains("GITHUB_STEP_SUMMARY"),
        "the job should write `cost summary` to the job summary"
    );
    assert!(
        steps.contains("needs-human") && steps.contains("cost"),
        "the job should set the cost and needs-human labels"
    );
}

#[test]
fn test_pull_request_ci_has_one_requirable_result_check() {
    let (_, parsed) = load("pull-request-ci.yml");
    let jobs = parsed["jobs"]
        .as_mapping()
        .unwrap_or_else(|| panic!("no jobs"));
    assert_eq!(
        jobs.len(),
        3,
        "expected the ci job, the unified PR checks job, and the CI result gate"
    );
    let gate = &parsed["jobs"]["ci-result"];
    assert_eq!(
        gate["name"].as_str(),
        Some("CI result"),
        "the ruleset on main requires this check name; rename both together"
    );
    let needs: Vec<&str> = gate["needs"]
        .as_sequence()
        .unwrap_or_else(|| panic!("the gate should need a list of jobs"))
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    assert_eq!(
        needs,
        ["ci", "checks"],
        "the gate waits for CI and the PR checks"
    );
    let cond = gate["if"].as_str().unwrap_or_default();
    assert!(
        cond.starts_with("always()") && cond.contains("draft == false"),
        "the gate must report even when a project fails, while skipping draft PRs: {cond}"
    );
    let steps = serde_yaml::to_string(&gate["steps"]).unwrap_or_default();
    assert!(
        steps.contains("needs.ci.result")
            && steps.contains("needs.checks.result")
            && steps.contains("= success"),
        "the gate should fail unless the ci job and PR checks succeeded"
    );
}

#[test]
fn test_pull_request_ci_scans_the_pr_commits_for_secrets() {
    let (_, parsed) = load("pull-request-ci.yml");
    let job = &parsed["jobs"]["checks"];
    let steps = serde_yaml::to_string(&job["steps"]).unwrap_or_default();
    assert!(
        steps.contains("fetch-depth: 0"),
        "the scan needs the PR's commits, so a full clone"
    );
    assert!(
        steps.contains("secrets-check.sh range \"origin/$BASE_REF\""),
        "PRs scan only their own commits (SEC-001)"
    );
}

#[test]
fn test_push_main_runs_ci_and_deploy() {
    let (_, parsed) = load("push-main.yml");
    assert_eq!(
        parsed["on"]["push"]["branches"][0].as_str(),
        Some("main"),
        "should run on pushes to main"
    );
    assert!(
        parsed["concurrency"].is_null(),
        "a concurrency group would cancel queued pushes and skip their CI and deploys"
    );
    let job = calls_mise_projects(&parsed);
    assert_eq!(job["with"]["deploy"].as_bool(), Some(true));
    assert!(
        job["with"]["base"]
            .as_str()
            .unwrap_or_default()
            .contains("github.event.before"),
        "should only check projects the push changed"
    );
    assert_eq!(
        job["with"]["changed_only"].as_bool(),
        Some(true),
        "a root mise.toml or standards/scripts change shouldn't re-run every project on main; nightly CI does that"
    );
}

#[test]
fn test_nightly_ci_checks_every_project() {
    let (_, parsed) = load("nightly-ci.yml");
    assert_eq!(parsed["name"].as_str(), Some("Nightly CI"));
    assert!(!parsed["on"]["schedule"].is_null());
    let job = calls_mise_projects(&parsed);
    assert_eq!(
        job["with"]["base"].as_str(),
        Some(""),
        "empty base runs all"
    );
    assert!(
        job["with"]["deploy"].is_null(),
        "deploys belong to weekly-cd.yml"
    );
}

#[test]
fn test_weekly_cd_redeploys_every_deploying_project() {
    let (_, parsed) = load("weekly-cd.yml");
    assert_eq!(parsed["name"].as_str(), Some("Weekly CD"));
    let crons: Vec<&str> = parsed["on"]["schedule"]
        .as_sequence()
        .into_iter()
        .flatten()
        .filter_map(|s| s["cron"].as_str())
        .collect();
    // The second is for the copyright year on pages built ahead (COPY-103).
    assert_eq!(crons, ["30 10 * * 0", "10 8 1 1 *"]);
    let job = calls_mise_projects(&parsed);
    assert_eq!(job["with"]["base"].as_str(), Some(""));
    assert_eq!(job["with"]["deploy"].as_bool(), Some(true));
    assert_eq!(
        job["with"]["deploy_only"].as_bool(),
        Some(true),
        "only projects with DEPLOY_URL or DEPLOY_PRIVATE"
    );
    assert!(
        job["secrets"]["CLOUDFLARE_ACCOUNT_ID"]
            .as_str()
            .is_some_and(|v| v.contains("CLOUDFLARE_ACCOUNT_ID")),
        "nightly deploy needs the CLOUDFLARE_ACCOUNT_ID secret"
    );
    // A reusable workflow sees a secret only when its caller passes it; the
    // value comes from the called job's `production` environment (an empty
    // token broke every deploy on 2026-12-12 when this wasn't passed).
    assert!(
        job["secrets"]["CLOUDFLARE_API_TOKEN"]
            .as_str()
            .is_some_and(|v| v.contains("CLOUDFLARE_API_TOKEN")),
        "nightly deploy must pass CLOUDFLARE_API_TOKEN so the production value reaches it"
    );

    let (content, projects) = load("mise-projects.yml");
    assert!(!projects["on"]["workflow_call"]["inputs"]["deploy_only"].is_null());
    assert!(
        content.contains("DEPLOY_ONLY"),
        "the plan job should narrow the list to deploying projects"
    );
}

#[test]
fn test_readme_has_nightly_ci_and_cd_badges() {
    let readme = fs::read_to_string(get_repo_root().join("README.md"))
        .unwrap_or_else(|e| panic!("read README.md: {e}"));
    for (label, file) in [
        ("Nightly CI", "nightly-ci.yml"),
        ("Weekly CD", "weekly-cd.yml"),
    ] {
        let badge = format!(
            "[![{label}](https://github.com/jimhillr/monorepo/actions/workflows/{file}/badge.svg)]"
        );
        assert!(
            readme.contains(&badge),
            "README should have the {label} badge"
        );
        assert!(
            get_workflow_path(file).exists(),
            "{file} should exist for its badge"
        );
    }
}

#[test]
fn test_no_workflow_commits_build_artifacts() {
    let dir = get_repo_root().join(".github/workflows");
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("read_dir: {}", e)) {
        let path = entry.unwrap_or_else(|e| panic!("entry: {}", e)).path();
        let content = fs::read_to_string(&path).unwrap_or_default();
        assert!(
            !content.contains("artifacts/*"),
            "{} handles committed build artifacts, which the repo no longer keeps",
            path.display()
        );
    }
}

/// Projects that publish a site: they include the shared cloudflare-pages tasks.
fn deploying_projects() -> Vec<std::path::PathBuf> {
    let root = get_repo_root();
    let mut found = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("read_dir: {}", e)) {
            let path = entry.unwrap_or_else(|e| panic!("entry: {}", e)).path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if path.is_dir() {
                if !name.starts_with('.') && name != "target" && name != "node_modules" {
                    stack.push(path);
                }
            } else if name == "mise.toml" {
                let content = fs::read_to_string(&path).unwrap_or_default();
                if content.contains("standards/tasks/cloudflare-pages.toml") {
                    found.push(path);
                }
            }
        }
    }
    found.sort();
    found
}

/// The string value of `key` in the `[env]` table of a mise.toml.
fn env_value(content: &str, key: &str) -> Option<String> {
    let mut in_env = false;
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_env = line == "[env]";
            continue;
        }
        if !in_env {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                return Some(v.trim().trim_matches('"').to_string());
            }
        }
    }
    None
}

#[test]
fn test_every_deploying_project_records_its_production_url() {
    let projects = deploying_projects();
    assert!(
        !projects.is_empty(),
        "expected at least one cloudflare project"
    );
    for path in projects {
        let content = fs::read_to_string(&path).unwrap_or_default();
        let url = env_value(&content, "DEPLOY_URL")
            .unwrap_or_else(|| panic!("{} should set [env] DEPLOY_URL", path.display()));
        assert!(
            url.starts_with("https://") && !url.ends_with('/'),
            "{}: DEPLOY_URL should be an https URL without a trailing slash, got {url}",
            path.display()
        );
    }
}

/// A Worker with no public address sets `DEPLOY_PRIVATE`, and deploys after
/// one gate landing and each week like a site with a `DEPLOY_URL` (the
/// event hub, 2026-12-23: the job engine's changes had gone out only when a
/// push happened to run everything).
#[test]
fn test_a_private_worker_deploys_after_one_landing() {
    let (projects, _) = load("mise-projects.yml");
    assert!(
        projects.contains("sorted([*urls, *private])"),
        "deploy-only keeps the private Workers"
    );
    let (push, _) = load("push-main.yml");
    assert!(
        push.contains(r"DEPLOY_(URL|PRIVATE)"),
        "a landing that changes only a private Worker still deploys"
    );
    for project in ["operate/events", "operate/job_engine", "operate/job_runner"] {
        let dir = get_repo_root().join(project);
        let mise = fs::read_to_string(dir.join("mise.toml")).unwrap_or_default();
        assert_eq!(
            env_value(&mise, "DEPLOY_PRIVATE").as_deref(),
            Some("1"),
            "{project}"
        );
        let wrangler = fs::read_to_string(dir.join("wrangler.toml")).unwrap_or_default();
        assert!(wrangler.contains("\nworkers_dev = false\n"), "{project}");
    }
}

#[test]
fn test_deploys_use_the_production_environment_with_its_url() {
    // Every deploy, with or without a URL: the token is only there.
    let (content, parsed) = load("mise-projects.yml");
    let env = &parsed["jobs"]["project"]["environment"];
    let name = env["name"].as_str().unwrap_or_default();
    assert!(
        name.contains("'production'") && name.contains("inputs.deploy"),
        "deploying jobs should use the production environment, got {name:?}"
    );
    let url = env["url"].as_str().unwrap_or_default();
    assert!(
        url.contains("deploy_urls"),
        "the environment should link the project's DEPLOY_URL, got {url:?}"
    );
    let deployment = env["deployment"].as_str().unwrap_or_default();
    assert!(
        deployment.contains("deploy_urls"),
        "only a project with a DEPLOY_URL should show as a deployment, got {deployment:?}"
    );
    assert!(
        !parsed["on"]["workflow_call"]["secrets"]["CLOUDFLARE_API_TOKEN"].is_null(),
        "mise-projects.yml must declare CLOUDFLARE_API_TOKEN, or its jobs never see the production value"
    );
    assert!(
        content.contains("DEPLOY_URL"),
        "the plan job should read each project's DEPLOY_URL"
    );
}

#[test]
fn test_each_project_deploys_from_its_own_token_environment() {
    // iam decision 0002: the job's environment, so the only Cloudflare
    // token it holds, comes from `chores deploy-envs` over
    // infra/docs/secrets.toml, never from the project's own files.
    let (_, parsed) = load("mise-projects.yml");
    let name = parsed["jobs"]["project"]["environment"]["name"]
        .as_str()
        .unwrap_or_default();
    assert!(
        name.contains("fromJSON(needs.envs.outputs.deploy_envs)[matrix.project]"),
        "the project job should take its environment from the envs job, got {name:?}"
    );
    let job = &parsed["jobs"]["envs"];
    assert!(
        job["outputs"]["deploy_envs"]
            .as_str()
            .is_some_and(|v| v.contains("steps.envs.outputs.deploy_envs")),
        "the envs job should output deploy_envs"
    );
    // Code it runs must never reach a cache main reads, and it reads the
    // run's own commit, never a rollback `ref`.
    let job_text = serde_yaml::to_string(job).unwrap_or_default();
    assert!(
        !job_text.contains("inputs.ref"),
        "the envs job checks out the run's commit"
    );
    assert!(
        job_text.contains("save-if: false"),
        "the envs job only restores the cache"
    );
    let steps = job["steps"].as_sequence().cloned().unwrap_or_default();
    let envs = steps
        .iter()
        .find(|s| s["id"].as_str() == Some("envs"))
        .unwrap_or_else(|| panic!("the plan job should have a step with id envs"));
    let run = envs["run"].as_str().unwrap_or_default();
    assert!(
        run.contains("chores/Cargo.toml") && run.contains("deploy-envs"),
        "deploy_envs should come from `chores deploy-envs`, got {run:?}"
    );
    assert!(
        !run.contains("mise run"),
        "the mapping must not run a project's own tasks"
    );
    // The token reaches the deploy step only as the environment's own
    // CLOUDFLARE_API_TOKEN, never by a name the workflow picks.
    let deploy = mise_projects_steps("project")
        .into_iter()
        .find(|s| s["id"].as_str() == Some("deploy"))
        .unwrap_or_else(|| panic!("the project job should have a deploy step"));
    assert_eq!(
        deploy["env"]["CLOUDFLARE_API_TOKEN"].as_str(),
        Some("${{ secrets.CLOUDFLARE_API_TOKEN }}")
    );
}

#[test]
fn test_deploy_writes_the_url_to_the_job_summary() {
    let (_, parsed) = load("mise-projects.yml");
    let steps = parsed["jobs"]["project"]["steps"]
        .as_sequence()
        .unwrap_or_else(|| panic!("project job has no steps"));
    let deploy = steps
        .iter()
        .find(|s| {
            s["run"]
                .as_str()
                .is_some_and(|r| r.contains("mise run deploy"))
        })
        .unwrap_or_else(|| panic!("no deploy step"));
    let run = deploy["run"].as_str().unwrap_or_default();
    assert!(
        run.contains("GITHUB_STEP_SUMMARY"),
        "deploy should write a job summary"
    );
    assert!(
        run.contains("pipefail"),
        "a failed deploy must still fail the step when its output is piped"
    );
    let check = run
        .find("deploy-check.sh")
        .unwrap_or_else(|| panic!("deploy should first check it is the latest version of main"));
    let deploy = run.find("mise run deploy").unwrap_or_default();
    assert!(check < deploy, "the check must run before the deploy");
    let ci = steps
        .iter()
        .position(|s| s["run"].as_str() == Some("mise run ci"))
        .unwrap_or_else(|| panic!("no ci step"));
    let deploy_step = steps
        .iter()
        .position(|s| {
            s["run"]
                .as_str()
                .is_some_and(|r| r.contains("mise run deploy"))
        })
        .unwrap_or_default();
    assert!(ci < deploy_step, "deploy only runs after CI passed");
}

#[test]
fn test_one_job_at_a_time_deploys_a_project_and_none_is_cancelled() {
    // deploy-check.sh reads what is live and the deploy follows: without
    // the group two runs could both read the old commit and the older one
    // finish last.
    let (_, parsed) = load("mise-projects.yml");
    let group = &parsed["jobs"]["project"]["concurrency"];
    let name = group["group"].as_str().unwrap_or_default();
    assert!(
        name.contains("inputs.deploy")
            && name.contains("format('deploy-{0}', matrix.project)")
            && name.contains("github.run_id"),
        "a group per deploying project, shared by every workflow; its own otherwise: {name:?}"
    );
    assert_eq!(group["cancel-in-progress"].as_bool(), Some(false));
    assert_eq!(
        group["queue"].as_str(),
        Some("max"),
        "without it GitHub cancels every waiting job but one"
    );
}

#[test]
fn test_a_run_asks_for_its_turn_before_it_builds() {
    let steps = mise_projects_steps("project");
    let turn = step_index(&steps, "Check for a newer deploy");
    assert_eq!(turn, 1, "right after the checkout");
    assert!(
        steps[turn]["env"]["CLOUDFLARE_API_TOKEN"].is_null(),
        "only the deploy step holds the token"
    );
    let not_skipped = "steps.turn.outputs.skip != 'true'";
    for step in &steps[turn + 1..] {
        let cond = step["if"].as_str().unwrap_or_default();
        // The rest hang off the output of a step that is skipped.
        let follows = [
            "steps.pw.outputs",
            "steps.release.outputs",
            "steps.restore.outputs",
            "steps.ci.outcome",
            "steps.pw-check.outputs",
            "steps.evals.outputs",
            "steps.deploy.outputs",
            "steps.cd-evals.outputs",
        ];
        assert!(
            cond.contains(not_skipped) || follows.iter().any(|f| cond.contains(f)),
            "{:?} would run after the job stepped aside: {cond:?}",
            step["name"].as_str().or(step["uses"].as_str())
        );
    }
    let deploy = &steps[step_index(&steps, "mise run deploy")];
    let run = deploy["run"].as_str().unwrap_or_default();
    assert!(run.contains("--last-look"), "a last look before the upload");
}

#[test]
fn test_push_main_can_redeploy_one_project_at_a_ref() {
    let (_, push) = load("push-main.yml");
    let inputs = &push["on"]["workflow_dispatch"]["inputs"];
    assert!(
        !inputs["project"].is_null(),
        "dispatch needs a project input"
    );
    assert!(!inputs["ref"].is_null(), "dispatch needs a ref input");
    let job = calls_mise_projects(&push);
    assert!(
        job["with"]["project"]
            .as_str()
            .unwrap_or_default()
            .contains("inputs.project"),
        "the project input should be passed on"
    );
    assert!(
        job["with"]["ref"]
            .as_str()
            .unwrap_or_default()
            .contains("inputs.ref"),
        "the ref input should be passed on"
    );

    let (content, projects) = load("mise-projects.yml");
    let call_inputs = &projects["on"]["workflow_call"]["inputs"];
    assert!(!call_inputs["project"].is_null());
    assert!(!call_inputs["ref"].is_null());
    let checkouts = content.matches("ref: ${{ inputs.ref }}").count();
    assert_eq!(
        checkouts, 3,
        "the plan, bundle and project jobs should check out the requested ref"
    );
}

/// The `steps` of a job in mise-projects.yml, by job name.
fn mise_projects_steps(job: &str) -> Vec<serde_yaml::Value> {
    let (_, parsed) = load("mise-projects.yml");
    parsed["jobs"][job]["steps"]
        .as_sequence()
        .unwrap_or_else(|| panic!("mise-projects.yml job {job} has no steps"))
        .clone()
}

fn step_index(steps: &[serde_yaml::Value], name: &str) -> usize {
    steps
        .iter()
        .position(|s| s["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("no step named {name:?}"))
}

#[test]
fn test_evals_run_after_ci_and_publish_their_results() {
    let steps = mise_projects_steps("project");
    let ci = step_index(&steps, "mise run ci");
    let evals = step_index(&steps, "mise run evals");
    let upload = step_index(&steps, "Upload eval results");
    assert!(ci < evals && evals < upload, "ci, then evals, then upload");

    let step = &steps[evals];
    assert_eq!(step["env"]["EVALS_STAGE"].as_str(), Some("ci"));
    assert_eq!(
        step["if"].as_str(),
        Some(
            "${{ !cancelled() && !contains(fromJSON(inputs.verified), matrix.project) && steps.reuse.outputs.hit != 'true' && steps.turn.outputs.skip != 'true' }}"
        ),
        "evals should run after a failed ci, so failing evals show, unless ci was skipped"
    );
    assert_eq!(
        step["continue-on-error"].as_bool(),
        Some(true),
        "the eval step must not fail the job"
    );
    let run = step["run"].as_str().unwrap_or_default();
    assert!(run.contains("mise run evals"), "should run the evals task");
    assert!(
        run.contains("standards/scripts/evals.sh\" publish"),
        "should write the job summary"
    );

    let upload = &steps[upload];
    assert_eq!(upload["with"]["retention-days"].as_u64(), Some(7));
    assert!(
        upload["uses"]
            .as_str()
            .unwrap_or_default()
            .starts_with("actions/upload-artifact@")
    );
}

/// The rust-cache steps of a job in mise-projects.yml.
fn rust_caches(job: &str) -> Vec<(usize, serde_yaml::Value)> {
    mise_projects_steps(job)
        .into_iter()
        .enumerate()
        .filter(|(_, s)| {
            s["uses"]
                .as_str()
                .is_some_and(|u| u.starts_with("Swatinem/rust-cache@"))
        })
        .collect()
}

/// Each project's own cache once held a copy of evals/'s build, about
/// 100 MB in about 90 caches, which filled the 10 GB pool (2026-12-27).
#[test]
fn test_one_cache_holds_the_evals_cli_and_projects_only_restore_it() {
    let plan = rust_caches("plan");
    let project = rust_caches("project");
    assert_eq!((plan.len(), project.len()), (1, 2));

    let saved = &plan[0].1["with"];
    let shared = &project[0].1["with"];
    assert_eq!(
        saved["save-if"].as_str(),
        Some("${{ github.ref == 'refs/heads/main' }}")
    );
    assert_eq!(
        shared["save-if"].as_bool(),
        Some(false),
        "a project only restores"
    );
    for key in ["workspaces", "shared-key"] {
        assert_eq!(saved[key], shared[key], "a different {key} never restores");
    }
    assert!(
        saved["workspaces"]
            .as_str()
            .unwrap_or_default()
            .lines()
            .any(|l| l == "evals")
    );

    let own = &project[1].1["with"];
    // Which folders and who saves: build_folders_tests.rs.
    for (input, output) in [
        ("workspaces", "folders"),
        ("key", "key"),
        ("save-if", "save"),
    ] {
        let from = format!("${{{{ steps.builds.outputs.{output} }}}}");
        assert_eq!(own[input].as_str(), Some(from.as_str()));
    }

    let mise = mise_projects_steps("project")
        .iter()
        .position(|s| {
            s["uses"]
                .as_str()
                .is_some_and(|u| u.starts_with("jdx/mise-action@"))
        })
        .expect("the project job runs mise-action");
    assert!(
        project[0].0 < mise,
        "mise-action exports RUST* variables, which change the cache key"
    );
}

#[test]
fn test_every_shared_task_file_has_an_evals_task_and_ci_saves_cargo_test() {
    let dir = get_repo_root().join("standards/tasks");
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let content = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
        let name = path.display();
        assert!(
            content.lines().any(|l| l == "[evals]"),
            "{name} has no evals task"
        );
        // The [ci] table runs up to the next table header.
        let ci = content
            .split("\n[ci]\n")
            .nth(1)
            .and_then(|rest| rest.split("\n[").next())
            .unwrap_or_else(|| panic!("{name} has no ci task"));
        if ci.contains("cargo test") {
            assert!(
                ci.contains("evals.sh\\\" report cargo-test"),
                "{name}: ci should save `cargo test` output with evals.sh report"
            );
        }
    }
}

/// Only commits on main go live, apart from an approved break-glass
/// (reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md): a
/// hand-run deploy's ref is checked by `chores deploy-ref` before anything
/// deploys.
#[test]
fn test_push_main_guards_a_hand_run_deploys_ref() {
    let (content, push) = load("push-main.yml");
    let inputs = &push["on"]["workflow_dispatch"]["inputs"];
    for name in ["break_glass", "reason", "pr"] {
        assert!(!inputs[name].is_null(), "dispatch needs a {name} input");
    }
    assert_eq!(inputs["break_glass"]["default"].as_bool(), Some(false));
    let guard = &push["jobs"]["guard"];
    assert_eq!(
        guard["if"].as_str(),
        Some("github.event_name == 'workflow_dispatch'"),
        "the guard checks hand-run deploys"
    );
    assert!(
        content.contains("deploy-ref"),
        "the guard runs chores deploy-ref"
    );
    assert!(
        content.contains("RUN_REF: ${{ github.ref }}"),
        "the guard refuses runs from another branch"
    );
    let ci_cd = &push["jobs"]["ci-cd"];
    assert!(
        ci_cd["needs"]
            .as_sequence()
            .is_some_and(|n| n.iter().any(|v| v.as_str() == Some("guard"))),
        "ci-cd waits for the guard"
    );
    let cond = ci_cd["if"].as_str().unwrap_or_default();
    assert!(
        cond.contains("needs.guard.result == 'success'")
            && cond.contains("needs.guard.result == 'skipped'")
            && !cond.contains("failure"),
        "deploy only after the guard passed, or on a push with no guard"
    );
}

#[test]
fn test_push_main_deploys_every_push_projects() {
    let (content, _) = load("mise-projects.yml");
    assert!(
        content.contains("AFFECTED_DEPLOY: ${{ inputs.deploy && '1' || '' }}"),
        "deploy runs should list projects marked `# deploy-on-every-push`"
    );
    let pane = fs::read_to_string(get_repo_root().join("pane/cloudflare/mise.toml"))
        .unwrap_or_else(|e| panic!("read pane/cloudflare/mise.toml: {e}"));
    assert!(
        !pane
            .lines()
            .any(|l| l.starts_with("# deploy-on-every-push")),
        "pane should not redeploy on every push to main (forge decision 0009)"
    );
}

/// Stores eval results after the projects run: push-main and nightly CI only.
fn stores_evals(name: &str, mise_job: &str) {
    let (_, parsed) = load(name);
    let job = &parsed["jobs"]["store-evals"];
    assert_eq!(
        job["uses"].as_str(),
        Some("./.github/workflows/evals-store.yml"),
        "{name} should store eval results"
    );
    let needs = &job["needs"];
    assert!(
        needs.as_str() == Some(mise_job)
            || needs
                .as_sequence()
                .is_some_and(|n| n.iter().any(|j| j.as_str() == Some(mise_job))),
        "{name}: results are stored after {mise_job}"
    );
    assert!(
        job["if"]
            .as_str()
            .unwrap_or_default()
            .contains("!cancelled()"),
        "results are stored even when a project failed"
    );
    assert_eq!(job["permissions"]["contents"].as_str(), Some("write"));
    assert_eq!(
        parsed["permissions"]["contents"].as_str(),
        Some("read"),
        "{name}: only the store-evals job may write"
    );
    let grants = parsed["jobs"][mise_job]["permissions"].as_mapping();
    assert!(
        grants.is_some_and(|g| !g.is_empty() && g.values().all(|v| v.as_str() == Some("read"))),
        "{name}: the mise-projects.yml call stays read-only"
    );
}

#[test]
fn test_push_main_and_nightly_ci_store_eval_results() {
    stores_evals("push-main.yml", "ci-cd");
    stores_evals("nightly-ci.yml", "ci");
    stores_evals("weekly-cd.yml", "cd");
    let (_, parsed) = load("weekly-cd.yml");
    assert_eq!(
        parsed["jobs"]["store-evals"]["with"]["pattern"].as_str(),
        Some("evals-results-cd-*"),
        "Weekly CD stores only its cd results; Nightly CI stores the ci ones"
    );
    let (_, parsed) = load("evals-store.yml");
    assert_eq!(
        parsed["on"]["workflow_call"]["inputs"]["pattern"]["default"].as_str(),
        Some("evals-results-*"),
        "by default every results artifact is stored, ci and cd"
    );
    let (content, _) = load("pull-request-ci.yml");
    assert!(
        !content.contains("evals-store.yml"),
        "pull requests must not store results"
    );
}

/// Main trusts a landed pull request's `ci`, so it stores that run's
/// results, even when the landing deploys nothing. Fetching them never
/// stops a deploy.
#[test]
fn test_push_main_stores_the_results_of_the_landed_prs_checks() {
    let (_, parsed) = load("push-main.yml");
    let decide = &parsed["jobs"]["decide"];
    let steps = decide["steps"]
        .as_sequence()
        .unwrap_or_else(|| panic!("decide has no steps"));
    let get = &steps[step_index(steps, "Get the landed PR's eval results")];
    let keep = &steps[step_index(steps, "Keep them for store-evals")];
    for step in [get, keep] {
        assert_eq!(step["continue-on-error"].as_bool(), Some(true));
    }
    let run = get["run"].as_str().unwrap_or_default();
    assert!(run.contains("evals_cli -- landed") && run.contains("plan.json"));
    // evals-store.yml downloads `evals-results-*` from this run.
    assert_eq!(keep["with"]["name"].as_str(), Some("evals-results-landed"));
    assert_eq!(
        decide["outputs"]["landed_evals"].as_str(),
        Some("${{ steps.landed.outputs.kept }}")
    );
    let store = &parsed["jobs"]["store-evals"];
    let needs = store["needs"].as_sequence().cloned().unwrap_or_default();
    assert!(needs.iter().any(|n| n.as_str() == Some("decide")));
    assert!(
        store["if"]
            .as_str()
            .unwrap_or_default()
            .contains("|| needs.decide.outputs.landed_evals == 'true'")
    );
}

#[test]
fn test_cd_evals_run_right_after_a_deploy() {
    let steps = mise_projects_steps("project");
    let deploy = step_index(&steps, "mise run deploy");
    let cd = step_index(&steps, "cd evals");
    let upload = step_index(&steps, "Upload cd eval results");
    assert!(
        deploy < cd && cd < upload,
        "deploy, then cd evals, then upload"
    );
    assert_eq!(
        steps[upload]["with"]["retention-days"].as_u64(),
        Some(7),
        "cd eval results are read in the same run, so they keep 7 days (RES-003)"
    );
    assert_eq!(steps[deploy]["id"].as_str(), Some("deploy"));
    assert!(
        steps[deploy]["run"]
            .as_str()
            .unwrap_or_default()
            .contains("echo \"deployed=true\" >> \"$GITHUB_OUTPUT\""),
        "the deploy step says when it really deployed"
    );

    let step = &steps[cd];
    assert_eq!(step["env"]["EVALS_STAGE"].as_str(), Some("cd"));
    assert!(
        step["env"]["DEPLOY_URL"]
            .as_str()
            .unwrap_or_default()
            .contains("deploy_urls"),
        "http evals are joined to the project's DEPLOY_URL"
    );
    assert!(
        step["if"]
            .as_str()
            .unwrap_or_default()
            .contains("steps.deploy.outputs.deployed == 'true'"),
        "cd evals run only after a deploy that happened"
    );
    assert!(
        step["continue-on-error"].is_null(),
        "a failed must eval fails the deploy job"
    );
    let run = step["run"].as_str().unwrap_or_default();
    assert!(run.contains("evals.sh\" run"), "should run the evals");
    assert!(
        run.contains("--test live -- --ignored")
            && run.find("cd/cargo-test.log") < run.find("evals.sh\" run"),
        "a Rust project's live tests run before the evals that read them"
    );
    assert!(
        run.contains("evals.sh\" publish"),
        "should write the job summary"
    );
    assert!(
        run.contains("evals-results-cd-"),
        "cd results get their own artifact, so Weekly CD can store only them"
    );

    let script = fs::read_to_string(get_repo_root().join("standards/scripts/evals.sh"))
        .unwrap_or_else(|e| panic!("read evals.sh: {e}"));
    assert!(
        script.contains("args+=(--fail-on-must)"),
        "the cd stage fails on a failed must eval"
    );
    assert!(
        run.contains("${smoke_dir:+playwright}")
            && run.contains("${live:+$live,}cargo")
            && run.find("export EVALS_LIVE") < run.find("evals.sh\" run"),
        "it fails too on a failed live test nothing records (Jim, 2026-12-31)"
    );
    assert!(
        run.contains("[ -n \"${smoke_failed:-}\" ] && [ -s \"$seen\" ]")
            && run.contains("--last-failed")
            && run.find("--last-failed") < run.find("evals.sh\" run"),
        "failed browser tests run again only when the old version was seen answering"
    );
}

#[test]
fn test_evals_store_pushes_only_to_the_evals_results_branch() {
    let (content, parsed) = load("evals-store.yml");
    assert!(!parsed["on"]["workflow_call"].is_null());
    assert_eq!(parsed["permissions"]["contents"].as_str(), Some("read"));
    let job = &parsed["jobs"]["store"];
    assert_eq!(job["permissions"]["contents"].as_str(), Some("write"));
    assert_eq!(
        job["continue-on-error"].as_bool(),
        Some(true),
        "storing must never fail the run"
    );
    assert!(content.contains("evals.sh store"));
    assert!(!content.contains("git push"), "the push lives in evals.sh");

    let (mise, _) = load("mise-projects.yml");
    assert!(
        !mise.contains("contents: write"),
        "a write job inside mise-projects.yml breaks callers that grant only read"
    );

    let script = fs::read_to_string(get_repo_root().join("standards/scripts/evals.sh"))
        .unwrap_or_else(|e| panic!("read evals.sh: {e}"));
    let pushes: Vec<&str> = script
        .lines()
        .filter(|l| l.contains("\" push ") && !l.trim_start().starts_with('#'))
        .collect();
    let (results, others): (Vec<&str>, Vec<&str>) = pushes
        .iter()
        .partition(|l| l.contains("refs/heads/evals-results"));
    assert_eq!(results.len(), 1, "evals.sh store pushes once: {pushes:?}");
    assert!(results[0].contains("HEAD:refs/heads/evals-results"));
    assert!(!results[0].contains("--force") && !results[0].contains(" -f "));
    // The only other pushes are evals.sh triage's, to evals-triage.
    assert_eq!(others.len(), 2, "{others:?}");
    for push in others {
        assert!(
            push.ends_with(" refs/heads/evals-triage")
                || push.ends_with(":refs/heads/evals-triage"),
            "{push}"
        );
    }
}

#[test]
fn test_evals_triage_runs_daily_and_pushes_only_through_evals_sh() {
    let (content, parsed) = load("evals-triage.yml");
    assert!(!parsed["on"]["schedule"].is_null());
    assert!(!parsed["on"]["workflow_dispatch"].is_null());
    assert_eq!(parsed["permissions"]["contents"].as_str(), Some("read"));
    let job = &parsed["jobs"]["triage"];
    assert_eq!(job["permissions"]["contents"].as_str(), Some("write"));
    assert_eq!(job["permissions"]["pull-requests"].as_str(), Some("read"));
    assert_eq!(job["if"].as_str(), Some("github.ref == 'refs/heads/main'"));
    assert!(content.contains("evals.sh triage"));
    assert!(!content.contains("git push"), "the push lives in evals.sh");
    assert!(
        !content.contains("gh pr create"),
        "a PR opened with the workflow token runs no CI; PR triage opens it"
    );
}

/// A push that is one gate landing deploys without re-running ci where the
/// PR's checks cover it (Jim, 2026-12-06; `chores main-deploy`).
#[test]
fn test_push_main_is_deploy_only_after_one_landing() {
    let (content, push) = load("push-main.yml");
    let decide = &push["jobs"]["decide"];
    assert_eq!(
        decide["if"].as_str(),
        Some("github.event_name == 'push'"),
        "only a push to main is planned; a hand-run deploy keeps its guard and full ci"
    );
    assert!(
        content.contains("main-deploy"),
        "the decide job runs chores main-deploy"
    );
    let job = calls_mise_projects(&push);
    let needs: Vec<&str> = job["needs"]
        .as_sequence()
        .expect("ci-cd needs a list")
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    assert_eq!(needs, ["guard", "decide"]);
    let cond = job["if"].as_str().unwrap_or_default();
    assert!(
        !cond.contains("needs.decide.result"),
        "a failed decide job falls back to full ci, it never blocks a deploy"
    );
    for (input, want) in [
        ("deploy_only", "needs.decide.outputs.mode == 'deploy-only'"),
        ("audit", "needs.decide.outputs.mode != 'deploy-only'"),
        ("verified", "needs.decide.outputs.verified"),
    ] {
        assert!(
            job["with"][input]
                .as_str()
                .unwrap_or_default()
                .contains(want),
            "ci-cd's {input} comes from the decide job"
        );
    }

    let (_, projects) = load("mise-projects.yml");
    let inputs = &projects["on"]["workflow_call"]["inputs"];
    assert_eq!(inputs["verified"]["default"].as_str(), Some("[]"));
    assert_eq!(inputs["audit"]["default"].as_bool(), Some(true));
    let steps = mise_projects_steps("project");
    let ci = &steps[step_index(&steps, "mise run ci")];
    assert_eq!(
        ci["if"].as_str(),
        Some(
            "${{ !contains(fromJSON(inputs.verified), matrix.project) && steps.reuse.outputs.hit != 'true' && steps.turn.outputs.skip != 'true' }}"
        )
    );
    let deploy = &steps[step_index(&steps, "mise run deploy")];
    assert_eq!(
        deploy["if"].as_str(),
        Some("${{ inputs.deploy && steps.turn.outputs.skip != 'true' }}"),
        "a deploy still waits for ci, when ci runs"
    );
    let plan = mise_projects_steps("plan");
    assert_eq!(
        plan[step_index(&plan, "Audit standards")]["if"].as_str(),
        Some("inputs.audit")
    );
}

/// The account service has no public address, and products bind to it, so
/// its first landing has to deploy it: a deploy bound to a Worker that
/// doesn't exist fails.
#[test]
fn test_the_account_service_deploys_after_one_landing() {
    let (projects, _) = load("mise-projects.yml");
    assert!(
        projects.contains("sorted([*urls, *private])"),
        "deploy-only keeps the private Workers"
    );
    let (push, _) = load("push-main.yml");
    assert!(
        push.contains(r"DEPLOY_(URL|PRIVATE)"),
        "a landing that changes only a private Worker still deploys"
    );
    let dir = get_repo_root().join("auth_sdk/account_worker");
    let mise = fs::read_to_string(dir.join("mise.toml")).unwrap_or_default();
    assert_eq!(env_value(&mise, "DEPLOY_PRIVATE").as_deref(), Some("1"));
}

/// A cache a pull request saves serves only that pull request, and counts
/// toward the repo's 10 GB pool: mise-action saves one unless told not to.
#[test]
fn test_pull_requests_save_no_mise_cache() {
    for name in ["mise-projects.yml", "pull-request-ci.yml", "infra-plan.yml"] {
        let (content, _) = load(name);
        let uses = content.matches("uses: jdx/mise-action@").count();
        let off = content.matches("cache_save: false").count();
        let main_only = content
            .matches("cache_save: ${{ github.ref == 'refs/heads/main' }}")
            .count();
        assert!(uses > 0, "{name} has no mise-action step");
        assert_eq!(
            uses,
            off + main_only,
            "every mise-action step in {name} must save its cache from main only"
        );
    }
}

/// A smoke report is uploaded when one test fails, so a live run that kept
/// every passing test's recordings stored up to 220 MB for one failure.
#[test]
fn test_live_smoke_runs_keep_only_failing_tests_recordings() {
    let root = get_repo_root();
    for project in [
        "bear_down/web",
        "cahokia/web",
        "cookbook/web",
        "sparkhill/blue_eel",
        "sparkhill/website",
    ] {
        let config = fs::read_to_string(root.join(project).join("playwright.config.ts"))
            .unwrap_or_else(|e| panic!("{project}: {e}"));
        for want in [
            "trace: liveURL ? 'retain-on-failure'",
            "screenshot: liveURL ? 'only-on-failure'",
            "video: liveURL ? 'retain-on-failure'",
        ] {
            assert!(config.contains(want), "{project} must set {want}");
        }
    }
}
