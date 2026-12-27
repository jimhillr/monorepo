//! `psy-ents art together`: put several books' batches into one upload
//! with one prompt, so Jim runs many books in one Flow session (Jim,
//! 2026-12-24). Each book keeps its own batch, and its pictures come back
//! to it by the `book-NN-` in their names.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use clap::Args;
use image::{DynamicImage, RgbaImage};

use super::batch::{BATCH_FILE, PROMPT_FOR_ALL, TOGETHER, jpeg, together_path};
use super::files::{read_bytes, read_picture, read_text, write};
use crate::batch::{BatchFile, BatchItem, book_prefix, everyone, prompt_for_all, sheet_name};
use crate::key::{KEY, key};
use crate::scaffold::render::Renderer;

/// Pictures on one key: few enough that each stays easy to tell apart.
const ON_A_KEY: usize = 16;
/// How big a picture needs to be to go on a key.
const SMALL: (u32, u32) = (660, 372);

#[derive(Debug, Args)]
pub struct Together {
    /// A batch folder `psy-ents art batch` made. Repeat it, once per book,
    /// all from the same flow.
    #[arg(long, required = true)]
    batch: Vec<PathBuf>,
    /// The folder the one upload and its prompt go in.
    #[arg(long)]
    out: PathBuf,
}

impl Together {
    /// Write the joined upload, its keys and its one prompt.
    ///
    /// # Errors
    ///
    /// When the batches are from different flows or the same book, have no
    /// part in one prompt, or a file can't be read or written.
    pub fn run(self) -> Result<()> {
        if self.out.join(TOGETHER).exists() {
            bail!("{} already holds an upload", self.out.display());
        }
        let mut batches: BTreeMap<String, (&PathBuf, BatchFile)> = BTreeMap::new();
        for dir in &self.batch {
            let batch: BatchFile = toml::from_str(&read_text(&dir.join(BATCH_FILE))?)
                .with_context(|| format!("reading {}", dir.join(BATCH_FILE).display()))?;
            let prefix = book_prefix(&batch.book);
            if let Some((_, other)) = batches.values().next()
                && other.flow != batch.flow
            {
                bail!("{} is not a {} batch", dir.display(), other.flow);
            }
            if batches.insert(prefix, (dir, batch)).is_some() {
                bail!("{} is a second batch for its book", dir.display());
            }
        }

        let mut named = Vec::new();
        let mut items: Vec<BatchItem> = Vec::new();
        let sheets = self.sheets(&batches, &mut named)?;
        for (prefix, (dir, batch)) in &batches {
            for item in &batch.items {
                let mut item = item.clone();
                if !item.upload {
                    bail!("{} in {} has no drawing", item.id, dir.display());
                }
                let from = together_path(dir, &item.id);
                item.id = format!("{prefix}{}", item.id);
                self.add(&item.id, &read_bytes(&from)?, &mut named)?;
                for who in item.part.iter_mut().flat_map(|p| &mut p.characters) {
                    if let Some(name) = sheets.get(&(prefix.clone(), who.clone())) {
                        who.clone_from(name);
                    }
                }
                items.push(item);
            }
        }

        let keys = named.len().div_ceil(ON_A_KEY);
        let Some(all) = prompt_for_all(&items, keys) else {
            bail!("these batches can't go in one prompt; run them book by book");
        };
        write(&self.out.join(PROMPT_FOR_ALL), all.as_bytes())?;
        let renderer = Renderer::new(None);
        for (i, some) in named.chunks(ON_A_KEY).enumerate() {
            let name = if keys == 1 {
                KEY.to_owned()
            } else {
                format!("{KEY}-{}", i + 1)
            };
            let picture = key(some, &renderer)?;
            write(&together_path(&self.out, &name), &jpeg(&picture)?)?;
        }
        println!(
            "{} images to make from {} books: zip {} for Jim, with the words in {}",
            items.len(),
            batches.len(),
            self.out.join(TOGETHER).display(),
            self.out.join(PROMPT_FOR_ALL).display()
        );
        Ok(())
    }

    /// Copy every character sheet in once, and say what each book's
    /// character is called now. A character whose sheet differs between
    /// books (two books' Dads) gets the book in the name.
    fn sheets(
        &self,
        batches: &BTreeMap<String, (&PathBuf, BatchFile)>,
        named: &mut Vec<(String, RgbaImage)>,
    ) -> Result<BTreeMap<(String, String), String>> {
        let mut found: BTreeMap<String, Vec<(&String, Vec<u8>)>> = BTreeMap::new();
        for (prefix, (dir, batch)) in batches {
            for who in everyone(&batch.items) {
                let bytes = read_bytes(&together_path(dir, &sheet_name(&who)))?;
                found.entry(who).or_default().push((prefix, bytes));
            }
        }
        let mut out = BTreeMap::new();
        for (who, sheets) in found {
            let same = sheets.windows(2).all(|w| w[0].1 == w[1].1);
            for (i, (prefix, bytes)) in sheets.iter().enumerate() {
                let name = if same {
                    who.clone()
                } else {
                    format!("{prefix}{who}")
                };
                if i == 0 || !same {
                    self.add(&sheet_name(&name), bytes, named)?;
                }
                out.insert(((*prefix).clone(), who.clone()), name);
            }
        }
        Ok(out)
    }

    /// Put one picture in the upload, and a small one by for its key.
    fn add(&self, name: &str, bytes: &[u8], named: &mut Vec<(String, RgbaImage)>) -> Result<()> {
        let path = together_path(&self.out, name);
        write(&path, bytes)?;
        let small = DynamicImage::ImageRgba8(read_picture(&path)?)
            .thumbnail(SMALL.0, SMALL.1)
            .to_rgba8();
        named.push((name.to_owned(), small));
        Ok(())
    }
}
