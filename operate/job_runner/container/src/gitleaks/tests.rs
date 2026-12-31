use std::path::PathBuf;

use super::*;
use crate::history::tests::{commit, folder, git, key};
use crate::zizmor::tests::clean;

/// A repository with our rules and one line on `main`.
fn origin(name: &str) -> (PathBuf, gix::Repository, ObjectId) {
    let dir = folder(name);
    commit(
        &dir,
        CONFIG,
        include_str!("../../../../../.gitleaks.toml"),
        "rules",
    );
    commit(&dir, IGNORE, "# none\n", "ignores");
    commit(&dir, "a.txt", "a\n", "a");
    let repo = gix::open(&dir).unwrap();
    let id = repo.head_id().unwrap().detach();
    (dir, repo, id)
}

/// A shell script under the name `name`.
#[expect(
    clippy::disallowed_methods,
    reason = "writes a throwaway script under the temp folder"
)]
fn script(dir: &Path, name: &str, text: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{text}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// Runs the step with a stand-in gitleaks that says it scanned `commits`
/// commits, writes `report` and exits with `code`.
fn scan(name: &str, commits: usize, report: &str, code: i32) -> Result<Said, String> {
    let (dir, repo, id) = origin(name);
    let says = format!(
        "echo \"$@\"\nset -e\ngit -C . log\nprintf '%s' '{report}' > {REPORT}\n\
         echo '1:00AM INF {commits} commits scanned.' >&2\nexit {code}"
    );
    let gitleaks = script(&dir, "gitleaks-stand-in", &says);
    let git = script(
        &dir,
        "git-stand-in",
        "while read -r l; do echo \"$l\"; done < history.patch",
    );
    let said = run(&repo, id, &dir.join("files"), (&gitleaks, &git));
    clean(&dir).unwrap();
    said
}

#[test]
fn a_clean_scan_reads_the_patch_through_the_stand_in_git() {
    let said = scan("clean", 3, "[]", 0).unwrap();
    assert_eq!((said.exit_code, said.found.len()), (0, 0));
    assert!(
        said.log.contains(
            "git --no-banner --no-color --verbose --redact --config .gitleaks.toml --gitleaks-ignore-path .gitleaksignore --report-format json --report-path report.json --exit-code 2 .\n"
        ),
        "{}",
        said.log
    );
    assert!(said.log.contains("+++ b/a.txt"), "{}", said.log);
}

#[test]
fn a_finding_is_named_without_its_secret() {
    let one = r#"{"RuleID":"r","File":"a.txt","Commit":"0123456789abcdef","StartLine":1,"Secret":"sssh","Match":"sssh"}"#;
    let said = scan("found", 3, &format!("[{one},{one}]"), FOUND).unwrap();
    assert_eq!(said.exit_code, FOUND);
    assert_eq!(said.found, ["r in a.txt at 012345678"]);
}

#[test]
fn a_scan_that_missed_something_never_passes() {
    // gitleaks exits 0 when its git fails, having scanned less.
    let why = scan("short", 2, "[]", 0).unwrap_err();
    assert!(
        why.starts_with("gitleaks didn't scan all 3 commits"),
        "{why}"
    );
    let why = scan("broke", 3, "[]", 1).unwrap_err();
    assert!(why.starts_with("gitleaks exited with 1"), "{why}");
    let why = scan("odd", 3, "[]", FOUND).unwrap_err();
    assert!(why.contains("disagree"), "{why}");
    assert!(scan("garbled", 3, "{", 0).is_err());
    assert_eq!(scanned("no such line"), None);
}

#[test]
fn no_rules_or_no_gitleaks_is_never_a_pass() {
    let dir = folder("bare");
    commit(&dir, "a.txt", "a\n", "a");
    let repo = gix::open(&dir).unwrap();
    let id = repo.head_id().unwrap().detach();
    let absent = dir.join("absent");
    let why = run(&repo, id, &dir.join("files"), (&absent, &absent)).unwrap_err();
    assert!(why.ends_with("has no .gitleaks.toml"), "{why}");
    clean(&dir).unwrap();

    let (dir, repo, id) = origin("gone");
    let absent = dir.join("absent");
    let why = run(&repo, id, &dir.join("files"), (&absent, &absent)).unwrap_err();
    assert!(why.starts_with("starting "), "{why}");
    clean(&dir).unwrap();
}

/// The real thing: `GITLEAKS=<path> cargo test -- --ignored`. A secret that
/// was deleted, one on a branch and one only a tag reaches are all found.
#[test]
#[ignore = "needs the gitleaks binary"]
#[expect(
    clippy::disallowed_methods,
    reason = "GITLEAKS says where the binary to test is"
)]
fn the_real_gitleaks_finds_secrets_all_over_history() {
    let gitleaks = PathBuf::from(std::env::var_os("GITLEAKS").unwrap());
    // cargo builds the program in a folder above the tests.
    let test = std::env::current_exe().unwrap();
    let program = test
        .ancestors()
        .map(|dir| dir.join("job-runner"))
        .find(|path| path.is_file())
        .unwrap();
    let (dir, _, _) = origin("real");
    let secret = |seed| format!("one\nkey = \"{}\"\n", key(seed));
    let deleted = commit(&dir, "with space \u{e9}.txt", secret('A'), "deleted later");
    commit(&dir, "with space \u{e9}.txt", "gone\n", "deleted");
    git(&dir, &["checkout", "-qb", "side"]);
    let side = commit(&dir, "side.txt", secret('B'), "side");
    git(&dir, &["checkout", "-q", "--detach", "main"]);
    let tagged = commit(&dir, "tagged.txt", secret('C'), "tagged");
    git(&dir, &["tag", "v1"]);

    let repo = gix::open(&dir).unwrap();
    let id = repo.find_reference("main").unwrap().id().detach();
    let said = run(&repo, id, &dir.join("files"), (&gitleaks, &program)).unwrap();
    clean(&dir).unwrap();
    assert_eq!(said.exit_code, FOUND, "{}", said.log);
    let rule = "posthog-personal-api-key";
    assert_eq!(
        said.found,
        [
            format!("{rule} in side.txt at {}", &side[..9]),
            format!("{rule} in tagged.txt at {}", &tagged[..9]),
            format!("{rule} in with space \u{e9}.txt at {}", &deleted[..9]),
        ]
    );
    for seed in ['A', 'B', 'C'] {
        assert!(!said.log.contains(&key(seed)), "a secret is in the log");
    }
}

/// The weekly scan and the hooks and PR CI run the same gitleaks.
#[test]
fn the_image_carries_the_version_the_hooks_run() {
    let script = include_str!("../../../../../standards/scripts/secrets-check.sh");
    let version = script
        .lines()
        .find_map(|l| l.strip_prefix("GITLEAKS_VERSION="))
        .unwrap();
    let image = include_str!("../../Dockerfile");
    let asset = format!("/v{version}/gitleaks_{version}_linux_x64.tar.gz /gitleaks.tar.gz");
    assert!(
        image.contains(&asset),
        "container/Dockerfile must install gitleaks {version}"
    );
    assert!(image.contains(&format!("--from=gitleaks /gitleaks {PROGRAM}\n")));
}
