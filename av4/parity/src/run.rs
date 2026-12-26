//! Plays a plan on one program and keeps what happened in a results
//! folder.
//!
//! The folder holds only what the plan typed (made-up data) and what
//! the program showed and saved in answer:
//!
//! - `run.json`: which program, the plan's fingerprint, how far it got.
//! - `plan.jsonl`: the plan that was played.
//! - `log.jsonl`: one line a step, with every window's words and every
//!   message box.
//! - `pictures/000123.png`: the screen at step 123.
//! - `stages/03.av4db`: the database file at the third export.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::disk;
use crate::driver::{Driver, MessageBox, Trouble, Window};
use crate::plan::{self, Action, FORMAT, Step};

/// The name of the log inside a results folder.
pub const LOG: &str = "log.jsonl";
/// The name of the run's record inside a results folder.
pub const RUN: &str = "run.json";
/// The folder of database copies inside a results folder.
pub const STAGES: &str = "stages";

/// How one step went.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Outcome {
    /// The step was done.
    Done,
    /// The step could not be done.
    CouldNot {
        /// Why, in the driver's words.
        why: String,
    },
}

/// One line of the log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// The step's number.
    pub n: u32,
    /// How it went.
    #[serde(flatten)]
    pub outcome: Outcome,
    /// The open windows after the step.
    #[serde(default)]
    pub windows: Vec<Window>,
    /// Message boxes that came up.
    #[serde(default)]
    pub boxes: Vec<MessageBox>,
    /// The picture taken, as a path inside the results folder.
    #[serde(default)]
    pub picture: Option<String>,
    /// The database copy kept, as a path inside the results folder.
    #[serde(default)]
    pub database: Option<String>,
}

/// The record of a whole run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    /// The plan format the run was made with.
    pub format: u32,
    /// The program, as the driver named it.
    pub program: String,
    /// The fingerprint of the plan's file.
    pub plan: String,
    /// Steps in the plan.
    pub steps: usize,
    /// Steps played.
    pub played: usize,
    /// Steps that could not be done.
    pub could_not: usize,
    /// Why the run stopped early, if it did.
    pub stopped: Option<String>,
    /// How long the run took, in seconds.
    #[serde(default)]
    pub seconds: u64,
    /// What one step took on average, in seconds: the number to size
    /// the next plan with.
    #[serde(default)]
    pub seconds_a_step: f64,
}

/// Why a run failed to be recorded.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The results folder could not be written.
    #[error("the results folder could not be written: {0}")]
    Disk(#[from] io::Error),
    /// The plan is not a plan.
    #[error("the plan could not be read or written: {0}")]
    Plan(#[from] serde_json::Error),
}

/// A short fingerprint of a plan's text (FNV-1a), to tell that two runs
/// played the same plan. It guards against a mix-up, not against
/// tampering.
#[must_use]
pub fn fingerprint(text: &str) -> String {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    format!("{hash:016x}")
}

/// Plays `steps` on `driver` and writes the results folder `out`.
///
/// A step the driver could not do is written down and the run carries
/// on. The run stops early only when the driver says the program is
/// gone or stuck; what was done until then is kept.
///
/// # Errors
///
/// Fails when the results folder cannot be written.
pub fn play(steps: &[Step], driver: &mut dyn Driver, out: &Path) -> Result<Run, Error> {
    let text = plan::to_text(steps)?;
    disk::write(&out.join("plan.jsonl"), text.as_bytes())?;
    let log = out.join(LOG);
    disk::remove(&log)?;

    let mut run = Run {
        format: FORMAT,
        program: driver.program(),
        plan: fingerprint(&text),
        steps: steps.len(),
        played: 0,
        could_not: 0,
        stopped: None,
        seconds: 0,
        seconds_a_step: 0.0,
    };
    let started = std::time::Instant::now();
    for step in steps {
        let mut record = Record {
            n: step.n,
            outcome: Outcome::Done,
            windows: Vec::new(),
            boxes: Vec::new(),
            picture: None,
            database: None,
        };
        match driver.perform(step) {
            Ok(seen) => {
                if let Some(why) = seen.could_not {
                    run.could_not += 1;
                    record.outcome = Outcome::CouldNot { why };
                }
                record.windows = seen.windows;
                record.boxes = seen.boxes;
                if let Some(picture) = seen.picture {
                    let name = format!("pictures/{:06}.png", step.n);
                    disk::write(&out.join(&name), &picture)?;
                    record.picture = Some(name);
                }
                if let (Some(database), Action::Export { stage }) = (seen.database, &step.action) {
                    let name = format!("{STAGES}/{stage:02}.av4db");
                    disk::copy(&database, &out.join(&name))?;
                    record.database = Some(name);
                }
            }
            Err(Trouble::CouldNot(why)) => {
                run.could_not += 1;
                record.outcome = Outcome::CouldNot { why };
            }
            Err(Trouble::Stopped(why)) => {
                run.stopped = Some(format!("at step {}: {why}", step.n));
                break;
            }
        }
        disk::append_line(&log, &serde_json::to_string(&record)?)?;
        run.played += 1;
    }
    // Asked again: a real program only knows its own title once it is up.
    run.program = driver.program();
    let took = started.elapsed();
    run.seconds = took.as_secs();
    if run.played > 0 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of steps, far below where a float loses whole numbers"
        )]
        let played = run.played as f64;
        run.seconds_a_step = (took.as_secs_f64() / played * 100.0).round() / 100.0;
    }
    disk::write(
        &out.join(RUN),
        serde_json::to_string_pretty(&run)?.as_bytes(),
    )?;
    Ok(run)
}

/// Reads the record and the log of a results folder.
///
/// # Errors
///
/// Fails when either file is missing or is not what [`play`] writes.
pub fn read(folder: &Path) -> Result<(Run, Vec<Record>), Error> {
    let run = serde_json::from_str(&disk::read_text(&folder.join(RUN))?)?;
    let records = disk::read_text(&folder.join(LOG))?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<Result<Vec<Record>, _>>()?;
    Ok((run, records))
}
