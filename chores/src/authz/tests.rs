use std::fs;
use std::path::Path;

use auth_sdk_authz::seal::OpeningKey;
use getrandom::SysRng;
use getrandom::rand_core::UnwrapErr;

use super::check::authz_folders;
use super::*;

const SCHEMA: &str = "definition user {}
definition blue_eel {
  relation admin: user
  relation domain_expert: user
  permission appoint = admin
  permission tune = domain_expert + admin
}
";

fn product(root: &Path, project: &str) -> OpeningKey {
    let key = OpeningKey::generate(project, &mut UnwrapErr(SysRng)).unwrap();
    let dir = root.join(project).join("authz");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("schema.zed"), SCHEMA).unwrap();
    fs::write(dir.join("recipient.pub"), key.recipient().to_text()).unwrap();
    key
}

#[test]
fn seal_then_open_gives_the_relationships() {
    let root = tempfile::tempdir().unwrap();
    let key = product(root.path(), "sparkhill");
    let path = seal(root.path(), "sparkhill", "admin", "owner-1", "auth0|jim").unwrap();
    assert!(path.ends_with("sparkhill/authz/grants/admin/owner-1.sealed"));
    seal(
        root.path(),
        "sparkhill",
        "domain_expert",
        "expert-1",
        "auth0|ann",
    )
    .unwrap();

    let lines: Vec<String> = open(root.path(), "sparkhill", &key)
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        lines,
        [
            "blue_eel:main#admin@user:auth0|jim",
            "blue_eel:main#domain_expert@user:auth0|ann",
        ]
    );
}

#[test]
fn a_role_change_is_a_move() {
    let root = tempfile::tempdir().unwrap();
    let key = product(root.path(), "sparkhill");
    let from = seal(
        root.path(),
        "sparkhill",
        "domain_expert",
        "expert-1",
        "auth0|ann",
    )
    .unwrap();
    let to = root
        .path()
        .join("sparkhill/authz/grants/admin/expert-1.sealed");
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    fs::rename(from, to).unwrap();
    let lines: Vec<String> = open(root.path(), "sparkhill", &key)
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(lines, ["blue_eel:main#admin@user:auth0|ann"]);
}

#[test]
fn seal_refuses_bad_grants() {
    let root = tempfile::tempdir().unwrap();
    product(root.path(), "sparkhill");
    seal(root.path(), "sparkhill", "admin", "owner-1", "auth0|jim").unwrap();
    // The handle is in use (under any relation).
    assert!(
        seal(
            root.path(),
            "sparkhill",
            "domain_expert",
            "owner-1",
            "auth0|x"
        )
        .is_err()
    );
    // A handle that could name someone, a relation the schema lacks, a
    // permission instead of a relation, and a bad subject.
    assert!(seal(root.path(), "sparkhill", "admin", "jim-1", "auth0|x").is_err());
    assert!(seal(root.path(), "sparkhill", "editor", "editor-1", "auth0|x").is_err());
    assert!(seal(root.path(), "sparkhill", "tune", "owner-2", "auth0|x").is_err());
    assert!(seal(root.path(), "sparkhill", "admin", "owner-2", "not an id").is_err());
}

#[test]
fn open_refuses_another_products_key_and_a_bad_grant() {
    let root = tempfile::tempdir().unwrap();
    let key = product(root.path(), "sparkhill");
    let other = product(root.path(), "cookbook");
    seal(root.path(), "sparkhill", "admin", "owner-1", "auth0|jim").unwrap();
    assert!(open(root.path(), "sparkhill", &other).is_err());

    // A grant sealed for cookbook and copied into sparkhill fails the
    // whole run, so a deploy never ships a partial set.
    seal(root.path(), "cookbook", "admin", "owner-1", "auth0|x").unwrap();
    fs::copy(
        root.path()
            .join("cookbook/authz/grants/admin/owner-1.sealed"),
        root.path()
            .join("sparkhill/authz/grants/admin/owner-2.sealed"),
    )
    .unwrap();
    let message = format!("{:#}", open(root.path(), "sparkhill", &key).unwrap_err());
    assert!(message.contains("owner-2.sealed"), "{message}");
}

#[test]
fn folders_are_found_by_their_files() {
    let files: Vec<String> = [
        "sparkhill/authz/schema.zed",
        "sparkhill/authz/recipient.pub",
        "sparkhill/authz/grants/admin/owner-1.sealed",
        "sparkhill/authz/examples.txt",
        "auth_sdk/authz/src/lib.rs",
        "auth_sdk/authz/tests/schemas/blue_eel/schema.zed",
        "pane/web/authz/grants/x",
    ]
    .map(str::to_owned)
    .to_vec();
    let folders = authz_folders(&files);
    assert_eq!(
        folders.keys().collect::<Vec<_>>(),
        ["pane/web", "sparkhill"]
    );
    assert_eq!(
        folders["sparkhill"],
        ["schema.zed", "recipient.pub", "grants/admin/owner-1.sealed"]
    );
}

fn git(root: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

fn codes(root: &Path) -> Vec<(String, String)> {
    git(root, &["add", "-A"]);
    check(root)
        .unwrap()
        .into_iter()
        .map(|f| (f.code.to_owned(), f.path))
        .collect()
}

#[test]
fn check_finds_each_rule() {
    let root = tempfile::tempdir().unwrap();
    let r = root.path();
    git(r, &["init", "-q"]);
    fs::create_dir_all(r.join("standards")).unwrap();
    fs::write(
        r.join("standards/reviewers.toml"),
        "[domains.credential]\npaths = [\"infra/**\", \"**/authz/grants/**\", \"**/authz/recipient.pub\"]\n",
    )
    .unwrap();
    product(r, "sparkhill");
    seal(r, "sparkhill", "admin", "owner-1", "auth0|jim").unwrap();
    assert_eq!(codes(r), []);

    let grants = r.join("sparkhill/authz/grants");
    fs::create_dir_all(grants.join("domain_expert")).unwrap();
    fs::create_dir_all(grants.join("editor")).unwrap();
    fs::copy(
        grants.join("admin/owner-1.sealed"),
        grants.join("domain_expert/jim-1.sealed"),
    )
    .unwrap();
    fs::copy(
        grants.join("admin/owner-1.sealed"),
        grants.join("domain_expert/owner-1.sealed"),
    )
    .unwrap();
    fs::copy(
        grants.join("admin/owner-1.sealed"),
        grants.join("editor/editor-1.sealed"),
    )
    .unwrap();
    fs::write(
        grants.join("admin/owner-2.sealed"),
        "jimhillr-authz-sealed v1\nAAAA\n",
    )
    .unwrap();
    fs::write(grants.join("admin/owner-3.txt"), "").unwrap();
    fs::create_dir_all(r.join("cookbook/authz/grants/manager")).unwrap();
    fs::copy(
        grants.join("admin/owner-1.sealed"),
        r.join("cookbook/authz/grants/manager/curator-1.sealed"),
    )
    .unwrap();
    fs::write(
        r.join("standards/reviewers.toml"),
        "[domains.credential]\npaths = [\"infra/**\"]\n",
    )
    .unwrap();

    let at = |p: &str| p.to_owned();
    let mut found = codes(r);
    found.sort();
    assert_eq!(
        found,
        [
            ("AUZ-001".to_owned(), at("cookbook/authz/")),
            (
                "AUZ-001".to_owned(),
                at("sparkhill/authz/grants/admin/owner-3.txt")
            ),
            (
                "AUZ-001".to_owned(),
                at("sparkhill/authz/grants/editor/editor-1.sealed")
            ),
            (
                "AUZ-002".to_owned(),
                at("sparkhill/authz/grants/domain_expert/jim-1.sealed")
            ),
            (
                "AUZ-003".to_owned(),
                at("sparkhill/authz/grants/admin/owner-2.sealed")
            ),
            (
                "AUZ-003".to_owned(),
                at("sparkhill/authz/grants/domain_expert/owner-1.sealed")
            ),
            ("AUZ-004".to_owned(), at("cookbook/authz/recipient.pub")),
            ("AUZ-005".to_owned(), at("standards/reviewers.toml")),
            ("AUZ-005".to_owned(), at("standards/reviewers.toml")),
            (
                "AUZ-008".to_owned(),
                at("cookbook/authz/grants/manager/curator-1.sealed")
            ),
            (
                "AUZ-008".to_owned(),
                at("sparkhill/authz/grants/domain_expert/owner-1.sealed")
            ),
            (
                "AUZ-008".to_owned(),
                at("sparkhill/authz/grants/editor/editor-1.sealed")
            ),
        ]
    );
}

#[test]
fn the_repo_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let findings = check(&root).unwrap();
    assert!(findings.is_empty(), "{findings:?}");
}

#[test]
fn check_finds_the_access_pattern_rules() {
    let root = tempfile::tempdir().unwrap();
    let r = root.path();
    git(r, &["init", "-q"]);
    fs::create_dir_all(r.join("standards")).unwrap();
    fs::write(
        r.join("standards/reviewers.toml"),
        "[domains.credential]\npaths = [\"**/authz/grants/**\", \"**/authz/recipient.pub\"]\n",
    )
    .unwrap();
    product(r, "sparkhill");
    seal(r, "sparkhill", "admin", "owner-1", "auth0|jim").unwrap();
    let levels = r.join("sparkhill/authz/levels.toml");
    fs::write(
        &levels,
        "[[level]]\nrelation = \"domain_expert\"\nname = \"Domain expert\"\ndescription = \"Reviews letters.\"\n",
    )
    .unwrap();
    assert_eq!(codes(r), []);

    // AUZ-007: admin is never a level.
    fs::write(
        &levels,
        "[[level]]\nrelation = \"admin\"\nname = \"Admin\"\ndescription = \"All.\"\n",
    )
    .unwrap();
    assert_eq!(
        codes(r),
        [(
            "AUZ-007".to_owned(),
            "sparkhill/authz/levels.toml".to_owned()
        )]
    );

    // AUZ-008: a sealed grant for a level.
    fs::remove_file(&levels).unwrap();
    seal(r, "sparkhill", "domain_expert", "expert-1", "auth0|ann").unwrap();
    assert_eq!(
        codes(r),
        [(
            "AUZ-008".to_owned(),
            "sparkhill/authz/grants/domain_expert/expert-1.sealed".to_owned()
        )]
    );

    // AUZ-006: a schema with no `appoint`.
    git(
        r,
        &[
            "rm",
            "-q",
            "-r",
            "--cached",
            "sparkhill/authz/grants/domain_expert",
        ],
    );
    fs::remove_dir_all(r.join("sparkhill/authz/grants/domain_expert")).unwrap();
    fs::write(
        r.join("sparkhill/authz/schema.zed"),
        SCHEMA.replace("  permission appoint = admin\n", ""),
    )
    .unwrap();
    assert_eq!(
        codes(r),
        [(
            "AUZ-006".to_owned(),
            "sparkhill/authz/schema.zed".to_owned()
        )]
    );
}
