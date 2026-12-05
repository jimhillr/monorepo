//! Reading a listings folder: the file rules (BOGN-007) and the checks that
//! tie a file to its place.

#![expect(
    clippy::expect_used,
    reason = "a test fails loudly when its setup does"
)]

use std::fs;
use std::path::{Path, PathBuf};

use bogan_core::{FindingKind, Problem, load};

const SELLER: &str = r#"
id = "example-ridge-woodshop"
name = "Ridge Woodshop"
where = "Bloomington, Indiana, US"
example = true
"#;

/// The brief's sample listing, as a file.
const LISTING: &str = r#"
id = "example-oak-cutting-board"
seller = "example-ridge-woodshop"
title = "White oak cutting board"
example = true
price = { amount = 85_00, currency = "USD" }
buy_url = "https://ridgewoodshop.example/boards/oak"
photos = ["oak-board-1.jpg"]

[[hop]]
stage = "material"
what = "Kiln-dried white oak boards"
who = "Hollow Creek Sawmill"
where = "Brown County, Indiana, US"
evidence = "documented"
proof = "Mill invoice, October 2026"
checked = { by = "jim", on = "2026-12-02" }

[[hop]]
stage = "making"
what = "Cut, glued, planed and shaped"
who = "Ridge Woodshop (Sam Ridge)"
where = "Bloomington, Indiana, US"
evidence = "verified"
verified = { by = "jim", on = "2026-12-03", note = "Video call of the workshop" }

[[hop]]
stage = "shipping"
what = "Shipped by the maker"
who = "USPS"
where = "Bloomington, Indiana, US"
evidence = "declared"
"#;

fn catalog(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    for (path, text) in files {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().expect("has a folder")).expect("folder");
        fs::write(path, text).expect("file");
    }
    dir
}

fn kinds(dir: &Path) -> Vec<(PathBuf, FindingKind)> {
    load(dir)
        .expect("readable")
        .findings
        .into_iter()
        .map(|finding| (finding.path, finding.problem))
        .collect()
}

const SELLER_FILE: &str = "example-ridge-woodshop/seller.toml";
const LISTING_FILE: &str = "example-ridge-woodshop/example-oak-cutting-board.toml";
const PHOTO_FILE: &str = "example-ridge-woodshop/oak-board-1.jpg";

#[test]
fn a_good_seller_folder_has_no_findings() {
    let dir = catalog(&[
        (SELLER_FILE, SELLER),
        (LISTING_FILE, LISTING),
        (PHOTO_FILE, "jpeg"),
    ]);
    let catalog = load(dir.path()).expect("readable");
    assert_eq!(catalog.findings, vec![]);
    assert_eq!(catalog.listings.len(), 1);
    let (_, summary) = catalog.summaries().next().expect("one listing");
    assert_eq!(
        summary.to_string(),
        "2 of 3 hops documented or verified, 0 unknown; making hop verified"
    );
}

#[test]
fn bogn_007_listing_folders_hold_no_proof_files() {
    let dir = catalog(&[
        (SELLER_FILE, SELLER),
        (LISTING_FILE, LISTING),
        (PHOTO_FILE, "jpeg"),
        ("example-ridge-woodshop/mill-invoice.pdf", "%PDF"),
        (
            "example-ridge-woodshop/certificate.jpg",
            "a photo of a certificate no listing names",
        ),
        ("example-ridge-woodshop/proof/invoice.txt", "invoice"),
        ("notes.txt", "loose file"),
    ]);
    let mut stray: Vec<PathBuf> = kinds(dir.path())
        .into_iter()
        .filter(|(_, kind)| *kind == FindingKind::Stray)
        .map(|(path, _)| path)
        .collect();
    stray.sort();
    assert_eq!(
        stray,
        [
            "example-ridge-woodshop/certificate.jpg",
            "example-ridge-woodshop/mill-invoice.pdf",
            "example-ridge-woodshop/proof",
            "notes.txt",
        ]
        .map(PathBuf::from)
    );
}

#[test]
fn a_named_photo_must_be_there() {
    let dir = catalog(&[(SELLER_FILE, SELLER), (LISTING_FILE, LISTING)]);
    assert_eq!(
        kinds(dir.path()),
        vec![(
            PathBuf::from(LISTING_FILE),
            FindingKind::MissingPhoto("oak-board-1.jpg".to_owned())
        )]
    );
}

#[test]
fn a_listing_sits_in_its_sellers_folder_under_its_id() {
    let dir = catalog(&[
        ("example-ridge-woodshop/seller.toml", SELLER),
        ("example-ridge-woodshop/example-walnut-board.toml", LISTING),
        (PHOTO_FILE, "jpeg"),
    ]);
    assert_eq!(
        kinds(dir.path()),
        vec![(
            PathBuf::from("example-ridge-woodshop/example-walnut-board.toml"),
            FindingKind::Misplaced {
                field: "id",
                expected: "example-walnut-board".to_owned()
            }
        )]
    );
}

#[test]
fn a_seller_folder_needs_its_seller_file() {
    let dir = catalog(&[(LISTING_FILE, LISTING), (PHOTO_FILE, "jpeg")]);
    assert_eq!(
        kinds(dir.path()),
        vec![(
            PathBuf::from("example-ridge-woodshop"),
            FindingKind::NoSellerFile
        )]
    );
}

#[test]
fn rule_problems_and_parse_errors_name_their_file() {
    let broken = LISTING.replace("stage = \"shipping\"", "stage = \"packing\"");
    let dir = catalog(&[
        (SELLER_FILE, SELLER),
        (LISTING_FILE, &broken),
        (PHOTO_FILE, "jpeg"),
        (
            "example-ridge-woodshop/example-typo.toml",
            "id = \"example-typo\"\nprise = 1\n",
        ),
    ]);
    let found = kinds(dir.path());
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        matches!(&found[1], (path, FindingKind::Parse(_)) if path.ends_with("example-typo.toml"))
    );
    assert_eq!(
        found[0],
        (
            PathBuf::from(LISTING_FILE),
            FindingKind::Rule(Problem::ChainStopsEarly {
                last: bogan_core::Stage::Packing
            })
        )
    );
}
