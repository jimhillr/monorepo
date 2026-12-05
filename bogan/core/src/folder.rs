//! Checks the `listings/` folder as a whole: one folder per seller with its
//! `seller.toml`, its listing files and the photos they name, and nothing
//! else, so no proof file is ever committed (BOGN-007).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::rules::{Problem, check_listing};
use crate::schema::{parse_listing, parse_seller};

/// File extensions a listing photo may have.
const PHOTO_EXTENSIONS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

/// Checks every seller folder under `listings`. Empty when every file there
/// can be published.
///
/// # Errors
///
/// When a folder or file can't be read.
pub fn check_listings(listings: &Path) -> std::io::Result<Vec<Problem>> {
    let mut problems = Vec::new();
    for entry in sorted_entries(listings)? {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            problems.extend(check_seller_folder(&path, &name)?);
        } else {
            problems.push(stray(&name, "listings/ holds only one folder per seller"));
        }
    }
    Ok(problems)
}

/// Checks one seller's folder: `seller.toml`, listing files and their photos.
fn check_seller_folder(folder: &Path, seller: &str) -> std::io::Result<Vec<Problem>> {
    let mut problems = Vec::new();
    let mut photos_named = BTreeSet::new();
    let mut other_files = Vec::new();
    let mut has_seller_file = false;

    for entry in sorted_entries(folder)? {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let shown = format!("{seller}/{name}");
        if path.is_dir() {
            problems.push(stray(&shown, "a seller folder holds no folders"));
        } else if name == "seller.toml" {
            has_seller_file = true;
            problems.extend(check_seller_file(&path, seller)?);
        } else if let Some(id) = name.strip_suffix(".toml") {
            let (listing_problems, photos) = check_listing_file(&path, seller, id, &shown)?;
            problems.extend(listing_problems);
            photos_named.extend(photos);
        } else {
            other_files.push(name);
        }
    }

    if !has_seller_file {
        problems.push(Problem::new(
            "BOGN-011",
            format!("{seller}/ has no seller.toml"),
        ));
    }
    for name in other_files {
        if !is_photo(&name) || !photos_named.contains(&name) {
            problems.push(stray(
                &format!("{seller}/{name}"),
                "only listing and seller TOML files and the photos a listing names may be committed",
            ));
        }
    }
    Ok(problems)
}

fn check_seller_file(path: &Path, seller: &str) -> std::io::Result<Vec<Problem>> {
    let text = fs::read_to_string(path)?;
    Ok(match parse_seller(&text) {
        Err(error) => vec![unreadable(&format!("{seller}/seller.toml"), &error)],
        Ok(file) if file.id != seller => vec![Problem::new(
            "BOGN-011",
            format!(
                "{seller}/seller.toml has id \"{}\", not \"{seller}\"",
                file.id
            ),
        )],
        Ok(file) if !crate::rules::is_date(&file.consent_on) => vec![Problem::new(
            "BOGN-011",
            format!("{seller}/seller.toml needs `consent_on`, a YYYY-MM-DD date"),
        )],
        Ok(_) => Vec::new(),
    })
}

/// Checks one listing file and returns its problems and the photos it names.
fn check_listing_file(
    path: &Path,
    seller: &str,
    id: &str,
    shown: &str,
) -> std::io::Result<(Vec<Problem>, Vec<String>)> {
    let text = fs::read_to_string(path)?;
    let listing = match parse_listing(&text) {
        Ok(listing) => listing,
        Err(error) => return Ok((vec![unreadable(shown, &error)], Vec::new())),
    };
    let mut problems: Vec<Problem> = check_listing(&listing)
        .into_iter()
        .map(|p| Problem::new(p.rule, format!("{shown}: {}", p.message)))
        .collect();
    if listing.id != id || listing.seller != seller {
        problems.push(Problem::new(
            "BOGN-002",
            format!("{shown}: `id` must be \"{id}\" and `seller` \"{seller}\""),
        ));
    }
    Ok((problems, listing.photos))
}

fn sorted_entries(folder: &Path) -> std::io::Result<Vec<fs::DirEntry>> {
    let mut entries = fs::read_dir(folder)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    Ok(entries)
}

fn is_photo(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        PHOTO_EXTENSIONS
            .iter()
            .any(|allowed| ext.eq_ignore_ascii_case(allowed))
    })
}

fn stray(shown: &str, why: &str) -> Problem {
    Problem::new("BOGN-007", format!("{shown} may not be committed: {why}"))
}

fn unreadable(shown: &str, error: &toml::de::Error) -> Problem {
    Problem::new("BOGN-003", format!("{shown} can't be read: {error}"))
}
