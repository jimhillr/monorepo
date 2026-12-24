#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::process::Command;

use jimhillr_model::Product;

use super::baseline::{Counts, compare, lowered};
use super::scan::{lines, reads};
use super::{check, update};

const PRODUCT: &str = r#"
name = "Otter"
site_host = "otter.jimhillr.com"
api_host = "api.otter.jimhillr.com"
mail_domain = "jimhillr.com"
theme = "otter"
operator_line = "Otter is made by jimhillr."

[addresses]
privacy = "privacy@jimhillr.com"
security = "security@jimhillr.com"
"#;

fn product() -> Product {
    Product::parse(PRODUCT).unwrap()
}

fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn track(root: &Path) {
    for args in [vec!["init", "-q"], vec!["add", "-A"]] {
        let ok = Command::new("git").arg("-C").arg(root).args(args).status();
        assert!(ok.unwrap().success());
    }
}

fn rules(root: &Path) -> Vec<&'static str> {
    let findings = check(root, "otter").unwrap();
    findings.iter().map(|f| f.rule).collect()
}

fn counts(pairs: &[(&str, usize)]) -> Counts {
    pairs.iter().map(|(f, n)| ((*f).to_string(), *n)).collect()
}

#[test]
fn counts_lines_with_the_hosts_or_an_address() {
    let count = |text| lines(text, false, &product());
    for yes in [
        "https://otter.jimhillr.com/",
        "see otter.jimhillr.com.",
        "\"api.otter.jimhillr.com\"",
        "mailto:hi@jimhillr.com",
    ] {
        assert_eq!(count(yes), 1, "{yes}");
    }
    for no in [
        "https://account.jimhillr.com",
        "sea-otter.jimhillr.com",
        "www.otter.jimhillr.com",
        "otter.jimhillr.com.evil.example",
        "hi@jimhillr.community",
        "the @jimhillr.com zone",
    ] {
        assert_eq!(count(no), 0, "{no}");
    }
    assert_eq!(
        count("a@jimhillr.com otter.jimhillr.com\n\nb@jimhillr.com"),
        2
    );
}

#[test]
fn a_rust_test_module_at_the_end_does_not_count() {
    let text = "// otter.jimhillr.com\n#[cfg(test)]\nmod tests {\n// otter.jimhillr.com\n}\n";
    assert_eq!(lines(text, true, &product()), 1);
    let kept = "#[cfg(test)]\nmod tests;\n// otter.jimhillr.com\n";
    assert_eq!(lines(kept, true, &product()), 1);
}

#[test]
fn reads_code_and_config_but_not_docs_or_tests() {
    for yes in [
        "index.html",
        "api/wrangler.toml",
        "web/_headers",
        "src/a.rs",
    ] {
        assert!(reads(yes), "{yes}");
    }
    for no in [
        "docs/api.toml",
        "issues/a.toml",
        "web/e2e/helper.ts",
        "src/tests.rs",
        "src/flow_tests.rs",
        "web/a.spec.ts",
        "README.md",
        ".config/a.toml",
    ] {
        assert!(!reads(no), "{no}");
    }
}

#[test]
fn the_baseline_only_shrinks() {
    let allowed = counts(&[("a", 3), ("b", 1), ("gone", 2)]);
    let found = counts(&[("a", 1), ("b", 4), ("new", 1)]);
    assert_eq!(lowered(&allowed, &found), counts(&[("a", 1), ("b", 1)]));
    let got: Vec<_> = compare("otter", &allowed, &found)
        .into_iter()
        .map(|(rule, message)| (rule, message.contains("new")))
        .collect();
    assert_eq!(
        got,
        [
            ("ISO-008", false),
            ("ISO-008", true),
            ("ISO-009", false),
            ("ISO-009", false)
        ]
    );
}

#[test]
fn only_a_product_people_use_needs_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let project = |plane: &str, phase: &str| {
        let text = format!("plane = \"{plane}\"\nphase = \"{phase}\"\n");
        put(dir.path(), "otter/docs/project.toml", &text);
        rules(dir.path())
    };
    assert_eq!(project("product", "live"), ["ISO-006"]);
    assert!(project("product", "building").is_empty());
    assert!(project("dev", "live").is_empty());
}

#[test]
fn a_file_that_does_not_read_is_one_finding() {
    let dir = tempfile::tempdir().unwrap();
    put(dir.path(), "otter/docs/product.toml", "name = \"Otter\"\n");
    assert_eq!(rules(dir.path()), ["ISO-007"]);
}

#[test]
fn records_in_docs_agree_with_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "otter/docs/product.toml", PRODUCT);
    let api = "host = \"api.otter.jimhillr.com\"\nsite = \"otter.jimhillr.com\"\n";
    put(root, "otter/docs/api.toml", api);
    let public = "[[listing]]\nname = \"Otter\"\nurl = \"https://otter.jimhillr.com/\"\n\n\
                  [[listing]]\nname = \"Another\"\nurl = \"https://another.example\"\n";
    put(root, "otter/docs/public.toml", public);
    track(root);
    assert!(rules(root).is_empty());
    let moved = PRODUCT.replace("otter.jimhillr.com", "otter.example");
    put(root, "otter/docs/product.toml", &moved);
    assert_eq!(rules(root), ["ISO-007", "ISO-007", "ISO-007"]);
}

#[test]
fn a_new_line_warns_and_a_removed_one_lowers_the_baseline() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "otter/docs/product.toml", PRODUCT);
    put(
        root,
        "otter/a.js",
        "'otter.jimhillr.com'\n'otter.jimhillr.com'\n",
    );
    track(root);
    assert_eq!(rules(root), ["ISO-008"]);
    assert_eq!(update(root, "otter").unwrap(), 2);
    assert!(rules(root).is_empty());

    put(root, "otter/a.js", "'otter.jimhillr.com'\n");
    assert_eq!(rules(root), ["ISO-009"]);
    assert_eq!(update(root, "otter").unwrap(), 1);

    put(
        root,
        "otter/a.js",
        "'otter.jimhillr.com'\n'otter.jimhillr.com'\n",
    );
    assert_eq!(update(root, "otter").unwrap(), 1);
    assert_eq!(rules(root), ["ISO-008"]);

    put(root, "otter/a.js", "'/'\n");
    assert_eq!(update(root, "otter").unwrap(), 0);
    assert!(rules(root).is_empty());
    assert!(!root.join("otter/docs/identity-baseline.toml").exists());
}
