//! Reads `bogan/listings/` and checks every file in it: one folder per
//! seller holding its `seller.toml`, one TOML file per listing and the
//! photos those listings name, and nothing else (BOGN-007).

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::rules::{Problem, check_listing, check_seller};
use crate::schema::{Listing, Seller, parse_listing, parse_seller};
use crate::summary::Summary;

/// The photo types a listing may name.
const PHOTO_EXTENSIONS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

/// One problem in one file of the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The file or folder, relative to the listings folder.
    pub path: PathBuf,
    pub problem: FindingKind,
}

/// What is wrong with a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindingKind {
    /// It breaks a listing or seller rule.
    Rule(Problem),
    /// It isn't TOML of the listing's or seller's shape.
    Parse(String),
    /// BOGN-007: a file that is neither a listing, the seller file nor a
    /// photo a listing names, such as a proof file.
    Stray,
    /// A seller folder without `seller.toml`.
    NoSellerFile,
    /// A listing whose `id` or `seller` doesn't match its file or folder.
    Misplaced {
        field: &'static str,
        expected: String,
    },
    /// A photo a listing names that isn't in its folder, or isn't a photo.
    MissingPhoto(String),
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.path.display())?;
        match &self.problem {
            FindingKind::Rule(problem) => write!(f, "{problem}"),
            FindingKind::Parse(error) => write!(f, "{error}"),
            FindingKind::Stray => f.write_str(
                "BOGN-007: only listing TOML, seller.toml and the photos a listing names belong here; proof is described in the hop, never committed",
            ),
            FindingKind::NoSellerFile => f.write_str("the seller folder has no seller.toml"),
            FindingKind::Misplaced { field, expected } => {
                write!(f, "`{field}` must be {expected:?}, from the file's place")
            }
            FindingKind::MissingPhoto(photo) => write!(
                f,
                "photo {photo:?} must be a .jpg, .jpeg, .png or .webp file in this folder"
            ),
        }
    }
}

/// Every seller and listing that parsed, and every problem found.
#[derive(Debug, Default)]
pub struct Catalog {
    pub sellers: Vec<Seller>,
    pub listings: Vec<Listing>,
    pub findings: Vec<Finding>,
}

impl Catalog {
    /// The transparency summary of each listing, by id.
    pub fn summaries(&self) -> impl Iterator<Item = (&str, Summary)> {
        self.listings
            .iter()
            .map(|listing| (listing.id.as_str(), Summary::of(listing)))
    }
}

/// Reads and checks every file under `root` (`bogan/listings/`).
///
/// # Errors
///
/// When a folder or file can't be read. Problems in the files themselves
/// are [`Catalog::findings`], not errors.
pub fn load(root: &Path) -> io::Result<Catalog> {
    let mut catalog = Catalog::default();
    for entry in sorted_entries(root)? {
        let name = PathBuf::from(entry.file_name());
        if entry.file_type()?.is_dir() {
            load_seller(&entry.path(), &name, &mut catalog)?;
        } else if name != Path::new("README.md") {
            catalog.findings.push(Finding {
                path: name,
                problem: FindingKind::Stray,
            });
        }
    }
    Ok(catalog)
}

fn load_seller(folder: &Path, seller_id: &Path, catalog: &mut Catalog) -> io::Result<()> {
    let mut photos = BTreeSet::new();
    let mut other = Vec::new();
    let mut found_seller = false;
    for entry in sorted_entries(folder)? {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = seller_id.join(&name);
        let report = |catalog: &mut Catalog, problem| {
            catalog.findings.push(Finding {
                path: path.clone(),
                problem,
            });
        };
        if entry.file_type()?.is_dir() {
            report(catalog, FindingKind::Stray);
        } else if name == "seller.toml" {
            found_seller = true;
            match parse_seller(&fs::read_to_string(entry.path())?) {
                Ok(seller) => {
                    expect_field(&path, "id", &seller.id, seller_id, catalog);
                    report_rules(&path, check_seller(&seller), catalog);
                    catalog.sellers.push(seller);
                }
                Err(error) => report(catalog, FindingKind::Parse(error.to_string())),
            }
        } else if let Some(stem) = name.strip_suffix(".toml") {
            match parse_listing(&fs::read_to_string(entry.path())?) {
                Ok(listing) => {
                    expect_field(&path, "id", &listing.id, Path::new(stem), catalog);
                    expect_field(&path, "seller", &listing.seller, seller_id, catalog);
                    report_rules(&path, check_listing(&listing), catalog);
                    photos.extend(
                        listing
                            .photos
                            .iter()
                            .cloned()
                            .map(|photo| (photo, path.clone())),
                    );
                    catalog.listings.push(listing);
                }
                Err(error) => report(catalog, FindingKind::Parse(error.to_string())),
            }
        } else {
            other.push(name);
        }
    }
    if !found_seller {
        catalog.findings.push(Finding {
            path: seller_id.to_path_buf(),
            problem: FindingKind::NoSellerFile,
        });
    }
    check_photos(seller_id, &photos, &other, catalog);
    Ok(())
}

/// BOGN-007: every other file is a photo some listing names, and every
/// photo a listing names is here.
fn check_photos(
    seller_id: &Path,
    named: &BTreeSet<(String, PathBuf)>,
    files: &[String],
    catalog: &mut Catalog,
) {
    let is_photo = |name: &str| {
        Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| PHOTO_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
    };
    for file in files {
        if !(is_photo(file) && named.iter().any(|(photo, _)| photo == file)) {
            catalog.findings.push(Finding {
                path: seller_id.join(file),
                problem: FindingKind::Stray,
            });
        }
    }
    for (photo, listing) in named {
        if !(is_photo(photo) && files.contains(photo)) {
            catalog.findings.push(Finding {
                path: listing.clone(),
                problem: FindingKind::MissingPhoto(photo.clone()),
            });
        }
    }
}

fn expect_field(
    path: &Path,
    field: &'static str,
    value: &str,
    expected: &Path,
    catalog: &mut Catalog,
) {
    let expected = expected.to_string_lossy();
    if value != expected {
        catalog.findings.push(Finding {
            path: path.to_path_buf(),
            problem: FindingKind::Misplaced {
                field,
                expected: expected.into_owned(),
            },
        });
    }
}

fn report_rules(path: &Path, problems: Vec<Problem>, catalog: &mut Catalog) {
    catalog
        .findings
        .extend(problems.into_iter().map(|problem| Finding {
            path: path.to_path_buf(),
            problem: FindingKind::Rule(problem),
        }));
}

fn sorted_entries(folder: &Path) -> io::Result<Vec<fs::DirEntry>> {
    let mut entries = fs::read_dir(folder)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    Ok(entries)
}
