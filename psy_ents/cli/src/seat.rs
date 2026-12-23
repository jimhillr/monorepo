//! The seat port from `psy_ents` decision 0002 point 5: an item goes out, a
//! picture comes back. Batch and ingest talk only to this trait, so the seat
//! that paints (Jim in Flow today, the Gemini app as a fallback, maybe a
//! model of our own later) can change without touching the other steps.

use std::fmt;
use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// The iteration loops Jim named (decision 0002 point 1). Each is a batch
/// of its own and a prompt template of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Flow {
    /// One sheet per character, approved once, attached to every later item.
    Cast,
    /// The whole scaffold plus the cast sheets in one upload (the default).
    Whole,
    /// The background plate alone, for the Pieces recipe.
    Scene,
    /// The characters alone, for the Pieces recipe.
    Figures,
    /// The science diagram inset alone, for the Pieces recipe.
    Diagram,
    /// The stitched picture once more: fix seams and harsh lines, change nothing else.
    Clean,
}

impl Flow {
    /// Every flow, in pipeline order.
    pub const ALL: [Self; 6] = [
        Self::Cast,
        Self::Whole,
        Self::Scene,
        Self::Figures,
        Self::Diagram,
        Self::Clean,
    ];

    /// The name used in files and on the command line.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cast => "cast",
            Self::Whole => "whole",
            Self::Scene => "scene",
            Self::Figures => "figures",
            Self::Diagram => "diagram",
            Self::Clean => "clean",
        }
    }
}

impl fmt::Display for Flow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The picture size a seat is asked for, in pixels. Flow offers fixed
/// shapes, so the scaffold is padded to one and cropped back to the spread
/// afterwards (decision 0002 point 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shape {
    pub width: u32,
    pub height: u32,
}

impl Shape {
    /// What the pilot got back from Flow: 2720 x 1530 (16:9).
    pub const FLOW_PILOT: Self = Self {
        width: 2720,
        height: 1530,
    };

    /// The paint canvas: 21:9 at the pilot's height, the 2:1 spread in the
    /// middle (decision 0002 point 4). `psy-ents art scaffold` renders to it.
    pub const PAINT: Self = Self {
        width: 3570,
        height: 1530,
    };
}

/// One thing to paint: what a person pastes and uploads in one go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Unique within a run, for example `spread-02` or `cast-miss-willow`.
    pub id: String,
    pub flow: Flow,
    /// The words to paste into the prompt box.
    pub prompt: String,
    /// The picture to edit (the scaffold, or the stitched picture for
    /// `clean`). `None` asks for a picture from the prompt alone.
    pub picture: Option<PathBuf>,
    /// Pictures attached as references, such as approved cast sheets.
    pub references: Vec<PathBuf>,
    pub shape: Shape,
}

impl Item {
    /// Every file the seat is given, picture first, in the order sent.
    #[must_use]
    pub fn inputs(&self) -> Vec<PathBuf> {
        self.picture
            .iter()
            .chain(&self.references)
            .cloned()
            .collect()
    }
}

/// What a seat answers for one item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// A picture came back now, as PNG bytes.
    Picture(Vec<u8>),
    /// The item went to a person; its picture comes back later through
    /// `psy-ents art ingest`.
    HandedOff,
    /// The model refused the prompt. It counts as a failed try; prompts are
    /// never reworded to get around a safety filter (decision 0002,
    /// Downsides).
    Refused(String),
}

/// Something that paints items: a person at Flow, a person at the Gemini
/// app, a model we run, or the fake seat the tests use.
pub trait ImageSeat {
    /// The seat's name, kept in the run record.
    fn name(&self) -> &str;

    /// Send one item out.
    ///
    /// # Errors
    ///
    /// When an input can't be read or the seat can't be reached. A refusal
    /// is not an error: it is [`Reply::Refused`].
    fn paint(&mut self, item: &Item) -> Result<Reply>;
}
