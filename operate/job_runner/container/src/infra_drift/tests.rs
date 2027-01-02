use std::path::PathBuf;

use operate_job_runner::run::{MAIN, run_id};
use operate_job_runner::step::Step;
use operate_job_runner::tofu::{PASSPHRASE, Ruleset};

use super::*;

/// A repository with one commit holding `files`, in a fresh folder.
fn commit(name: &str, files: &[(&str, &str)]) -> (PathBuf, gix::Repository, ObjectId) {
    let dir = std::env::temp_dir().join(format!("job-runner-tf-{name}-{}", std::process::id()));
    clean(&dir);
    let repo = gix::init_bare(dir.join("repo")).unwrap();
    let mut editor = repo.edit_tree(repo.empty_tree().id).unwrap();
    for (path, text) in files {
        let blob = repo.write_blob(text).unwrap();
        editor
            .upsert(*path, gix::object::tree::EntryKind::Blob, blob)
            .unwrap();
    }
    let tree = editor.write().unwrap();
    let who = gix::actor::SignatureRef {
        name: "Test".into(),
        email: "test@example.com".into(),
        time: "0 +0000",
    };
    let none = Vec::<ObjectId>::new();
    let id = repo
        .commit_as(who, who, "refs/heads/run", "files", tree, none)
        .unwrap()
        .detach();
    (dir, repo, id)
}

#[expect(clippy::disallowed_methods, reason = "deletes the test's folder")]
fn clean(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

#[expect(clippy::disallowed_methods, reason = "reads what the step wrote")]
fn wrote(dir: &Path, file: &str) -> String {
    std::fs::read_to_string(dir.join("tofu").join(file)).unwrap()
}

fn ask(stack: Stack) -> ContainerAsk {
    let vars = stack.provider_env().iter().copied().chain([PASSPHRASE]);
    ContainerAsk {
        id: run_id(0, Step::InfraDrift, MAIN),
        step: "infra-drift".into(),
        sha: MAIN.into(),
        inputs: [(STACK.to_string(), stack.name().to_string())].into(),
        source: "https://github.com/jimhillr/monorepo.git".into(),
        token: None,
        tofu: Some(TofuAsk {
            state: "ciphertext".into(),
            written_at: "2026-12-20T10:00:00Z".into(),
            env: vars
                .map(|n| (n.to_string(), format!("{n}-value")))
                .collect(),
            rulesets: (stack == Stack::Github).then(|| ruleset("2026-12-20T01:00:00-08:00")),
            private_reporting: (stack == Stack::Github).then_some(true),
        }),
        earlier: None,
    }
}

fn ruleset(updated_at: &str) -> Vec<Ruleset> {
    vec![Ruleset {
        name: "Main".into(),
        updated_at: updated_at.into(),
    }]
}

const GITHUB: &str =
    r#"{"resource":{"github_repository_ruleset":{"main":{"name":"Main","enforcement":"active"}}}}"#;

const FILES: [(&str, &str); 4] = [
    ("infra/out/github/main.tf.json", GITHUB),
    ("infra/out/github/.terraform.lock.hcl", "# github lock\n"),
    ("infra/out/auth0/main.tf.json", "{}"),
    ("infra/out/auth0/.terraform.lock.hcl", "# auth0 lock\n"),
];

/// A stand-in for `OpenTofu`: logs each call and its environment's names,
/// exits `plan` as told and prints `json` for `show`.
#[expect(
    clippy::disallowed_methods,
    reason = "writes a throwaway script under the temp folder"
)]
fn stand_in(dir: &Path, plan: i32, json: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let path = dir.join("fake-tofu");
    std::fs::write(dir.join("plan.json"), json).unwrap();
    let at = dir.display();
    let script = format!(
        "#!/bin/sh\necho \"$@\" >>{at}/calls\n/usr/bin/env >{at}/env\ncase \"$1\" in\n\
         plan) echo 'secret_thing = \"live-value\"'; echo \"bad $AUTH0_CLIENT_SECRET\" >&2; exit {plan} ;;\n\
         show) /bin/cat {at}/plan.json ;;\nesac\n"
    );
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn check(name: &str, ask: &ContainerAsk, plan: i32, json: &str) -> (PathBuf, Result<Said, String>) {
    let (dir, repo, id) = commit(name, &FILES);
    let program = stand_in(&dir, plan, json);
    let said = run(&repo, id, ask, &dir.join("tofu"), &program);
    (dir, said)
}

/// One update of a ruleset, of `attribute`.
fn drift(attribute: &str) -> String {
    serde_json::json!({ "resource_drift": [{
        "address": "github_repository_ruleset.main", "type": "github_repository_ruleset",
        "change": {
            "actions": ["update"],
            "before": { attribute: "live-value" }, "after": { attribute: "other-value" }
        }
    }]})
    .to_string()
}

#[test]
fn a_quiet_stack_runs_init_and_plan_with_only_its_own_environment() {
    let (dir, said) = check("quiet", &ask(Stack::Auth0), 0, "");
    let said = said.unwrap();
    assert_eq!((said.exit_code, said.found.len()), (0, 0));
    assert!(!said.log.contains("live-value"), "{}", said.log);
    let calls = wrote(&dir, "../calls");
    assert_eq!(
        calls,
        "init -no-color -input=false -lockfile=readonly\n\
         plan -no-color -input=false -refresh-only -lock=false -detailed-exitcode -out=drift.tfplan\n"
    );
    let mut names: Vec<String> = wrote(&dir, "../env")
        .lines()
        .filter_map(|l| l.split_once('=').map(|(n, _)| n.to_string()))
        // The stand-in's own shell sets these.
        .filter(|n| !["PWD", "OLDPWD", "SHLVL", "_"].contains(&n.as_str()))
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "AUTH0_CLIENT_ID",
            "AUTH0_CLIENT_SECRET",
            "AUTH0_DOMAIN",
            "HOME",
            "TF_INPUT",
            "TF_IN_AUTOMATION",
            PASSPHRASE,
        ]
    );
    assert_eq!(wrote(&dir, STATE), "ciphertext");
    assert_eq!(wrote(&dir, LOCK), "# auth0 lock\n");
    assert_eq!(
        wrote(&dir, BACKEND),
        r#"{"terraform":{"backend":{"local":{"path":"state.tfstate"}}}}"#
    );
    clean(&dir);
}

#[test]
fn drift_names_the_resource_and_never_a_value() {
    let (dir, said) = check("drift", &ask(Stack::Github), DRIFTED, &drift("enforcement"));
    let said = said.unwrap();
    assert_eq!(said.exit_code, DRIFTED);
    assert_eq!(said.found, ["github_repository_ruleset.main"]);
    assert!(said.log.contains("enforcement"), "{}", said.log);
    assert!(!said.log.contains("-value"), "{}", said.log);
    clean(&dir);
}

#[test]
fn what_the_vendor_writes_itself_is_not_drift() {
    let (dir, said) = check("etag", &ask(Stack::Github), DRIFTED, &drift("etag"));
    let said = said.unwrap();
    assert_eq!((said.exit_code, said.found.len()), (0, 0));
    assert!(said.log.contains("not drift"), "{}", said.log);
    clean(&dir);
}

#[test]
fn a_ruleset_edited_after_the_last_apply_is_drift() {
    let mut late = ask(Stack::Github);
    let with = late.tofu.as_mut().unwrap();
    with.rulesets = Some(ruleset("2026-12-20T02:00:01-08:00"));
    let (dir, said) = check("edited", &late, 0, "");
    let said = said.unwrap();
    assert_eq!(said.exit_code, DRIFTED);
    assert_eq!(said.found, ["the ruleset Main"]);
    clean(&dir);

    late.tofu.as_mut().unwrap().rulesets = Some(Vec::new());
    let (dir, said) = check("unlisted", &late, 0, "");
    assert!(said.unwrap_err().starts_with("can't tell"));
    clean(&dir);
}

#[test]
fn private_reporting_turned_off_is_drift() {
    let mut off = ask(Stack::Github);
    off.tofu.as_mut().unwrap().private_reporting = Some(false);
    let (dir, said) = check("reporting", &off, 0, "");
    let said = said.unwrap();
    assert_eq!(said.exit_code, DRIFTED);
    assert_eq!(said.found, ["private vulnerability reporting is off"]);
    clean(&dir);
}

#[test]
fn a_check_that_breaks_is_never_quiet() {
    let auth0 = ask(Stack::Auth0);
    let (dir, said) = check("failed", &auth0, 1, "");
    assert!(said.unwrap_err().starts_with("tofu plan: exit 1\n"));
    clean(&dir);
    let (dir, said) = check("no-plan", &auth0, DRIFTED, "not json");
    assert!(said.is_err());
    clean(&dir);

    let (dir, repo, id) = commit("absent", &FILES[..2]);
    let program = stand_in(&dir, 0, "");
    let why = run(&repo, id, &auth0, &dir.join("tofu"), &program).unwrap_err();
    assert!(
        why.ends_with("has no infra/out/auth0/main.tf.json"),
        "{why}"
    );
    let gone = dir.join("no-tofu");
    let why = run(&repo, id, &ask(Stack::Github), &dir.join("tofu"), &gone).unwrap_err();
    assert!(why.starts_with("starting "), "{why}");
    clean(&dir);
}

/// Infra Plan, Infra Apply and the drift check run the same `OpenTofu`.
#[test]
fn the_image_carries_the_version_infra_runs() {
    let pins = include_str!("../../../../../infra/mise.toml");
    let version = pins
        .lines()
        .find_map(|l| l.strip_prefix("opentofu = \""))
        .and_then(|l| l.strip_suffix('"'))
        .unwrap();
    let image = include_str!("../../Dockerfile");
    let asset = format!("/v{version}/tofu_{version}_linux_amd64.tar.gz /tofu.tar.gz\n");
    assert!(
        image.contains(&asset),
        "container/Dockerfile must install OpenTofu {version}"
    );
    assert!(image.contains(&format!("--from=tofu /tofu {PROGRAM}\n")));
}

/// The whole step with the real `OpenTofu`, on a stack of its built-in
/// provider with an encrypted state: `TOFU=<path> cargo test -- --ignored`.
#[test]
#[ignore = "needs OpenTofu: TOFU=<path to the binary>"]
#[expect(
    clippy::disallowed_methods,
    reason = "reads the state the test applied"
)]
fn real_opentofu_reads_the_encrypted_state() {
    let program = PathBuf::from(std::env::var("TOFU").unwrap());
    let stack = |encryption: &str| {
        format!(
            r#"{{"terraform":{{"backend":{{"http":{{"lock_method":"LOCK"}}}},"encryption":{encryption}}},
            "variable":{{"tofu_state_passphrase":{{"type":"string","sensitive":true}}}},
            "resource":{{"terraform_data":{{"x":{{"input":"live-value"}}}}}}}}"#
        )
    };
    let code = stack(
        r#"{"key_provider":{"pbkdf2":{"state":{"passphrase":"${var.tofu_state_passphrase}"}}},
        "method":{"aes_gcm":{"state":{"keys":"key_provider.pbkdf2.state"}}},
        "state":{"enforced":true,"method":"method.aes_gcm.state"},
        "plan":{"enforced":true,"method":"method.aes_gcm.state"}}"#,
    );
    let files = [
        ("infra/out/auth0/main.tf.json", code.as_str()),
        ("infra/out/auth0/.terraform.lock.hcl", ""),
    ];
    let (dir, repo, id) = commit("real", &files);
    let mut ask = ask(Stack::Auth0);

    // Make a state the way an apply does, encrypted.
    let made = dir.join("made");
    let with = ask.tofu.as_mut().unwrap();
    with.env
        .insert(PASSPHRASE.into(), "a-long-test-passphrase".into());
    write_out(&repo, id, Stack::Auth0, with, &made).unwrap();
    std::fs::remove_file(made.join(STATE)).unwrap();
    for args in [
        &["init", "-no-color"][..],
        &["apply", "-auto-approve", "-no-color"],
    ] {
        assert_eq!(tofu(&program, args, with, &made).unwrap().0, 0);
    }
    with.state = std::fs::read_to_string(made.join(STATE)).unwrap();
    assert!(with.state.contains("encrypted_data") && !with.state.contains("live-value"));

    let said = run(&repo, id, &ask, &dir.join("tofu"), &program).unwrap();
    assert_eq!((said.exit_code, said.found.len()), (0, 0), "{}", said.log);

    // The wrong passphrase can't tell, and says so.
    let with = ask.tofu.as_mut().unwrap();
    with.env
        .insert(PASSPHRASE.into(), "another-test-passphrase".into());
    assert!(run(&repo, id, &ask, &dir.join("again"), &program).is_err());
    clean(&dir);
}
