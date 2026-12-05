//! Read and check every listing in the `listings/` folder: one folder per
//! seller with its `seller.toml`, one `<id>.toml` per listing, and the
//! photos the listings name, nothing else (BOGN-007).

use std::fs;
use std::path::Path;

use crate::listing::{Listing, Seller};
use crate::rules::{Problem, check_listing, check_seller};

/// A seller and their listings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellerListings {
    pub seller: Seller,
    pub listings: Vec<Listing>,
}

/// A problem in one file of the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileProblem {
    /// The path, relative to the `listings/` folder.
    pub file: String,
    pub problem: Problem,
}

impl std::fmt::Display for FileProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.file, self.problem)
    }
}

/// The only file allowed at the top of `listings/`, beside the seller
/// folders.
const ROOT_README: &str = "README.md";

/// The file in each seller folder that describes the seller.
const SELLER_FILE: &str = "seller.toml";

/// Sorted entries of a folder.
fn entries(dir: &Path) -> std::io::Result<Vec<fs::DirEntry>> {
    let mut entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    Ok(entries)
}

/// Read and check every seller folder under `root`.
///
/// # Errors
///
/// Every problem found, in every file, so one CI run lists them all; or a
/// single problem when a folder can't be read.
pub fn load(root: &Path) -> Result<Vec<SellerListings>, Vec<FileProblem>> {
    let mut sellers = Vec::new();
    let mut problems = Vec::new();
    let top = entries(root).map_err(|e| vec![io_problem(".", &e)])?;
    for entry in top {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            if let Some(seller) = load_seller(&entry.path(), &name, &mut problems) {
                sellers.push(seller);
            }
        } else if name != ROOT_README {
            problems.push(stray(&name));
        }
    }
    if problems.is_empty() {
        Ok(sellers)
    } else {
        Err(problems)
    }
}

fn io_problem(file: &str, error: &std::io::Error) -> FileProblem {
    FileProblem {
        file: file.to_string(),
        problem: Problem::new("BOGN-007", format!("can't be read: {error}")),
    }
}

fn stray(file: &str) -> FileProblem {
    FileProblem {
        file: file.to_string(),
        problem: Problem::new(
            "BOGN-007",
            "only listing and seller TOML files and the photos a listing names may be here; \
             never commit proof files",
        ),
    }
}

fn read<T>(
    path: &Path,
    file: &str,
    parse: fn(&str) -> Result<T, String>,
    problems: &mut Vec<FileProblem>,
) -> Option<T> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            problems.push(io_problem(file, &e));
            return None;
        }
    };
    parse(&text)
        .map_err(|message| {
            problems.push(FileProblem {
                file: file.to_string(),
                problem: Problem::new("schema", message),
            });
        })
        .ok()
}

fn push_all(file: &str, found: Vec<Problem>, problems: &mut Vec<FileProblem>) {
    problems.extend(found.into_iter().map(|problem| FileProblem {
        file: file.to_string(),
        problem,
    }));
}

/// Read and check one seller folder.
fn load_seller(
    dir: &Path,
    folder: &str,
    problems: &mut Vec<FileProblem>,
) -> Option<SellerListings> {
    let seller_file = format!("{folder}/{SELLER_FILE}");
    let seller = read(
        &dir.join(SELLER_FILE),
        &seller_file,
        Seller::from_toml,
        problems,
    );
    if let Some(seller) = &seller {
        push_all(&seller_file, check_seller(seller), problems);
        if seller.id != folder {
            push_all(
                &seller_file,
                vec![Problem::new(
                    "BOGN-011",
                    format!("id must be the folder name, \"{folder}\""),
                )],
                problems,
            );
        }
    }

    let files = match entries(dir) {
        Ok(files) => files,
        Err(e) => {
            problems.push(io_problem(folder, &e));
            return None;
        }
    };
    let mut listings = Vec::new();
    let mut others = Vec::new();
    for entry in files {
        let name = entry.file_name().to_string_lossy().into_owned();
        let file = format!("{folder}/{name}");
        match name.strip_suffix(".toml") {
            Some(_) if name == SELLER_FILE => {}
            Some(stem) if entry.path().is_file() => {
                if let Some(listing) = read(&entry.path(), &file, Listing::from_toml, problems) {
                    push_all(&file, check_listing(&listing), problems);
                    push_all(&file, names_match(&listing, folder, stem), problems);
                    listings.push(listing);
                }
            }
            _ => others.push(name),
        }
    }
    for name in others {
        if !listings.iter().any(|l| l.photos.contains(&name)) {
            problems.push(stray(&format!("{folder}/{name}")));
        }
    }
    for listing in &listings {
        for photo in &listing.photos {
            if !dir.join(photo).is_file() || photo.contains('/') {
                push_all(
                    &format!("{folder}/{}.toml", listing.id),
                    vec![Problem::new(
                        "BOGN-007",
                        format!("photo \"{photo}\" must be a file next to the listing"),
                    )],
                    problems,
                );
            }
        }
    }
    seller.map(|seller| SellerListings { seller, listings })
}

/// A listing's `id` is its file name and its `seller` is its folder.
fn names_match(listing: &Listing, folder: &str, stem: &str) -> Vec<Problem> {
    let mut found = Vec::new();
    if listing.id != stem {
        found.push(Problem::new(
            "BOGN-001",
            format!("id must be the file name, \"{stem}\""),
        ));
    }
    if listing.seller != folder {
        found.push(Problem::new(
            "BOGN-001",
            format!("seller must be the folder name, \"{folder}\""),
        ));
    }
    found
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
