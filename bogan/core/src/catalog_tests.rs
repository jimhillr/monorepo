//! Tests for [`super`], against seller folders written to a temporary
//! directory.

use std::fs;
use std::path::PathBuf;

use super::*;

const SELLER: &str = r#"
id = "ridge"
name = "Ridge Woodshop"
town = "Bloomington, Indiana, US"
consent_on = "2026-12-01"
"#;

const LISTING: &str = r#"
id = "oak-board"
seller = "ridge"
title = "Oak board"
buy_url = "https://ridge.example/oak"
photos = ["oak.jpg"]

[[hop]]
stage = "making"
what = "Cut and shaped"
who = "Sam Ridge"
where = "Bloomington, Indiana, US"
evidence = "declared"

[[hop]]
stage = "selling"
what = "Sold from the workshop site"
who = "Sam Ridge"
where = "Bloomington, Indiana, US"
evidence = "declared"
"#;

/// A fresh `listings/` folder with one good seller and listing.
fn catalog(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bogan-catalog-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let seller = root.join("ridge");
    fs::create_dir_all(&seller).unwrap_or_else(|e| panic!("{e}"));
    for (file, text) in [
        ("seller.toml", SELLER),
        ("oak-board.toml", LISTING),
        ("oak.jpg", "jpeg"),
    ] {
        fs::write(seller.join(file), text).unwrap_or_else(|e| panic!("{e}"));
    }
    root
}

fn rules(result: Result<Vec<SellerListings>, Vec<FileProblem>>) -> Vec<(String, &'static str)> {
    result
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|p| (p.file, p.problem.rule))
        .collect()
}

#[test]
fn good_catalog_loads() {
    let root = catalog("good");
    let sellers = load(&root).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(sellers.len(), 1);
    assert_eq!(sellers[0].listings.len(), 1);
}

#[test]
fn bogn_007_proof_file_in_a_listing_folder_fails() {
    let root = catalog("proof");
    fs::write(root.join("ridge/invoice.pdf"), "proof").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        rules(load(&root)),
        vec![("ridge/invoice.pdf".to_string(), "BOGN-007")]
    );
}

#[test]
fn bogn_007_named_photo_must_exist() {
    let root = catalog("photo");
    fs::remove_file(root.join("ridge/oak.jpg")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        rules(load(&root)),
        vec![("ridge/oak-board.toml".to_string(), "BOGN-007")]
    );
}

#[test]
fn bogn_007_stray_file_at_the_top_fails_but_readme_is_allowed() {
    let root = catalog("top");
    fs::write(root.join("README.md"), "# Listings").unwrap_or_else(|e| panic!("{e}"));
    assert!(load(&root).is_ok());
    fs::write(root.join("certificate.png"), "proof").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        rules(load(&root)),
        vec![("certificate.png".to_string(), "BOGN-007")]
    );
}

#[test]
fn bogn_007_subfolder_in_a_seller_folder_fails() {
    let root = catalog("subfolder");
    fs::create_dir_all(root.join("ridge/proof")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        rules(load(&root)),
        vec![("ridge/proof".to_string(), "BOGN-007")]
    );
}

#[test]
fn listing_names_must_match_its_file_and_folder() {
    let root = catalog("names");
    fs::rename(
        root.join("ridge/oak-board.toml"),
        root.join("ridge/walnut.toml"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        rules(load(&root)),
        vec![("ridge/walnut.toml".to_string(), "BOGN-001")]
    );
}

#[test]
fn seller_folder_needs_a_seller_file() {
    let root = catalog("noseller");
    fs::remove_file(root.join("ridge/seller.toml")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        rules(load(&root)),
        vec![("ridge/seller.toml".to_string(), "BOGN-007")]
    );
}

#[test]
fn broken_listing_reports_its_rule_and_file() {
    let root = catalog("broken");
    let text = LISTING.replace("stage = \"selling\"", "stage = \"packing\"");
    fs::write(root.join("ridge/oak-board.toml"), text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        rules(load(&root)),
        vec![("ridge/oak-board.toml".to_string(), "BOGN-002")]
    );
}
