//! Checks the enums against the repo files that use the same ids, so the
//! code, the generated page, `standards/reviewers.toml` and each project's
//! `docs/project.toml` can't drift.

use std::collections::BTreeSet;
use std::path::PathBuf;

use jimhillr_model::{Concept, Plane, ReviewDomain, projects_from_files};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn concepts_page_is_current() {
    assert!(
        read(jimhillr_model::CONCEPTS_PATH) == jimhillr_model::concepts_page(),
        "{} is stale: run `cargo run -p jimhillr_model -- concepts --write`",
        jimhillr_model::CONCEPTS_PATH
    );
}

#[test]
fn project_planes_match_the_plane_enum() {
    let mut files = vec![];
    for e in std::fs::read_dir(root()).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if let Ok(text) = std::fs::read_to_string(e.path().join("docs/project.toml")) {
            files.push((name, text));
        }
    }
    let projects =
        projects_from_files(files.iter().map(|(n, t)| (n.as_str(), t.as_str()))).unwrap();
    let used: BTreeSet<Plane> = projects.iter().map(|p| p.plane).collect();
    let all: BTreeSet<Plane> = Plane::all().iter().copied().collect();
    assert_eq!(used, all, "every plane should have projects");
}

#[test]
fn reviewers_toml_review_domains_match_the_enum() {
    let file: toml::Table = read("standards/reviewers.toml").parse().unwrap();
    let domains = file["domains"].as_table().unwrap();
    for key in domains.keys() {
        assert!(
            ReviewDomain::parse(key).is_ok(),
            "standards/reviewers.toml has [domains.{key}], which ReviewDomain lacks"
        );
    }
    let roles: BTreeSet<String> = file["grants"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|g| g.get("role")?.as_str().map(str::to_owned))
        .collect();
    let expected: BTreeSet<String> = ReviewDomain::all().iter().map(|r| r.role()).collect();
    assert_eq!(
        roles, expected,
        "grant roles in standards/reviewers.toml should be one per ReviewDomain"
    );
}

#[test]
fn every_decision_record_has_a_valid_id() {
    let mut seen = 0;
    for project in std::fs::read_dir(root()).unwrap().flatten() {
        let dir = project.path().join("docs/decisions");
        let Ok(files) = std::fs::read_dir(&dir) else {
            continue;
        };
        for file in files.flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            let is_md = std::path::Path::new(&name)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"));
            if name == "README.md" || !is_md {
                continue;
            }
            let path = format!(
                "{}/docs/decisions/{name}",
                project.file_name().to_string_lossy()
            );
            jimhillr_model::DecisionId::from_path(&path).unwrap_or_else(|e| panic!("{e}"));
            seen += 1;
        }
    }
    assert!(seen > 0, "found no decision records");
}

#[test]
fn every_product_file_reads() {
    let mut seen = 0;
    for project in std::fs::read_dir(root()).unwrap().flatten() {
        let path = project.path().join(jimhillr_model::PRODUCT_FILE);
        if let Ok(text) = std::fs::read_to_string(&path) {
            jimhillr_model::Product::parse(&text)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            seen += 1;
        }
    }
    assert!(seen > 0, "found no docs/product.toml");
}
