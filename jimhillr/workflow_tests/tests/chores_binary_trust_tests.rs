//! The gate never runs a `chores` it didn't build, and every other job runs
//! a prebuilt `chores` only once its attestation names tools-chores.yml on
//! main (forge decision 0006 amendment, adversarial review AR-01). A
//! `.sha256` beside the binary in the same release proves nothing: whoever
//! can replace one can replace both.

use std::fs;
use workflow_tests::*;

const SIGNER: &str =
    "https://github.com/jimhillr/monorepo/.github/workflows/tools-chores.yml@refs/heads/main";

fn read(name: &str) -> String {
    let path = get_workflow_path(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

fn parse(name: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&read(name)).unwrap_or_else(|e| panic!("parsing {name}: {e}"))
}

#[test]
fn test_gate_builds_chores_from_main_and_downloads_nothing() {
    let yaml = parse("gate-land.yml");
    let steps = serde_yaml::to_string(&yaml["jobs"]["land"]["steps"]).unwrap_or_default();
    assert!(
        !steps.contains("release download"),
        "the gate holds the keys to main; it must not run a downloaded binary"
    );
    assert!(steps.contains("cargo build --release --locked --manifest-path chores/Cargo.toml"));
    assert!(
        !steps.contains("rust-cache") && !steps.contains("actions/cache"),
        "a restored target/ is a binary the gate didn't build"
    );
    assert!(steps.contains("\"$RUNNER_TEMP/chores/chores\" land"));
}

#[test]
fn test_tools_chores_attests_every_build_on_main_only() {
    let yaml = parse("tools-chores.yml");
    let job = &yaml["jobs"]["build"];
    assert_eq!(job["if"].as_str(), Some("github.ref == 'refs/heads/main'"));
    assert_eq!(yaml["permissions"]["id-token"].as_str(), Some("write"));
    assert_eq!(yaml["permissions"]["attestations"].as_str(), Some("write"));
    let steps = job["steps"].as_sequence().cloned().unwrap_or_default();
    let names: Vec<&str> = steps.iter().filter_map(|s| s["name"].as_str()).collect();
    let attest = names.iter().position(|n| *n == "Attest");
    let publish = names.iter().position(|n| *n == "Publish");
    assert!(
        matches!((attest, publish), (Some(a), Some(p)) if a < p),
        "attest before publishing, so no release goes out unattested: {names:?}"
    );
    let text = read("tools-chores.yml");
    assert!(text.contains("actions/attest-build-provenance@"));
    assert!(text.contains("subject-path: out/chores-x86_64-linux"));
}

#[test]
fn test_every_download_of_chores_checks_its_attestation() {
    let mut checked = 0;
    for name in ["all-licenses.yml", "all-free-tier-usage.yml"] {
        let text = read(name);
        assert!(
            !text.contains("sha256sum -c chores-x86_64-linux.sha256"),
            "{name}: a .sha256 from the same release proves nothing"
        );
        assert!(text.contains("gh attestation verify"), "{name}");
        assert!(text.contains(&format!("CHORES_SIGNER: {SIGNER}")), "{name}");
        assert!(
            text.contains("--cert-identity \"$CHORES_SIGNER\""),
            "{name}"
        );
        assert!(text.contains("--source-ref refs/heads/main"), "{name}");
        assert!(text.contains("--deny-self-hosted-runners"), "{name}");
        assert!(text.contains("attestations: read"), "{name}");
        checked += 1;
    }
    // No other workflow may start downloading chores without these checks.
    let dir = get_workflow_path("gate-land.yml")
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| panic!("no workflows directory"));
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        let text = fs::read_to_string(&path).unwrap_or_default();
        if text.contains("release download \"$tag\"") {
            assert!(
                text.contains("gh attestation verify"),
                "{} downloads chores without checking its attestation",
                path.display()
            );
        }
    }
    assert_eq!(checked, 2);
}
