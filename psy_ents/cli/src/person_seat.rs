//! The person seats from `psy_ents` decision 0002 point 5: an item is handed
//! to Jim as a folder (the picture to upload, the reference pictures, the
//! prompt to paste) and its picture comes back later through
//! `psy-ents art ingest`. The first seat is Flow with Nano Banana; the second is the
//! Gemini app with the same model, for when Flow is down or its allowance
//! runs out. Neither holds a credential or signs in anywhere (point 6).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::seat::{ImageSeat, Item, Reply};

/// Where Jim runs the batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum App {
    /// Flow with Nano Banana (the first seat, the default).
    Flow,
    /// The Gemini app with the same model (the second seat).
    Gemini,
}

impl App {
    /// The seat's name in the run record.
    #[must_use]
    pub const fn seat_name(self) -> &'static str {
        match self {
            Self::Flow => "person-flow",
            Self::Gemini => "person-gemini",
        }
    }

    /// The app's name as Jim knows it.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Flow => "Flow (Nano Banana)",
            Self::Gemini => "the Gemini app",
        }
    }
}

/// The file an item's picture is uploaded from, inside its folder.
pub const UPLOAD: &str = "upload.png";
/// The file holding the words to paste, inside an item's folder.
pub const PROMPT: &str = "prompt.txt";

/// An item's folder name: its place in the batch, then its id, so the
/// folders list in the order they are run (`01-spread-02`).
#[must_use]
pub fn folder_name(order: usize, id: &str) -> String {
    format!("{order:02}-{id}")
}

/// A reference picture's file name: `ref-1-pip.png`. A reference taken
/// from an earlier batch loses its old number first.
#[must_use]
pub fn reference_name(index: usize, path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("reference");
    let stem = stem
        .strip_prefix("ref-")
        .and_then(|s| s.split_once('-'))
        .filter(|(n, _)| n.parse::<usize>().is_ok())
        .map_or(stem, |(_, name)| name);
    format!("ref-{}-{stem}.png", index + 1)
}

/// A seat that writes each item's folder and hands it to a person.
#[derive(Debug)]
pub struct PersonSeat {
    app: App,
    dir: PathBuf,
    count: usize,
}

impl PersonSeat {
    /// A seat writing item folders into the batch folder `dir`.
    #[must_use]
    pub const fn new(app: App, dir: PathBuf) -> Self {
        Self { app, dir, count: 0 }
    }

    /// The folder the next item goes into.
    #[must_use]
    pub fn next_folder(&self, id: &str) -> PathBuf {
        self.dir.join(folder_name(self.count + 1, id))
    }
}

impl ImageSeat for PersonSeat {
    fn name(&self) -> &str {
        self.app.seat_name()
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "writes the item's folder: its upload, references and prompt"
    )]
    fn paint(&mut self, item: &Item) -> Result<Reply> {
        let folder = self.next_folder(&item.id);
        fs::create_dir_all(&folder).with_context(|| format!("making {}", folder.display()))?;
        if let Some(picture) = &item.picture {
            let upload = folder.join(UPLOAD);
            if *picture != upload {
                fs::copy(picture, &upload)
                    .with_context(|| format!("copying {}", picture.display()))?;
            }
        }
        for (i, reference) in item.references.iter().enumerate() {
            let to = folder.join(reference_name(i, reference));
            fs::copy(reference, &to).with_context(|| format!("copying {}", reference.display()))?;
        }
        let prompt = folder.join(PROMPT);
        fs::write(&prompt, format!("{}\n", item.prompt))
            .with_context(|| format!("writing {}", prompt.display()))?;
        self.count += 1;
        Ok(Reply::HandedOff)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seat::{Flow, Shape};

    #[test]
    fn references_are_numbered_afresh() {
        assert_eq!(reference_name(0, Path::new("a/pip.png")), "ref-1-pip.png");
        assert_eq!(
            reference_name(1, Path::new("a/ref-3-miss-willow.png")),
            "ref-2-miss-willow.png"
        );
        assert_eq!(
            reference_name(0, Path::new("ref-a-b.png")),
            "ref-1-ref-a-b.png"
        );
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes inputs and reads the item folder"
    )]
    fn writes_one_numbered_folder_per_item() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let scaffold = dir.path().join("spread-02.png");
        let pip = dir.path().join("pip.png");
        fs::write(&scaffold, b"scaffold")?;
        fs::write(&pip, b"pip")?;
        let mut seat = PersonSeat::new(App::Flow, dir.path().join("batch"));
        let item = Item {
            id: "spread-02".into(),
            flow: Flow::Whole,
            prompt: "Repaint it.".into(),
            picture: Some(scaffold),
            references: vec![pip],
            shape: Shape::PAINT,
        };
        assert_eq!(seat.paint(&item)?, Reply::HandedOff);
        assert_eq!(seat.name(), "person-flow");
        let folder = dir.path().join("batch/01-spread-02");
        assert_eq!(fs::read(folder.join(UPLOAD))?, b"scaffold");
        assert_eq!(fs::read(folder.join("ref-1-pip.png"))?, b"pip");
        assert_eq!(fs::read_to_string(folder.join(PROMPT))?, "Repaint it.\n");
        assert_eq!(
            seat.next_folder("spread-03"),
            dir.path().join("batch/02-spread-03")
        );
        Ok(())
    }
}
