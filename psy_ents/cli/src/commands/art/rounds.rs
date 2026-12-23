//! Every round of one flow's batches, read back together. A failed item
//! goes into a new batch folder beside the first (`<date>-<book>-<flow>-2`),
//! so an item's tries can sit in several folders; the check and stitch
//! steps see them as one.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use super::batch::BATCH_FILE;
use super::files::{read_text, tries};
use crate::batch::{BatchFile, BatchItem, dir_name};
use crate::seat::Flow;

/// One batch folder.
#[derive(Debug)]
pub struct Round {
    pub dir: PathBuf,
    pub file: BatchFile,
}

impl Round {
    /// The item's folder, the one with its upload, references and prompt.
    pub fn folder(&self, item: &BatchItem) -> PathBuf {
        self.dir.join(&item.folder)
    }

    fn item(&self, id: &str) -> Option<&BatchItem> {
        self.file.items.iter().find(|i| i.id == id)
    }
}

/// A flow's rounds, first to last; never empty.
#[derive(Debug)]
pub struct Rounds {
    pub all: Vec<Round>,
}

fn read(dir: &Path) -> Result<BatchFile> {
    let path = dir.join(BATCH_FILE);
    toml::from_str(&read_text(&path)?).with_context(|| format!("reading {}", path.display()))
}

impl Rounds {
    /// Open the rounds that `dir`, any one of them, belongs to.
    ///
    /// # Errors
    ///
    /// When a batch can't be read.
    pub fn open(dir: &Path) -> Result<Self> {
        let file = read(dir)?;
        let beside = dir.parent().unwrap_or_else(|| Path::new(""));
        let mut all = Vec::new();
        for round in 1.. {
            let at = beside.join(dir_name(&file.date, &file.book, file.flow, round));
            if !at.join(BATCH_FILE).exists() {
                break;
            }
            all.push(Round {
                file: read(&at)?,
                dir: at,
            });
        }
        if all.is_empty() {
            // A renamed folder stands alone.
            all.push(Round {
                dir: dir.to_owned(),
                file,
            });
        }
        Ok(Self { all })
    }

    /// Open them and check the flow is the one wanted.
    ///
    /// # Errors
    ///
    /// When a batch can't be read or is of another flow.
    pub fn open_flow(dir: &Path, flow: Flow) -> Result<Self> {
        let rounds = Self::open(dir)?;
        let got = rounds.first().file.flow;
        if got != flow {
            bail!("{} is a {got} batch, not a {flow} batch", dir.display());
        }
        Ok(rounds)
    }

    pub fn first(&self) -> &Round {
        &self.all[0]
    }

    pub fn last(&self) -> &Round {
        &self.all[self.all.len() - 1]
    }

    /// The folder the check step writes for these rounds, beside them.
    pub fn check_dir(&self) -> PathBuf {
        let Round { dir, file } = self.first();
        let name = dir_name(&file.date, &file.book, file.flow, 1);
        dir.with_file_name(format!("{name}-check"))
    }

    /// Every item's id, in the order they first came up.
    pub fn ids(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for item in self.all.iter().flat_map(|r| &r.file.items) {
            if !out.contains(&item.id) {
                out.push(item.id.clone());
            }
        }
        out
    }

    /// The rounds an item was in, with its entry, first to last.
    pub fn of(&self, id: &str) -> Vec<(&Round, &BatchItem)> {
        self.all
            .iter()
            .filter_map(|r| r.item(id).map(|i| (r, i)))
            .collect()
    }

    /// Every try at an item: its number, its picture and its round.
    ///
    /// # Errors
    ///
    /// When a results folder can't be listed.
    pub fn tries(&self, id: &str) -> Result<Vec<(u32, PathBuf, &Round, &BatchItem)>> {
        let mut out = Vec::new();
        for (round, item) in self.of(id) {
            for (n, path) in tries(&round.dir.join("results").join(id))? {
                out.push((n, path, round, item));
            }
        }
        out.sort_by_key(|(n, ..)| *n);
        Ok(out)
    }
}

/// The number for the next round of a flow in `batches`, from 1.
pub fn next_round(batches: &Path, date: &str, book: &str, flow: Flow) -> u32 {
    let mut round = 1;
    while batches
        .join(dir_name(date, book, flow, round))
        .join(BATCH_FILE)
        .exists()
    {
        round += 1;
    }
    round
}
