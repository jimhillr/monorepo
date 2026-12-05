//! BOGN-007: the listings folder holds only listing and seller files and the
//! photos a listing names, so proof never enters the repo.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use bogan_core::check_listings;
use common::rules;

const SELLER: &str = r#"
id = "ridge-woodshop"
name = "Ridge Woodshop"
where = "Bloomington, Indiana, US"
consent_on = "2026-12-01"
"#;

/// A fresh `listings/` folder with one valid seller and listing.
fn listings(test: &str) -> PathBuf {
    let root = std::env::temp_dir()
        .join(format!("bogan-core-{}-{test}", std::process::id()))
        .join("listings");
    let _ = fs::remove_dir_all(&root);
    let seller = root.join("ridge-woodshop");
    write(&seller.join("seller.toml"), SELLER);
    write(&seller.join("oak-cutting-board.toml"), common::BOARD);
    write(&seller.join("oak-board-1.jpg"), "photo");
    root
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir {}: {e}", parent.display()));
    }
    fs::write(path, text).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

fn check(root: &Path) -> Vec<bogan_core::Problem> {
    check_listings(root).unwrap_or_else(|e| panic!("check {}: {e}", root.display()))
}

#[test]
fn bogn_007_a_clean_folder_passes() {
    assert_eq!(check(&listings("clean")), vec![]);
}

#[test]
fn bogn_007_a_proof_file_is_rejected() {
    let root = listings("proof");
    write(&root.join("ridge-woodshop/mill-invoice.pdf"), "invoice");
    assert_eq!(rules(&check(&root)), ["BOGN-007"]);
}

#[test]
fn bogn_007_a_photo_no_listing_names_is_rejected() {
    let root = listings("photo");
    write(
        &root.join("ridge-woodshop/certificate.jpg"),
        "a photo of a certificate",
    );
    assert_eq!(rules(&check(&root)), ["BOGN-007"]);
}

#[test]
fn bogn_007_nested_folders_and_loose_files_are_rejected() {
    let root = listings("nested");
    write(&root.join("ridge-woodshop/proof/invoice.txt"), "invoice");
    write(&root.join("notes.md"), "notes");
    assert_eq!(rules(&check(&root)), ["BOGN-007", "BOGN-007"]);
}

#[test]
fn a_seller_folder_needs_its_seller_file_with_consent() {
    let root = listings("seller");
    fs::remove_file(root.join("ridge-woodshop/seller.toml")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rules(&check(&root)), ["BOGN-011"]);
    write(
        &root.join("ridge-woodshop/seller.toml"),
        &SELLER.replace("2026-12-01", "soon"),
    );
    assert_eq!(rules(&check(&root)), ["BOGN-011"]);
}

#[test]
fn a_listing_belongs_to_its_folder() {
    let root = listings("ids");
    write(
        &root.join("ridge-woodshop/walnut-board.toml"),
        common::BOARD,
    );
    let problems = check(&root);
    assert_eq!(rules(&problems), ["BOGN-002"]);
    assert!(problems[0].message.contains("walnut-board"));
}

#[test]
fn a_broken_listing_file_names_itself() {
    let root = listings("broken");
    write(&root.join("ridge-woodshop/oak-cutting-board.toml"), "id = ");
    let problems = check(&root);
    assert!(problems.iter().any(|p| {
        p.message
            .starts_with("ridge-woodshop/oak-cutting-board.toml can't be read")
    }));
}
