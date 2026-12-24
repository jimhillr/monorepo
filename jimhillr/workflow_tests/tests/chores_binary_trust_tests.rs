//! No workflow can write main with `chores`: the Gate Land job and
//! `chores land` are gone, since the merger Worker lands every change with
//! its own code (forge decision 0007). Every job that runs a prebuilt
//! `chores` does so only once its attestation names tools-chores.yml on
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
fn test_no_workflow_lands_with_chores() {
    assert!(
        !get_workflow_path("gate-land.yml").exists(),
        "the gate lands in the merger Worker; a CI job holding main's keys is attack surface"
    );
    let dir = get_workflow_path("tools-chores.yml")
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| panic!("no workflows directory"));
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        let text = fs::read_to_string(&path).unwrap_or_default();
        assert!(
            !text.contains("environment: gate"),
            "{} uses the gate environment, which holds a key to main",
            path.display()
        );
    }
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
    let dir = get_workflow_path("tools-chores.yml")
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

#[test]
fn test_tools_clis_attests_every_build_on_main_only() {
    let yaml = parse("tools-clis.yml");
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
    assert!(read("tools-clis.yml").contains("actions/attest-build-provenance@"));
}

/// Pull request CI runs the chores, risk and cost CLIs prebuilt
/// (forge/issues/ci-minutes-prebuilt-clis.md), each only once its
/// attestation names the workflow on main that publishes it.
#[test]
fn test_pull_request_ci_runs_attested_prebuilt_clis() {
    let text = read("pull-request-ci.yml");
    for compile in [
        "-p risk_cli --",
        "-p cost_cli --",
        "--manifest-path chores/Cargo.toml --",
    ] {
        assert!(
            !text.contains(compile),
            "pull-request-ci.yml compiles a CLI on every push ({compile}); fetch its release"
        );
    }
    assert!(text.contains(&format!("CHORES_SIGNER: {SIGNER}")));
    assert!(text.contains(
        "CLIS_SIGNER: https://github.com/jimhillr/monorepo/.github/workflows/tools-clis.yml@refs/heads/main"
    ));
    assert!(text.contains("gh attestation verify"));
    assert!(text.contains("--source-ref refs/heads/main --deny-self-hosted-runners"));
    assert!(text.contains("attestations: read"));
    assert!(
        !text.contains("sha256sum -c"),
        "a .sha256 from the same release proves nothing"
    );
}

/// The CI image's attestation lives on GitHub, where `gh attestation verify`
/// looks. `push-to-registry` needs a `docker login` the workflow doesn't do,
/// and failed its first run after the image was already published.
#[test]
fn test_tools_ci_image_attests_on_github_without_a_registry_login() {
    let yaml = parse("tools-ci-image.yml");
    let job = &yaml["jobs"]["build"];
    assert_eq!(job["if"].as_str(), Some("github.ref == 'refs/heads/main'"));
    assert_eq!(yaml["permissions"]["id-token"].as_str(), Some("write"));
    assert_eq!(yaml["permissions"]["attestations"].as_str(), Some("write"));
    let steps = job["steps"].as_sequence().cloned().unwrap_or_default();
    let attest = steps
        .iter()
        .find(|s| s["name"].as_str() == Some("Attest"))
        .unwrap_or_else(|| panic!("tools-ci-image.yml has no Attest step"));
    assert_eq!(
        attest["with"]["subject-digest"].as_str(),
        Some("${{ steps.publish.outputs.digest }}")
    );
    assert!(
        attest["with"]["push-to-registry"].is_null(),
        "pushing the attestation to ghcr.io fails without a docker login"
    );
}
