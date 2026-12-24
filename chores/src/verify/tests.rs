//! `chores verify` without Kani: which crates it proves and what it calls
//! a pass.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::crates::{Found, Listed, assign, find, harnesses};
use super::kani::{Proof, VERSION, parse, version_in};
use super::report::{Outcome, passed, summary};
use super::{append, prove};

fn listed(path: &str, harnesses: usize) -> Listed {
    Listed {
        path: path.into(),
        harnesses,
    }
}

fn proof(harness: &str, proven: bool) -> Proof {
    Proof {
        harness: harness.into(),
        proven,
        millis: 1500,
    }
}

fn outcome(harnesses: usize, proofs: Result<Vec<Proof>, String>) -> Outcome {
    Outcome {
        path: "pay/core".into(),
        harnesses,
        proofs,
    }
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn repo(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        write(dir.path(), path, text);
    }
    for args in [&["init", "-q"][..], &["add", "."][..]] {
        let status = Command::new("git")
            .current_dir(dir.path())
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    }
    dir
}

const HARNESS: &str = "#[kani::proof]\nfn a() {}\n    #[kani::proof_for_contract(b)]\nfn b() {}\n";

#[test]
fn counts_harness_attributes_not_mentions() {
    assert_eq!(harnesses(HARNESS), 2);
    assert_eq!(harnesses("// a #[kani::proof] in words\nfn a() {}"), 0);
}

#[test]
fn finds_every_listed_crate_and_its_harnesses() {
    let dir = repo(&[
        (
            "pay/docs/verification.toml",
            "[[crate]]\npath = \"core\"\nwhy = \"money\"\nfloor = 5\n[[crate]]\npath = \"gate\"\nwhy = \"access\"\n",
        ),
        ("db/docs/verification.toml", "[[crate]]\npath = \".\"\n"),
        ("pay/core/Cargo.toml", ""),
        ("pay/gate/Cargo.toml", ""),
        ("db/Cargo.toml", ""),
        ("pay/core/src/verification.rs", HARNESS),
        ("pay/core_old/src/lib.rs", HARNESS),
        ("db/src/lib.rs", "fn a() {}"),
    ]);
    assert_eq!(
        find(dir.path()).unwrap(),
        Found {
            listed: vec![
                listed("db", 0),
                listed("pay/core", 2),
                listed("pay/gate", 0)
            ],
            unlisted: vec!["pay/core_old/src/lib.rs".into()],
        }
    );
}

#[test]
fn a_listed_crate_that_does_not_exist_is_an_error() {
    let dir = repo(&[("pay/docs/verification.toml", "[[crate]]\npath = \"gone\"\n")]);
    let error = find(dir.path()).unwrap_err().to_string();
    assert!(error.contains("FV-001"), "{error}");
}

#[test]
fn the_deepest_listed_crate_owns_a_harness() {
    let found = assign(
        vec![listed("pay", 0), listed("pay/core", 0)],
        &[("pay/core/src/a.rs".into(), 1), ("pay/src/b.rs".into(), 3)],
    );
    assert_eq!(found.listed, [listed("pay", 3), listed("pay/core", 1)]);
}

#[test]
fn reads_kanis_report_and_version() {
    let json = r#"{"metadata":{},"verification_results":{"summary":{},"results":[
        {"harness_id":"verification::a","status":"Success","duration_ms":17647,"checks":[]},
        {"harness_id":"verification::b","status":"Failure","duration_ms":2002,"checks":[]}]}}"#;
    let proofs = parse(json).unwrap();
    assert_eq!(proofs[0].harness, "verification::a");
    assert_eq!(proofs[0].millis, 17647);
    assert_eq!([proofs[0].proven, proofs[1].proven], [true, false]);
    assert!(parse("{}").is_err());

    let text = format!("Kani Rust Verifier {VERSION} (cargo plugin)\nCBMC 6.11.0\n");
    assert_eq!(version_in(&text), Some(VERSION));
    assert_eq!(version_in("error: no such command: `kani`"), None);
}

#[test]
fn passes_only_when_every_harness_is_proven() {
    let ok = outcome(1, Ok(vec![proof("a", true)]));
    let bare = Outcome {
        path: "pay/gate".into(),
        ..outcome(0, Ok(vec![]))
    };
    assert!(passed(&[ok.clone(), bare.clone()], &[]));
    let text = summary(&[ok.clone(), bare.clone()], &[]);
    assert!(text.contains("| `pay/core` | 1 | 1 | 2 s |"), "{text}");
    assert!(text.contains("no proof yet: `pay/gate`"), "{text}");
    assert!(text.contains("Every harness is proven."), "{text}");

    for (bad, why) in [
        (outcome(1, Ok(vec![proof("a", false)])), "`a` isn't proven"),
        (outcome(2, Ok(vec![proof("a", true)])), "but Kani ran 1"),
        (outcome(1, Err("no report".into())), "no report"),
    ] {
        assert!(!passed(&[ok.clone(), bad.clone()], &[]));
        let text = summary(&[ok.clone(), bad], &[]);
        assert!(text.contains(why), "{text}");
    }
    assert!(!passed(&[ok], &["x/src/lib.rs".into()]), "FV-001");
    assert!(!passed(&[bare], &[]), "a run that proved nothing");
    assert!(!passed(&[], &[]), "a run that found nothing");
}

#[test]
fn one_crates_failure_does_not_stop_the_rest() {
    let crates = [listed("a", 1), listed("b", 0), listed("c", 1)];
    let mut asked = Vec::new();
    let outcomes = prove(&crates, |c| {
        asked.push(c.path.clone());
        anyhow::ensure!(c.path != "a", "didn't build");
        Ok(vec![proof("p", true)])
    });
    assert_eq!(asked, ["a", "c"]);
    assert_eq!(outcomes[0].proofs, Err("didn't build".into()));
    assert_eq!(outcomes[2].proofs, Ok(vec![proof("p", true)]));
}

#[test]
fn appends_the_summary() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("summary.md");
    append(&path, "one").unwrap();
    append(&path, "two").unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "one\ntwo\n");
}
