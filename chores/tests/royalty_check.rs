//! `chores royalty-check` end to end, against a tiny stand-in for the
//! royalty CLI: it passes only when that CLI built, ran and found nothing.

mod common;

use common::{Ran, Repo};

/// Finds an error in a file that says `bad`, and crashes on one that says
/// `crash`.
const CLI: &str = r#"fn main() {
    let file = std::env::args().nth(2).unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains("crash"), "stand-in crash");
    if text.contains("bad") {
        println!("error[RTOML-001] {file}: bad");
        std::process::exit(1);
    }
}
"#;

fn repo(main: &str, royalty_toml: Option<&str>) -> Repo {
    let repo = Repo::new();
    repo.write(
        "royalty/Cargo.toml",
        "[package]\nname = \"royalty_cli\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[[bin]]\nname = \"royalty\"\npath = \"main.rs\"\n\n[workspace]\n",
    );
    repo.write("royalty/main.rs", main);
    repo.write("royalty/mise.toml", "");
    repo.write("royalty/royalty.toml", "fine");
    repo.write("app/mise.toml", "");
    if let Some(text) = royalty_toml {
        repo.write("app/royalty.toml", text);
    }
    repo.stage();
    repo
}

fn check(repo: &Repo) -> (Option<i32>, Ran) {
    let out = repo
        .command(&["royalty-check"])
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap();
    (out.status.code(), out.into())
}

#[test]
fn passes_when_every_file_is_valid() {
    let (code, ran) = check(&repo(CLI, Some("fine")));
    assert_eq!(code, Some(0), "{}{}", ran.stdout, ran.stderr);
    assert_eq!(ran.stdout, "royalty check: ok (2 royalty.toml files)\n");
}

#[test]
fn fails_on_a_finding_or_a_missing_file() {
    let (code, ran) = check(&repo(CLI, Some("bad")));
    assert_eq!(code, Some(1), "{}{}", ran.stdout, ran.stderr);
    assert!(ran.stdout.contains("error[RTOML-001] app/royalty.toml"));

    let (code, ran) = check(&repo(CLI, None));
    assert_eq!(code, Some(1), "{}{}", ran.stdout, ran.stderr);
    assert!(
        ran.stdout
            .contains("error[ROY-001] app has no royalty.toml")
    );
}

#[test]
fn fails_when_the_cli_does_not_build() {
    let (code, ran) = check(&repo("fn main() { not rust }", Some("fine")));
    assert_eq!(code, Some(2), "{}{}", ran.stdout, ran.stderr);
    assert!(ran.stderr.contains("does not build"), "{}", ran.stderr);
    assert!(!ran.stdout.contains("ok"), "{}", ran.stdout);
}

#[test]
fn fails_when_the_cli_crashes() {
    let (code, ran) = check(&repo(CLI, Some("crash")));
    assert_eq!(code, Some(2), "{}{}", ran.stdout, ran.stderr);
    assert!(ran.stderr.contains("stand-in crash"), "{}", ran.stderr);
}
