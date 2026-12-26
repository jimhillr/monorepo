//! Tests for the infra workflows: infra-plan.yml (PR plans), infra-apply.yml
//! (plan and apply on main) and infra-drift.yml (weekly drift), against
//! decisions 0007, 0009 and 0010.

use serde_yaml::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use workflow_tests::*;

fn load(name: &str) -> (String, Value) {
    let text = fs::read_to_string(get_workflow_path(name)).expect("read workflow");
    let value = serde_yaml::from_str(&text).expect("parse workflow");
    (text, value)
}

fn job_yaml(wf: &Value, job: &str) -> String {
    serde_yaml::to_string(&wf["jobs"][job]).expect("job yaml")
}

/// The names a job sets in its own `env` and in its steps' `env`.
fn env_keys(wf: &Value, job: &str) -> Vec<String> {
    let job = &wf["jobs"][job];
    let steps = job["steps"].as_sequence().into_iter().flatten();
    std::iter::once(job)
        .chain(steps)
        .filter_map(|v| v["env"].as_mapping())
        .flat_map(|m| m.keys())
        .filter_map(|k| k.as_str().map(String::from))
        .collect()
}

/// SEC-009: a dependency's build script or proc macro runs at compile time,
/// so `infra` is built once in a step that holds no secret, before any step
/// is given an App token to act with, and the steps that hold secrets run
/// the binary. The drift job still builds with them until the job engine
/// replaces it (operate/issues/jobs-infra-drift.md).
#[test]
fn infra_is_built_before_any_step_holds_a_secret_to_act_with() {
    for (name, job, runs) in [
        ("infra-plan.yml", "plan", "scripts/tofu.sh plan"),
        ("infra-apply.yml", "plan", "scripts/tofu.sh plan"),
        ("infra-apply.yml", "apply", "scripts/tofu.sh apply"),
        (
            "infra-apply.yml",
            "apply-credentials",
            "scripts/tofu.sh apply",
        ),
        ("infra-mint.yml", "mint", "target/debug/infra mint run"),
    ] {
        let (_, wf) = load(name);
        for (place, env) in [("workflow", &wf["env"]), ("job", &wf["jobs"][job]["env"])] {
            let env = serde_yaml::to_string(env).expect("env yaml");
            assert!(
                !env.contains("secrets."),
                "{name} {job}: the {place} env gives every step a secret, the build too"
            );
        }
        let steps = wf["jobs"][job]["steps"].as_sequence().expect("steps");
        let run = |s: &Value| s["run"].as_str().unwrap_or_default().to_string();
        let builds: Vec<usize> = (0..steps.len())
            .filter(|&i| run(&steps[i]).contains("cargo"))
            .collect();
        assert_eq!(builds.len(), 1, "{name} {job}: one step runs cargo");
        let build = &steps[builds[0]];
        assert_eq!(run(build), "cargo build --quiet", "{name} {job}");
        assert!(
            build.get("env").is_none(),
            "{name} {job}: the build has no env"
        );
        let user = steps
            .iter()
            .position(|s| run(s).contains(runs))
            .unwrap_or_else(|| panic!("{name} {job}: no step runs {runs}"));
        assert!(builds[0] < user, "{name} {job}: build before {runs}");
        let writer = steps.iter().position(|s| {
            s["with"]["private-key"]
                .as_str()
                .is_some_and(|k| k.contains("GH_INFRA_CREDENTIALS_APP_KEY"))
        });
        assert!(
            writer.is_none_or(|w| builds[0] < w),
            "{name} {job}: build before the infra App's token exists"
        );
    }
}

#[test]
fn pr_plans_use_only_read_credentials_and_never_lock() {
    let (_, wf) = load("infra-plan.yml");
    assert!(wf["on"].get("pull_request").is_some());
    assert!(
        wf["on"].get("pull_request_target").is_none(),
        "PR code must never run with the base repo's write token"
    );
    let plan = job_yaml(&wf, "plan");
    assert!(plan.contains("secrets.TOFU_STATE_READ_PASSWORD"));
    assert!(!plan.contains("WRITE_PASSWORD"));
    assert!(!plan.contains("_APPLY_") && !plan.contains("_CREDENTIALS_"));
    assert_eq!(
        wf["jobs"]["plan"]["env"]["TOFU_LOCK"].as_str(),
        Some("false")
    );
    assert!(wf["jobs"]["plan"].get("environment").is_none());
    assert!(plan.contains("scripts/tofu.sh plan"));
}

#[test]
fn pr_plan_labels_from_a_job_that_runs_no_pr_code() {
    let (_, wf) = load("infra-plan.yml");
    let label = job_yaml(&wf, "label");
    assert!(
        !label.contains("actions/checkout"),
        "the job with write permissions must not check out the PR"
    );
    assert!(label.contains("credential-change"));
    assert!(label.contains("iac-delete"));
    assert_eq!(wf["permissions"]["contents"].as_str(), Some("read"));
    assert!(wf["jobs"]["plan"].get("permissions").is_none());
}

#[test]
fn plans_skip_until_the_stack_is_set_up() {
    for name in ["infra-plan.yml", "infra-apply.yml", "infra-drift.yml"] {
        let (text, _) = load(name);
        assert!(text.contains("scripts/tofu.sh ready"), "{name}");
        assert!(
            text.contains("steps.ready.outputs.ready == 'true'"),
            "{name}"
        );
    }
}

#[test]
fn main_plans_with_read_credentials_in_infra() {
    let (_, wf) = load("infra-apply.yml");
    let branches = wf["on"]["push"]["branches"]
        .as_sequence()
        .expect("branches");
    assert_eq!(branches.len(), 1);
    assert_eq!(branches[0].as_str(), Some("main"));
    assert_eq!(wf["jobs"]["plan"]["environment"].as_str(), Some("infra"));
    let keys = env_keys(&wf, "plan");
    assert!(keys.iter().any(|k| k == "AUTH0_INFRA_READ_CLIENT_SECRET"));
    assert!(
        !keys
            .iter()
            .any(|k| k.contains("_APPLY_") || k.contains("_CREDENTIALS_")),
        "the plan job uses read-only tokens (decision 0010): {keys:?}"
    );
    let plan = job_yaml(&wf, "plan");
    assert!(
        !plan.contains("plan.json"),
        "the JSON plan is never uploaded"
    );
}

#[test]
fn credential_changes_apply_only_in_infra_credentials() {
    let (_, wf) = load("infra-apply.yml");
    let apply = &wf["jobs"]["apply"];
    let creds = &wf["jobs"]["apply-credentials"];
    assert_eq!(apply["environment"].as_str(), Some("infra"));
    assert_eq!(creds["environment"].as_str(), Some("infra-credentials"));
    assert!(
        apply["strategy"]["matrix"]["stack"]
            .as_str()
            .expect("apply matrix")
            .contains("needs.route.outputs.apply")
    );
    assert!(
        creds["strategy"]["matrix"]["stack"]
            .as_str()
            .expect("credentials matrix")
            .contains("needs.route.outputs.credentials")
    );
    let apply_keys = env_keys(&wf, "apply");
    assert!(
        !apply_keys.iter().any(|k| k.contains("_CREDENTIALS_")),
        "credential-capable tokens live only in infra-credentials: {apply_keys:?}"
    );
    let cred_keys = env_keys(&wf, "apply-credentials");
    assert!(
        cred_keys
            .iter()
            .any(|k| k == "AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET")
    );
    assert!(!cred_keys.iter().any(|k| k.contains("_APPLY_")));
    // Both apply the saved plan, never a fresh one.
    for job in ["apply", "apply-credentials"] {
        let text = job_yaml(&wf, job);
        assert!(text.contains("scripts/tofu.sh apply"), "{job}");
        assert!(!text.contains("tofu.sh plan"), "{job} must not re-plan");
        assert!(text.contains("download-artifact"), "{job}");
    }
}

#[test]
fn credential_tokens_are_never_used_outside_infra_credentials() {
    let dir = get_repo_root().join(".github/workflows");
    for entry in fs::read_dir(&dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        let text = fs::read_to_string(&path).expect("read workflow");
        if !text.contains("_INFRA_CREDENTIALS_") {
            continue;
        }
        let wf: Value = serde_yaml::from_str(&text).expect("parse workflow");
        for (name, job) in wf["jobs"].as_mapping().expect("jobs") {
            let job_text = serde_yaml::to_string(job).expect("job yaml");
            if job_text.contains("secrets.AUTH0_INFRA_CREDENTIALS_")
                || job_text.contains("secrets.CLOUDFLARE_INFRA_CREDENTIALS_")
                || job_text.contains("secrets.GH_INFRA_CREDENTIALS_")
            {
                assert_eq!(
                    job["environment"].as_str(),
                    Some("infra-credentials"),
                    "{}: job {:?}",
                    path.display(),
                    name
                );
            }
        }
    }
}

#[test]
fn state_jobs_share_the_infra_concurrency_group() {
    for name in [
        "infra-apply.yml",
        "infra-drift.yml",
        "tofu-state-deploy.yml",
    ] {
        let (_, wf) = load(name);
        assert_eq!(wf["concurrency"]["group"].as_str(), Some("infra"), "{name}");
        assert_eq!(
            wf["concurrency"]["cancel-in-progress"].as_bool(),
            Some(false),
            "{name}: an apply must never be cancelled halfway"
        );
    }
    let (_, plan) = load("infra-plan.yml");
    assert!(
        plan.get("concurrency").is_none(),
        "PR plans don't lock, and a shared group would cancel queued applies"
    );
}

#[test]
fn drift_is_weekly_read_only_and_unlocked() {
    let (_, wf) = load("infra-drift.yml");
    assert!(wf["on"]["schedule"].as_sequence().is_some());
    let drift = job_yaml(&wf, "drift");
    assert!(drift.contains("secrets.TOFU_STATE_READ_PASSWORD"));
    assert!(!drift.contains("WRITE_PASSWORD") && !drift.contains("_APPLY_"));
    assert!(drift.contains("scripts/tofu.sh drift"));
    assert!(wf["jobs"]["drift"].get("environment").is_none());
}

#[test]
fn mint_runs_from_main_in_infra_credentials_with_no_typed_input() {
    // Secrets decision 0004, phase 0: a merged change to the declarations,
    // the quarterly schedule or a bare dispatch start a mint; no input names
    // what to make.
    let (_, wf) = load("infra-mint.yml");
    let on = wf["on"].as_mapping().expect("on");
    assert_eq!(on.len(), 3, "push, schedule and dispatch only");
    let push = &wf["on"]["push"];
    assert_eq!(push["branches"][0].as_str(), Some("main"));
    assert_eq!(push["paths"][0].as_str(), Some("infra/docs/secrets.toml"));
    assert!(wf["on"]["schedule"].as_sequence().is_some());
    assert!(
        wf["on"]["workflow_dispatch"].is_null()
            || wf["on"]["workflow_dispatch"]["inputs"].is_null(),
        "no typed input decides what to mint"
    );
    let job = &wf["jobs"]["mint"];
    assert_eq!(job["environment"].as_str(), Some("infra-credentials"));
    assert_eq!(job["if"].as_str(), Some("github.ref == 'refs/heads/main'"));
    assert_eq!(wf["concurrency"]["group"].as_str(), Some("infra-mint"));
    let text = job_yaml(&wf, "mint");
    assert!(text.contains("actions/create-github-app-token"));
    assert!(text.contains("secrets.GH_INFRA_CREDENTIALS_APP_KEY"));
    assert!(text.contains("target/debug/infra mint run"));
    assert!(
        text.contains("--scheduled"),
        "the schedule remakes the quarterly set"
    );
    assert!(
        text.contains("github.event.before"),
        "a raised generation is found by the diff"
    );
    // Inputs reach the script through the environment, never pasted into
    // the shell command.
    for step in job["steps"].as_sequence().expect("steps") {
        if let Some(run) = step["run"].as_str() {
            assert!(!run.contains("${{"), "expression in a run script: {run}");
        }
    }
}

#[test]
fn every_infra_credentials_job_first_checks_its_approval_gate() {
    // Decision 0010. GitHub runs a job in an environment with no saved
    // reviewer without asking anyone, as the first Infra Mint runs did, so
    // every such job stops itself unless env-gate.sh finds the gate.
    let dir = get_workflow_path("infra-mint.yml")
        .parent()
        .expect("workflows dir")
        .to_path_buf();
    let mut found = 0;
    for entry in fs::read_dir(&dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !(name.ends_with(".yml") || name.ends_with(".yaml")) {
            continue;
        }
        let (_, wf) = load(name);
        let Some(jobs) = wf["jobs"].as_mapping() else {
            continue;
        };
        for (id, job) in jobs {
            let env = job["environment"]
                .as_str()
                .or_else(|| job["environment"]["name"].as_str());
            if env != Some("infra-credentials") {
                continue;
            }
            found += 1;
            let steps = job["steps"].as_sequence().expect("steps");
            let first_run = steps.iter().find_map(|s| s["run"].as_str()).unwrap_or("");
            assert!(
                first_run.contains("infra/scripts/env-gate.sh infra-credentials"),
                "{name} job {id:?}: the first run step must be env-gate.sh, got {first_run:?}"
            );
        }
    }
    assert!(found >= 2, "expected the mint and apply-credentials jobs");
}

#[test]
fn the_github_stack_plans_with_the_read_app_and_applies_with_the_infra_app() {
    // Plans and drift mint a token from the read-only infra GitHub App; only
    // the infra-credentials apply may mint one from the infra GitHub App.
    for (name, job) in [
        ("infra-plan.yml", "plan"),
        ("infra-apply.yml", "plan"),
        ("infra-drift.yml", "drift"),
    ] {
        let (_, wf) = load(name);
        let text = job_yaml(&wf, job);
        assert!(text.contains("actions/create-github-app-token"), "{name}");
        assert!(text.contains("secrets.GH_INFRA_READ_APP_KEY"), "{name}");
        assert!(text.contains("GH_INFRA_READ_TOKEN"), "{name}");
        assert!(!text.contains("GH_INFRA_CREDENTIALS_"), "{name} {job}");
    }
    let (_, wf) = load("infra-apply.yml");
    let apply = job_yaml(&wf, "apply");
    assert!(
        !apply.contains("GH_INFRA_"),
        "the github stack has no everyday apply (decision 0010)"
    );
    let creds = job_yaml(&wf, "apply-credentials");
    assert!(creds.contains("secrets.GH_INFRA_CREDENTIALS_APP_KEY"));
    assert!(creds.contains("GH_INFRA_CREDENTIALS_TOKEN"));
    // PR plans from forks get no secrets, so they skip minting.
    let (_, pr) = load("infra-plan.yml");
    let step = pr["jobs"]["plan"]["steps"]
        .as_sequence()
        .expect("steps")
        .iter()
        .find(|s| s["id"].as_str() == Some("gh-read"))
        .expect("gh-read step");
    assert!(
        step["if"]
            .as_str()
            .unwrap_or_default()
            .contains("head.repo.full_name == github.repository")
    );
}

/// Where infra/docs/secrets.toml says each minted secret lives. A GitHub
/// App key is declared there too, but made by hand, so it is left out.
fn parse_mint_where() -> BTreeMap<String, Vec<String>> {
    let text = fs::read_to_string(get_repo_root().join("infra/docs/secrets.toml"))
        .expect("read infra/docs/secrets.toml");
    let doc: toml::Table = text.parse().expect("parse infra/docs/secrets.toml");
    let strings = |v: Option<&toml::Value>| -> Vec<String> {
        v.and_then(toml::Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut map = BTreeMap::new();
    for c in doc["credential"].as_array().expect("[[credential]]") {
        // A GitHub App key is made by hand; an Auth0 Flows connection keeps
        // its secret only in Auth0's vault, and Auth0's SMTP token only in
        // Auth0's email provider, never in a GitHub secret. A copy only puts
        // a secret that is declared elsewhere into a Worker.
        let mint = c.get("mint").and_then(toml::Value::as_str);
        if matches!(
            mint,
            Some("github-app" | "auth0-flow-connection" | "auth0-email-provider" | "copy")
        ) {
            continue;
        }
        let targets = strings(c.get("targets"));
        assert!(!targets.is_empty(), "no targets in {c:?}");
        for name in strings(c.get("secrets"))
            .into_iter()
            .chain(strings(c.get("plain")))
        {
            // A name may live in several places for different credentials:
            // each project's deploy token is CLOUDFLARE_API_TOKEN in its own
            // deploy-<project> environment (iam decision 0002).
            let places: &mut Vec<String> = map.entry(name).or_default();
            places.extend(targets.iter().cloned());
        }
    }
    assert!(
        map.contains_key("TOFU_STATE_WRITE_PASSWORD")
            && map.contains_key("TOFU_STATE_READ_PASSWORD"),
        "failed to read the declarations in infra/docs/secrets.toml: {map:?}"
    );
    map
}

fn referenced_secrets(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(pos) = rest.find("secrets.") {
        let after = &rest[pos + "secrets.".len()..];
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if !name.is_empty() && name != "GITHUB_TOKEN" {
            out.insert(name);
        }
        rest = after;
    }
    out
}

/// The environment a job runs in: its `environment` or `environment.name`.
/// An expression such as `${{ inputs.deploy && 'production' || '' }}` counts
/// as the one environment it names, since a step that reads the secret runs
/// only when it applies (mise-projects.yml).
fn job_environment(job: &Value) -> Option<&str> {
    let name = job["environment"]
        .as_str()
        .or_else(|| job["environment"]["name"].as_str())?;
    if !name.starts_with("${{") {
        return Some(name);
    }
    let mut quoted = name
        .split('\'')
        .skip(1)
        .step_by(2)
        .filter(|q| !q.is_empty());
    let first = quoted.next();
    assert!(
        quoted.next().is_none(),
        "environment {name:?} names more than one"
    );
    first
}

fn secret_visible_in_env(targets: &[String], job_env: Option<&str>) -> bool {
    targets
        .iter()
        .any(|t| t == "repo" || job_env == Some(t.as_str()))
}

#[test]
fn every_infra_job_secret_is_provisioned_in_its_environment() {
    let minted = parse_mint_where();
    let mut provisioned = minted.clone();
    for (name, env) in [
        ("CLOUDFLARE_ACCOUNT_ID", "repo"),
        ("GH_INFRA_READ_APP_KEY", "repo"),
        ("GH_INFRA_CREDENTIALS_APP_KEY", "infra-credentials"),
        ("AUTH0_INFRA_CREDENTIALS_DOMAIN", "infra-credentials"),
        ("AUTH0_INFRA_CREDENTIALS_CLIENT_ID", "infra-credentials"),
        ("AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET", "infra-credentials"),
        ("CLOUDFLARE_INFRA_CREDENTIALS_TOKEN", "infra-credentials"),
    ] {
        assert!(
            provisioned
                .insert(name.to_string(), vec![env.to_string()])
                .is_none(),
            "bootstrap secret {name} should not also be minted by infra/docs/secrets.toml"
        );
    }

    for wf_name in [
        "infra-plan.yml",
        "infra-apply.yml",
        "infra-drift.yml",
        "infra-mint.yml",
        "infra-bootstrap-admin.yml",
        "tofu-state-deploy.yml",
    ] {
        let (_, wf) = load(wf_name);
        for (job_id, job) in wf["jobs"].as_mapping().expect("jobs") {
            let job_env = job_environment(job);
            let job_text = serde_yaml::to_string(job).expect("job yaml");
            for secret in referenced_secrets(&job_text) {
                let targets = provisioned.get(&secret).unwrap_or_else(|| {
                    panic!("{wf_name} job {job_id:?} reads unknown secret {secret}")
                });
                assert!(
                    secret_visible_in_env(targets, job_env),
                    "{wf_name} job {job_id:?} (environment: {job_env:?}) reads {secret}, \
                     which is only provisioned in {targets:?}"
                );
            }
        }
    }

    let dir = get_repo_root().join(".github/workflows");
    for entry in fs::read_dir(&dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !(name.ends_with(".yml") || name.ends_with(".yaml")) {
            continue;
        }
        let (_, wf) = load(name);
        let Some(jobs) = wf["jobs"].as_mapping() else {
            continue;
        };
        for (job_id, job) in jobs {
            // A call to mise-projects.yml only names the secret so the called
            // job, which runs in `production`, can read it there.
            if job["uses"].as_str() == Some("./.github/workflows/mise-projects.yml") {
                continue;
            }
            let job_env = job_environment(job);
            let job_text = serde_yaml::to_string(job).expect("job yaml");
            for secret in referenced_secrets(&job_text) {
                if let Some(targets) = minted.get(&secret) {
                    assert!(
                        secret_visible_in_env(targets, job_env),
                        "{name} job {job_id:?} (environment: {job_env:?}) reads minted secret \
                         {secret}, which infra/docs/secrets.toml only puts in {targets:?}"
                    );
                }
            }
        }
    }
}

/// The Cloudflare deploy token is only a secret of `production` (limited to
/// main by the github stack) and `infra`, so every job that reads it runs in
/// one of them and no caller passes it to a reusable workflow
/// (standards/docs/runbooks/move-deploy-token-to-production.md).
#[test]
fn the_deploy_token_is_read_only_in_main_only_environments() {
    let minted = parse_mint_where();
    let places = minted
        .get("CLOUDFLARE_API_TOKEN")
        .cloned()
        .unwrap_or_default();
    assert!(
        places.starts_with(&["production".to_string(), "infra".to_string()]),
        "infra/docs/secrets.toml should put the shared deploy token in production and infra, got {places:?}"
    );
    assert!(
        places[2..].iter().all(|p| p.starts_with("deploy-")),
        "every other deploy token lives in its project's own deploy-<project> environment, got {places:?}"
    );
    let dir = get_repo_root().join(".github/workflows");
    let mut readers = 0;
    for entry in fs::read_dir(&dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !(name.ends_with(".yml") || name.ends_with(".yaml")) {
            continue;
        }
        let (_, wf) = load(name);
        let Some(jobs) = wf["jobs"].as_mapping() else {
            continue;
        };
        for (job_id, job) in jobs {
            let job_text = serde_yaml::to_string(job).expect("job yaml");
            if !referenced_secrets(&job_text).contains("CLOUDFLARE_API_TOKEN") {
                continue;
            }
            readers += 1;
            // A caller passes it only to mise-projects.yml, whose deploy job
            // runs in `production` and gets that value instead.
            if !job["uses"].is_null() {
                assert_eq!(
                    job["uses"].as_str(),
                    Some("./.github/workflows/mise-projects.yml"),
                    "{name} job {job_id:?} passes the deploy token to another reusable workflow"
                );
                continue;
            }
            let env = job_environment(job);
            assert!(
                matches!(env, Some("production" | "infra"))
                    || env.is_some_and(|e| e.starts_with("deploy-")),
                "{name} job {job_id:?} reads the deploy token outside production or infra \
                 (environment: {env:?})"
            );
        }
    }
    assert!(
        readers >= 7,
        "expected the deploy and read jobs, found {readers}"
    );
}

/// The step of `infra-bootstrap-admin.yml` that checks the typed account
/// ID, run on an event file holding `account` and `again`: whether it
/// passed, and its log.
fn check_typed_account(account: &str, again: &str) -> (bool, String) {
    let (_, wf) = load("infra-bootstrap-admin.yml");
    let steps = wf["jobs"]["save"]["steps"].as_sequence().expect("steps");
    let script = steps
        .iter()
        .filter_map(|s| s["run"].as_str())
        .find(|run| run.contains("::add-mask::"))
        .expect("the masking step");
    let name = format!("bootstrap-admin-{}-{}", std::process::id(), account.len());
    let path = std::env::temp_dir().join(name);
    let event =
        format!(r#"{{"inputs":{{"account_id":{account:?},"account_id_again":{again:?}}}}}"#);
    fs::write(&path, event).expect("write the event");
    let out = std::process::Command::new("bash")
        .args(["-c", script])
        .env("GITHUB_EVENT_PATH", &path)
        .output()
        .expect("run bash");
    fs::remove_file(&path).expect("remove the event");
    let log = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.success(), log)
}

#[test]
fn the_first_admins_account_id_is_checked_and_never_logged() {
    let (ok, log) = check_typed_account(" auth0|abc123 ", "auth0|abc123");
    assert!(ok, "{log}");
    assert_eq!(log, "::add-mask::auth0|abc123\n::add-mask::auth0|abc123\n");
    for id in ["google-oauth2|1234", "oidc|my-idp|a.b_c"] {
        let (ok, log) = check_typed_account(id, id);
        assert!(ok, "{log}");
    }
    for (account, again) in [
        ("auth0|abc123", "auth0|abc132"),
        ("auth0|abc123, auth0|b", "auth0|abc123, auth0|b"),
        // An email names nobody, and nor does one inside an ID.
        ("first@example.com", "first@example.com"),
        ("auth0|first@example.com", "auth0|first@example.com"),
        ("abc123", "abc123"),
        ("auth0|", "auth0|"),
        ("", ""),
        ("auth0|a\n::warning::auth0|b", "x"),
    ] {
        let (ok, log) = check_typed_account(account, again);
        assert!(!ok, "{account:?}");
        for line in log.lines() {
            let hidden = line.starts_with("::add-mask::") || line.starts_with("::error::");
            assert!(hidden, "{account:?} logs {line:?}");
        }
    }
}

#[test]
fn only_the_owner_saves_the_first_admins_account_id_and_no_step_prints_it() {
    let (text, wf) = load("infra-bootstrap-admin.yml");
    let on = wf["on"].as_mapping().expect("on");
    assert_eq!(on.len(), 1, "started by hand only");
    let job = &wf["jobs"]["save"];
    assert_eq!(job["environment"].as_str(), Some("infra-credentials"));
    let condition = job["if"].as_str().expect("a condition");
    for needed in [
        "github.ref == 'refs/heads/main'",
        "github.actor == github.repository_owner",
        "github.triggering_actor == github.repository_owner",
    ] {
        assert!(condition.contains(needed), "{condition}");
    }
    // GitHub logs a step's env and run, so an input may never be in either.
    assert!(!text.contains("${{ inputs."), "{text}");
    assert!(!text.contains("event.inputs"), "{text}");
}
