//! `psy-ents art check`: the loop. Run the code checks on every new
//! picture of a flow, write the contact sheet and the review checklist,
//! take the verdicts an agent wrote, and with `--next` make the next batch
//! of only what failed or still needs a clean pass. Run it again after
//! each review; it always picks up where the run record stands.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;
use image::{GrayImage, ImageFormat, RgbaImage, imageops};

use super::batch::{Planned, hand_off, sheet_path};
use super::files::{read_bytes, read_picture, read_text, write, write_png};
use super::rounds::{Rounds, next_round};
use super::stitch::SEAMS;
use crate::batch::{Ask, BatchFile, dir_name, prompt, title_name};
use crate::check::{Checked, Finding, Limits, Settings, Subject, check};
use crate::contact::{Tile, labels, sheet};
use crate::ingest::side_by_side;
use crate::person_seat::UPLOAD;
use crate::record::{RunRecord, Verdict};
use crate::review::{
    Entry, ReviewFile, Sight, Standing, again, apply, checklist, fixes, page, standing,
};
use crate::scaffold::book::{self, Book};
use crate::scaffold::render::{Renderer, read_mask, rgba};
use crate::scaffold::{Manifest, PageEntry};
use crate::seat::Flow;

/// The verdict file inside the check folder.
pub const REVIEW_FILE: &str = "review.toml";
/// The review page inside the check folder.
pub const REVIEW_PAGE: &str = "review.md";
/// The contact sheet inside the check folder.
pub const CONTACT: &str = "contact-sheet.png";
/// The checked pictures on the paint canvas, inside the check folder.
pub const PAINT: &str = "paint";
/// Tries side by side for the items that go to Jim.
pub const FOR_JIM: &str = "for-jim";
/// Height of each picture on a side-by-side sheet for Jim.
const SHEET_HEIGHT: u32 = 540;

#[derive(Debug, Args)]
pub struct Check {
    /// The batch folder, ingested; any round of the flow will do, all of
    /// them are read.
    #[arg(long)]
    batch: PathBuf,
    /// The book's scaffold folder, the one holding `scaffold.toml`.
    #[arg(long)]
    scaffolds: PathBuf,
    /// Where run records go; the same folder the batch used.
    #[arg(long)]
    runs: PathBuf,
    /// The manuscript data, `books.json`, for the review checklist.
    #[arg(long)]
    books: Option<PathBuf>,
    /// The pipeline's settings, `psy_ents/v4/pipeline.toml`; the built-in
    /// limits when left out.
    #[arg(long)]
    settings: Option<PathBuf>,
    /// Make the next batch, once nothing is left to review.
    #[arg(long)]
    next: bool,
}

/// Everything one check run works with.
struct Job<'a> {
    rounds: Rounds,
    flow: Flow,
    manifest: Manifest,
    scaffolds: &'a Path,
    limits: Limits,
    book: Option<Book>,
    run: RunRecord,
    /// The check folder, beside the batches.
    dir: PathBuf,
    /// The batches' folder.
    batches: PathBuf,
}

impl Check {
    /// Check, review and, when asked, make the next batch.
    ///
    /// # Errors
    ///
    /// When an input is missing or unreadable, a verdict makes no sense, or
    /// a file can't be written.
    pub fn run(self) -> Result<()> {
        let mut job = self.open()?;
        let path = job.dir.join(REVIEW_FILE);
        if path.exists() {
            let review: ReviewFile = toml::from_str(&read_text(&path)?)
                .with_context(|| format!("reading {}", path.display()))?;
            let taken = apply(&review, job.flow, &mut job.run)?;
            println!("{taken} verdicts taken from {}", path.display());
        }
        let findings = job.check_new()?;
        job.write_paint()?;
        let standings = job.standings();
        job.write_review(&findings, &standings)?;
        job.write_contact(&standings)?;
        job.write_for_jim(&standings)?;
        job.run.save(&self.runs)?;
        for (id, s) in &standings {
            println!("{id}: {}", s.name());
        }
        println!("review: {}", job.dir.join(REVIEW_PAGE).display());
        println!("contact sheet: {}", job.dir.join(CONTACT).display());
        let left = standings
            .iter()
            .filter(|(_, s)| *s == Standing::Review)
            .count();
        if self.next {
            if left > 0 {
                bail!(
                    "{left} still to review; set their verdicts in {} first",
                    path.display()
                );
            }
            job.make_next(&standings)?;
            job.run.save(&self.runs)?;
        } else if left == 0 {
            println!("nothing left to review; add --next to make the next batch, if one is needed");
        }
        Ok(())
    }

    fn open(&self) -> Result<Job<'_>> {
        let rounds = Rounds::open(&self.batch)?;
        let first = &rounds.first().file;
        let manifest: Manifest = toml::from_str(&read_text(&self.scaffolds.join("scaffold.toml"))?)
            .context("reading scaffold.toml")?;
        if manifest.book != first.book {
            bail!(
                "the batch is for {} but the scaffolds are for {}",
                first.book,
                manifest.book
            );
        }
        let settings: Settings = match &self.settings {
            Some(p) => toml::from_str(&read_text(p)?)
                .with_context(|| format!("reading {}", p.display()))?,
            None => Settings::default(),
        };
        let book = match &self.books {
            Some(p) => {
                let books = book::parse_books(&read_text(p)?)?;
                Some(book::find(&books, &manifest.book)?.clone())
            }
            None => None,
        };
        let batches = rounds.first().dir.parent().map_or_default(Path::to_owned);
        Ok(Job {
            flow: first.flow,
            run: RunRecord::open(&self.runs, &first.book, &first.date)?,
            dir: rounds.check_dir(),
            batches,
            scaffolds: &self.scaffolds,
            limits: settings.check,
            manifest,
            rounds,
            book,
        })
    }
}

/// The masks a check needs, read once per item.
struct Masks {
    figures: Vec<(String, GrayImage)>,
    diagram: Option<GrayImage>,
    front: Option<GrayImage>,
    calm: Option<GrayImage>,
    eggs: Option<GrayImage>,
}

impl Job<'_> {
    fn page(&self, id: &str) -> Option<&PageEntry> {
        self.manifest
            .pages
            .iter()
            .find(|p| p.page.to_string() == id)
    }

    fn figures(&self, id: &str) -> Vec<String> {
        self.page(id).map_or_else(Vec::new, |s| {
            s.layers
                .iter()
                .filter(|l| l.coverage > 0.0)
                .filter_map(|l| l.name.strip_prefix("figure:").map(str::to_owned))
                .collect()
        })
    }

    fn masks(&self, id: &str) -> Result<Masks> {
        let one = |name: &str| -> Result<Option<GrayImage>> {
            let layer = self
                .page(id)
                .and_then(|s| s.layers.iter().find(|l| l.name == name && l.coverage > 0.0));
            layer
                .map(|l| {
                    read_mask(&read_bytes(&self.scaffolds.join(&l.mask))?)
                        .with_context(|| format!("decoding {}", l.mask))
                })
                .transpose()
        };
        let mut figures = Vec::new();
        for who in self.figures(id) {
            if let Some(mask) = one(&format!("figure:{who}"))? {
                figures.push((who, mask));
            }
        }
        Ok(Masks {
            figures,
            diagram: one("diagram")?,
            front: one("front")?,
            calm: one("calm")?,
            eggs: one("eggs")?,
        })
    }

    /// Run the code checks on one try. `None` when its picture isn't there.
    fn check_try(&self, id: &str, number: u32, masks: &Masks) -> Result<Option<Checked>> {
        let tries = self.rounds.tries(id)?;
        let Some((_, path, round, item)) = tries.into_iter().find(|(n, ..)| *n == number) else {
            return Ok(None);
        };
        let sent = item
            .upload
            .then(|| read_picture(&round.folder(item).join(UPLOAD)))
            .transpose()?;
        let changed = self
            .run
            .item(self.flow, id)
            .and_then(|i| i.tries.iter().find(|t| t.number == number))
            .and_then(|t| t.changed_outside_seams);
        let result = read_picture(&path)?;
        Ok(Some(check(
            &Subject {
                flow: self.flow,
                sent: sent.as_ref(),
                result: &result,
                figures: &masks.figures,
                diagram: masks.diagram.as_ref(),
                front: masks.front.as_ref(),
                calm: masks.calm.as_ref(),
                eggs: masks.eggs.as_ref().filter(|_| item.eggs),
                changed,
            },
            &self.limits,
        )))
    }

    /// Check every picture no one has settled; a failed one is settled now.
    fn check_new(&mut self) -> Result<BTreeMap<(String, u32), Vec<Finding>>> {
        let mut out = BTreeMap::new();
        for id in self.rounds.ids() {
            let new: Vec<u32> = self.run.item(self.flow, &id).map_or_else(Vec::new, |i| {
                i.tries
                    .iter()
                    .filter(|t| t.verdict == Verdict::Unchecked)
                    .map(|t| t.number)
                    .collect()
            });
            if new.is_empty() {
                continue;
            }
            let masks = self.masks(&id)?;
            for n in new {
                let Some(checked) = self.check_try(&id, n, &masks)? else {
                    bail!(
                        "{id} try {n} is in the run record but its picture is not in {}",
                        self.rounds.last().dir.join("results").display()
                    );
                };
                let measured: Vec<&str> = checked
                    .findings
                    .iter()
                    .map(|f| f.measured.as_str())
                    .collect();
                println!("{id} try {n}: {}", measured.join("; "));
                if let Some(wrong) = checked.failed() {
                    println!("{id} try {n}: failed: {wrong}");
                    self.run.judge(self.flow, &id, n, Verdict::Fail, &wrong)?;
                }
                out.insert((id.clone(), n), checked.findings);
            }
        }
        Ok(out)
    }

    fn standings(&self) -> Vec<(String, Standing)> {
        self.rounds
            .ids()
            .into_iter()
            .filter_map(|id| {
                let batches = u32::try_from(self.rounds.of(&id).len()).unwrap_or(u32::MAX);
                let s = standing(self.run.item(self.flow, &id)?, batches, self.limits.tries);
                Some((id, s))
            })
            .collect()
    }

    /// A passed picture's file: `spread-02.png`, or for a cast sheet the
    /// name `psy-ents art batch --cast` looks for (`miss-willow.png`).
    fn paint_path(&self, id: &str) -> PathBuf {
        let name = id.strip_prefix("cast-").unwrap_or(id);
        self.dir.join(PAINT).join(format!("{name}.png"))
    }

    /// Keep every passed picture on the paint canvas, for the next step.
    /// The Pieces flows need none: stitch reads their tries itself.
    fn write_paint(&self) -> Result<()> {
        if !matches!(self.flow, Flow::Cast | Flow::Whole | Flow::Clean) {
            return Ok(());
        }
        for (id, s) in self.standings() {
            let (Standing::Passed(n) | Standing::NeedsClean(n)) = s else {
                continue;
            };
            if let Some(checked) = self.check_try(&id, n, &self.masks(&id)?)? {
                write_png(&self.paint_path(&id), &checked.paint)?;
            }
        }
        Ok(())
    }

    /// The review page and the verdict file, for every picture of an item
    /// that isn't settled.
    fn write_review(
        &self,
        findings: &BTreeMap<(String, u32), Vec<Finding>>,
        standings: &[(String, Standing)],
    ) -> Result<()> {
        let mut file = ReviewFile::default();
        let mut sights = Vec::new();
        for (id, s) in standings {
            if matches!(s, Standing::Passed(_) | Standing::NeedsClean(_)) {
                continue;
            }
            let Some(item) = self.run.item(self.flow, id) else {
                continue;
            };
            let pictures = self.rounds.tries(id)?;
            let list = checklist(self.flow, id, &self.figures(id), self.book.as_ref());
            for t in &item.tries {
                if t.verdict == Verdict::Refused {
                    continue;
                }
                file.items.push(Entry {
                    id: id.clone(),
                    r#try: t.number,
                    sha256: t.result_sha256.clone(),
                    verdict: t.verdict,
                    note: t.note.clone().unwrap_or_default(),
                });
                let Some((_, path, ..)) = pictures.iter().find(|(n, ..)| *n == t.number) else {
                    continue;
                };
                let beside = path.strip_prefix(&self.batches).unwrap_or(path);
                sights.push(Sight {
                    id: id.clone(),
                    number: t.number,
                    picture: format!("../{}", beside.display()),
                    findings: findings
                        .get(&(id.clone(), t.number))
                        .cloned()
                        .unwrap_or_default(),
                    note: t.note.clone(),
                    checklist: list.clone(),
                });
            }
        }
        write(
            &self.dir.join(REVIEW_FILE),
            toml::to_string(&file)?.as_bytes(),
        )?;
        let title = &self.rounds.first().file.title;
        write(
            &self.dir.join(REVIEW_PAGE),
            page(title, self.flow, &sights, standings).as_bytes(),
        )
    }

    /// One sheet with every item: the passed picture, else the one to
    /// review, else the latest.
    fn write_contact(&self, standings: &[(String, Standing)]) -> Result<()> {
        let mut tiles = Vec::new();
        for (id, s) in standings {
            let tries = self.rounds.tries(id)?;
            let chosen = match s {
                Standing::Passed(n) | Standing::NeedsClean(n) => {
                    tries.iter().find(|(t, ..)| t == n)
                }
                Standing::Review => {
                    // A later try may have failed already; show what is up
                    // for review.
                    let open = self
                        .run
                        .item(self.flow, id)
                        .and_then(|i| i.tries.iter().rfind(|t| t.verdict == Verdict::Unchecked));
                    tries
                        .iter()
                        .find(|(t, ..)| open.is_some_and(|o| o.number == *t))
                }
                _ => tries.last(),
            };
            tiles.push(Tile {
                label: id.clone(),
                standing: *s,
                picture: chosen.map(|(_, p, ..)| read_picture(p)).transpose()?,
            });
        }
        let mut out = sheet(&tiles);
        let (svg, w, h) = labels(&tiles);
        let words = rgba(&Renderer::new(None).render(&svg, w, h, None)?)?;
        imageops::overlay(&mut out, &words, 0, 0);
        write_png(&self.dir.join(CONTACT), &out)
    }

    /// For each item out of tries: the upload and every try side by side.
    fn write_for_jim(&self, standings: &[(String, Standing)]) -> Result<()> {
        for (id, _) in standings.iter().filter(|(_, s)| *s == Standing::ForJim) {
            let mut all = Vec::new();
            for (round, item) in self.rounds.of(id).into_iter().take(1) {
                if item.upload {
                    all.push(read_picture(&round.folder(item).join(UPLOAD))?);
                }
            }
            for (_, path, ..) in self.rounds.tries(id)? {
                all.push(read_picture(&path)?);
            }
            if all.is_empty() {
                println!("{id}: refused every time, for Jim to decide");
                continue;
            }
            let path = self.dir.join(FOR_JIM).join(format!("{id}.png"));
            write_png(&path, &side_by_side(&all, SHEET_HEIGHT))?;
            println!("{id}: for Jim to decide: {}", path.display());
        }
        Ok(())
    }

    /// The next round of this flow for what failed, and a clean batch for
    /// what asked for one.
    fn make_next(&mut self, standings: &[(String, Standing)]) -> Result<()> {
        let mut failed = Vec::new();
        let mut clean = Vec::new();
        for (id, s) in standings {
            match s {
                Standing::Again => failed.push(self.plan_again(id)?),
                // One already sent to the clean flow is that flow's to loop.
                Standing::NeedsClean(n) if self.run.item(Flow::Clean, id).is_none() => {
                    clean.push(self.plan_clean(id, *n)?);
                }
                _ => {}
            }
        }
        if failed.is_empty() && clean.is_empty() {
            println!("no next batch is needed");
        }
        if !failed.is_empty() {
            let seams: Vec<(String, PathBuf)> = failed
                .iter()
                .filter_map(|p| {
                    let name = format!("{}.png", p.id);
                    let (round, _) = self.rounds.of(&p.id).pop()?;
                    Some((name.clone(), round.dir.join(SEAMS).join(name)))
                })
                .filter(|(_, from)| from.exists())
                .collect();
            let dir = self.hand_on(self.flow, failed)?;
            for (name, from) in seams {
                write(&dir.join(SEAMS).join(name), &read_bytes(&from)?)?;
            }
        }
        if !clean.is_empty() {
            // Nothing was stitched, so nowhere is a seam: the clean pass is
            // measured over the whole picture.
            let seams = clean
                .iter()
                .map(|p| {
                    let (w, h) = p.picture.as_ref().map_or((1, 1), RgbaImage::dimensions);
                    let mut png = std::io::Cursor::new(Vec::new());
                    GrayImage::new(w, h).write_to(&mut png, ImageFormat::Png)?;
                    Ok((format!("{}.png", p.id), png.into_inner()))
                })
                .collect::<Result<Vec<_>>>()?;
            let dir = self.hand_on(Flow::Clean, clean)?;
            for (name, png) in seams {
                write(&dir.join(SEAMS).join(name), &png)?;
            }
        }
        Ok(())
    }

    /// The page's drawing for the whole flow as the scaffold folder has it
    /// now, so a drawing fixed since the last round is the one sent.
    fn redrawn(&self, id: &str) -> Result<Option<RgbaImage>> {
        if self.flow != Flow::Whole {
            return Ok(None);
        }
        self.page(id)
            .map(|p| read_picture(&self.scaffolds.join(&p.paint)))
            .transpose()
    }

    /// The same references once more, with what was wrong. The upload is the
    /// same too, but for a page of the whole flow redrawn since.
    fn plan_again(&self, id: &str) -> Result<Planned> {
        let rounds = self.rounds.of(id);
        let (Some((_, first)), Some((round, item))) = (rounds.first(), rounds.last()) else {
            bail!("{id} is in no batch");
        };
        let pictures = self.rounds.tries(id)?;
        let latest: Vec<u32> = pictures
            .iter()
            .filter(|(_, _, r, _)| r.dir == round.dir)
            .map(|(n, ..)| *n)
            .collect();
        let notes: Vec<String> = self.run.item(self.flow, id).map_or_else(Vec::new, |i| {
            i.tries
                .iter()
                .filter(|t| t.verdict == Verdict::Fail && latest.contains(&t.number))
                .filter_map(|t| t.note.clone())
                .collect()
        });
        let folder = round.folder(item);
        Ok(Planned {
            id: id.to_owned(),
            picture: match self.redrawn(id)? {
                Some(picture) => Some(picture),
                None => item
                    .upload
                    .then(|| read_picture(&folder.join(UPLOAD)))
                    .transpose()?,
            },
            references: item.part.as_ref().map_or_else(
                || item.references.iter().map(|r| folder.join(r)).collect(),
                |p| {
                    p.characters
                        .iter()
                        .map(|c| sheet_path(&round.dir, c))
                        .filter(|p| p.exists())
                        .collect()
                },
            ),
            prompt: again(&first.prompt, &notes),
            eggs: item.eggs,
            part: first.part.clone().map(|mut p| {
                p.own.extend(fixes(&notes));
                p
            }),
        })
    }

    /// A whole spread that passed but for harsh lines, sent to be cleaned.
    fn plan_clean(&self, id: &str, number: u32) -> Result<Planned> {
        let tries = self.rounds.tries(id)?;
        let Some((_, _, round, item)) = tries.into_iter().find(|(n, ..)| *n == number) else {
            bail!("{id} has no try {number}");
        };
        let note = self
            .run
            .item(self.flow, id)
            .and_then(|i| i.tries.iter().find(|t| t.number == number))
            .and_then(|t| t.note.clone())
            .unwrap_or_default();
        let ask = Ask {
            page: id.parse().ok(),
            who: self.figures(id).iter().map(|f| title_name(f)).collect(),
            sheets: if item.references.is_empty() {
                Vec::new()
            } else {
                self.figures(id).iter().map(|f| title_name(f)).collect()
            },
            notes: Vec::new(),
            inset: self.page(id).is_some_and(|s| {
                s.layers
                    .iter()
                    .any(|l| l.name == "diagram" && l.coverage > 0.0)
            }),
            character: None,
        };
        let folder = round.folder(item);
        Ok(Planned {
            id: id.to_owned(),
            picture: Some(read_picture(&self.paint_path(id))?),
            references: item.references.iter().map(|r| folder.join(r)).collect(),
            prompt: format!(
                "{} Above all, fix this: {}.",
                prompt(Flow::Clean, &ask),
                note.trim_end_matches('.')
            ),
            eggs: false,
            part: None,
        })
    }

    /// Write the next round of `flow`. Returns its folder.
    fn hand_on(&mut self, flow: Flow, planned: Vec<Planned>) -> Result<PathBuf> {
        let last = &self.rounds.last().file;
        let round = next_round(&self.batches, &last.date, &last.book, flow);
        let mut batch = BatchFile {
            flow,
            round,
            items: Vec::new(),
            ..last.clone()
        };
        let dir = self
            .batches
            .join(dir_name(&last.date, &last.book, flow, round));
        let count = planned.len();
        hand_off(&dir, &mut batch, planned, &mut self.run)?;
        println!(
            "next batch: {count} for the {flow} flow in {}",
            dir.display()
        );
        Ok(dir)
    }
}
