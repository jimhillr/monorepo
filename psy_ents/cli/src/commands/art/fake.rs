//! `psy-ents art fake`: send pictures through the fake seat and write the
//! run record, the same path a real batch takes minus the person.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::fake_seat::FakeSeat;
use crate::record::RunRecord;
use crate::seat::{Flow, ImageSeat, Item, Reply, Shape};

#[derive(Debug, Args)]
pub struct Fake {
    /// The book's slug, for example `go-climbing`.
    #[arg(long)]
    book: String,
    /// The run's date, `YYYY-MM-DD`.
    #[arg(long)]
    date: String,
    /// Which flow to pretend to run.
    #[arg(long, value_enum, default_value_t = Flow::Whole)]
    flow: Flow,
    /// Where run records go. Kept out of `psy_ents/v4/runs` so a dry run
    /// never looks like a real one.
    #[arg(long, default_value = "target/psy-ents/runs")]
    runs: PathBuf,
    /// Where the tinted pictures go.
    #[arg(long, default_value = "target/psy-ents/pictures")]
    out: PathBuf,
    /// Item ids the fake seat refuses, to try the refusal path.
    #[arg(long)]
    refuse: Vec<String>,
    /// PNG pictures to paint; each file's name (without `.png`) is its item id.
    #[arg(required = true)]
    pictures: Vec<PathBuf>,
}

/// An item id from a picture's file name.
fn item_id(path: &Path) -> Result<String> {
    let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
        bail!("{} has no file name to use as its item id", path.display());
    };
    Ok(stem.to_owned())
}

impl Fake {
    /// Paint every picture, save each result and the run record.
    ///
    /// # Errors
    ///
    /// When a picture can't be read or a result or the record can't be
    /// written.
    #[expect(
        clippy::disallowed_methods,
        reason = "writes the tinted pictures and their folder"
    )]
    pub fn run(self) -> Result<()> {
        let mut seat = self
            .refuse
            .iter()
            .fold(FakeSeat::new(), |s, id| s.refusing(id));
        let mut run = RunRecord::open(&self.runs, &self.book, &self.date)?;
        fs::create_dir_all(&self.out).with_context(|| format!("making {}", self.out.display()))?;
        for picture in &self.pictures {
            let item = Item {
                id: item_id(picture)?,
                flow: self.flow,
                prompt: format!("(fake seat: tint for the {} flow)", self.flow),
                picture: Some(picture.clone()),
                references: Vec::new(),
                shape: Shape::FLOW_PILOT,
            };
            let reply = seat.paint(&item)?;
            let number = run.record_try(&item, seat.name(), &reply)?;
            match &reply {
                Reply::Picture(png) => {
                    let path = self
                        .out
                        .join(format!("{}-{}-try{number}.png", item.id, self.flow));
                    fs::write(&path, png).with_context(|| format!("writing {}", path.display()))?;
                    println!("{}: try {number} painted, {}", item.id, path.display());
                }
                Reply::Refused(why) => println!("{}: try {number} refused ({why})", item.id),
                Reply::HandedOff => println!("{}: try {number} handed off", item.id),
            }
        }
        let path = run.save(&self.runs)?;
        println!("run record: {}", path.display());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Verdict;
    use image::{Rgba, RgbaImage};

    #[test]
    fn paints_records_and_refuses() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let a = dir.path().join("spread-01.png");
        let b = dir.path().join("spread-02.png");
        RgbaImage::from_pixel(4, 2, Rgba([10, 20, 30, 255])).save(&a)?;
        RgbaImage::from_pixel(4, 2, Rgba([10, 20, 30, 255])).save(&b)?;
        let runs = dir.path().join("runs");
        let out = dir.path().join("out");
        let fake = |pictures: Vec<PathBuf>| Fake {
            book: "go-climbing".into(),
            date: "2026-12-22".into(),
            flow: Flow::Whole,
            runs: runs.clone(),
            out: out.clone(),
            refuse: vec!["spread-02".into()],
            pictures,
        };
        fake(vec![a.clone(), b]).run()?;
        fake(vec![a]).run()?;

        assert!(out.join("spread-01-whole-try1.png").exists());
        assert!(out.join("spread-01-whole-try2.png").exists());
        assert!(!out.join("spread-02-whole-try1.png").exists());
        let run = RunRecord::open(&runs, "go-climbing", "2026-12-22")?;
        let first = run
            .item(Flow::Whole, "spread-01")
            .ok_or_else(|| anyhow::anyhow!("no spread-01"))?;
        assert_eq!(first.tries.len(), 2);
        assert!(
            first
                .tries
                .iter()
                .all(|t| t.verdict == Verdict::Unchecked && t.seat == "fake")
        );
        let second = run
            .item(Flow::Whole, "spread-02")
            .ok_or_else(|| anyhow::anyhow!("no spread-02"))?;
        assert_eq!(second.tries[0].verdict, Verdict::Refused);
        Ok(())
    }

    #[test]
    fn item_id_is_the_file_stem() -> Result<()> {
        assert_eq!(item_id(Path::new("a/cover.png"))?, "cover");
        assert!(item_id(Path::new("/")).is_err());
        Ok(())
    }
}
