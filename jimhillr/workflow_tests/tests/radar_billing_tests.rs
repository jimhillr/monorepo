//! How each vendor's billing is checked: RAD-007 of
//! `standards/scripts/radar.sh`, and the budget files in `cost/budgets/`
//! (cost decision 0002).

use std::fs;
use std::path::Path;
use std::process::Command;

use workflow_tests::get_repo_root;

/// Copies what `radar.sh check` reads into `dir`, with `edit` made to
/// radar.json by jq, and returns what the check says.
fn radar(dir: &Path, edit: &str) -> String {
    let root = get_repo_root();
    for file in [
        "standards/scripts/radar.sh",
        "standards/settings.toml",
        "standards/docs/tech-radar.md",
    ] {
        let to = dir.join(file);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{file}: {e}"));
        }
        fs::copy(root.join(file), to).unwrap_or_else(|e| panic!("{file}: {e}"));
    }
    let edited = Command::new("jq")
        .arg(edit)
        .arg(root.join("standards/radar/radar.json"))
        .output()
        .unwrap_or_else(|e| panic!("jq: {e}"));
    assert!(edited.status.success(), "jq {edit}");
    fs::create_dir_all(dir.join("standards/radar")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(dir.join("standards/radar/radar.json"), edited.stdout)
        .unwrap_or_else(|e| panic!("{e}"));
    let out = Command::new("bash")
        .arg(dir.join("standards/scripts/radar.sh"))
        .arg("check")
        .output()
        .unwrap_or_else(|e| panic!("radar.sh: {e}"));
    // The copy has no exemplar projects, so it always fails (RAD-004).
    assert!(!out.status.success());
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn test_a_vendor_needs_a_billing_check() {
    let billing =
        |name: &str, change: &str| format!(r#"map(if .name == "{name}" then {change} else . end)"#);
    let cases = [
        (
            billing("Auth0", "del(.billing)"),
            "Auth0: a vendor needs billing",
        ),
        (
            billing("Auth0", r#".billing.api = ["auth0"]"#),
            "auth0 is not a vendor the billing check reads",
        ),
        (
            billing("Auth0", r#".billing.human = "nope""#),
            "nope is not a setting id",
        ),
        (
            billing("Neon", r#".ring = "Trial""#),
            "Neon: an Trial vendor needs a billing check",
        ),
    ];
    let tmp = std::env::temp_dir().join(format!("radar-billing-{}", std::process::id()));
    for (i, (edit, why)) in cases.iter().enumerate() {
        let said = radar(&tmp.join(i.to_string()), edit);
        assert!(
            said.lines()
                .any(|l| l.contains("RAD-007") && l.contains(why)),
            "{why}: {said}"
        );
    }
    let clean = radar(&tmp.join("clean"), ".");
    assert!(!clean.contains("RAD-007"), "{clean}");
    fs::remove_dir_all(&tmp).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn test_every_budget_file_is_whole() {
    let dir = get_repo_root().join("cost/budgets");
    let mut checked = 0;
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let name = path.display();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        let budget: toml::Value = toml::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        let word = |key: &str| {
            budget
                .get(key)
                .and_then(toml::Value::as_str)
                .unwrap_or_else(|| panic!("{name} has no {key}"))
        };
        for key in ["vendor", "api", "status", "note"] {
            word(key);
        }
        let mode = word("mode");
        assert!(["free", "billed"].contains(&mode), "{name}: mode {mode}");
        let period = word("period");
        assert!(["month", "year"].contains(&period), "{name}: {period}");
        let usd = budget
            .get("usd")
            .and_then(|v| v.as_float().or_else(|| v.as_integer().map(|n| n as f64)))
            .unwrap_or_else(|| panic!("{name} has no usd"));
        assert!(usd >= 0.0 && (mode == "billed" || usd == 0.0), "{name}");
        checked += 1;
    }
    assert!(checked > 5, "only {checked} budget files");
}
