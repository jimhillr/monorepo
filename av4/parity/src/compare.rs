//! Compares two results folders made from the same plan: step by step
//! what each program showed, and stage by stage what each had saved.
//!
//! Anything that differs and is not on the list of intended differences
//! ([`crate::differences`]) is reported. Comparing two runs of the
//! *same* program is the first thing to do with a new plan: whatever
//! differs there (a clock on the window, say) is noise, not a bug in
//! the port.

use std::fmt::Write as _;
use std::path::Path;

use crate::differences;
use crate::disk;
use crate::dump::{self, Dump};
use crate::run::{self, Outcome, Record, STAGES};

/// The most differing rows listed for one table of one stage.
const MOST_ROWS: usize = 5;

/// One thing that was not the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// Where: `step 12` or `stage 03, table customers`.
    pub place: String,
    /// What kind of thing differed.
    pub what: &'static str,
    /// What the first run had.
    pub first: String,
    /// What the second run had.
    pub second: String,
}

/// The result of comparing two runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    /// The first run's program.
    pub first: String,
    /// The second run's program.
    pub second: String,
    /// Steps compared.
    pub steps: usize,
    /// Database stages compared.
    pub stages: usize,
    /// Everything that differed.
    pub differences: Vec<Difference>,
}

/// Why two runs could not be compared at all.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A results folder could not be read.
    #[error(transparent)]
    Run(#[from] run::Error),
    /// A results folder's files could not be listed.
    #[error("a results folder could not be read: {0}")]
    Disk(#[from] std::io::Error),
    /// A database copy could not be read.
    #[error("{0}: {1}")]
    Dump(String, dump::Error),
    /// The two runs played different plans.
    #[error("the two runs did not play the same plan ({0} and {1}); nothing was compared")]
    DifferentPlans(String, String),
}

/// Compares the results folders `first` and `second`.
///
/// # Errors
///
/// Fails when a folder cannot be read or the runs played different
/// plans. Differences between the programs are not errors: they are in
/// the [`Comparison`].
pub fn compare(first: &Path, second: &Path) -> Result<Comparison, Error> {
    let (first_run, first_log) = run::read(first)?;
    let (second_run, second_log) = run::read(second)?;
    if first_run.plan != second_run.plan || first_run.format != second_run.format {
        return Err(Error::DifferentPlans(first_run.plan, second_run.plan));
    }
    let mut comparison = Comparison {
        first: first_run.program,
        second: second_run.program,
        ..Comparison::default()
    };
    if first_log.len() != second_log.len() {
        comparison.differences.push(Difference {
            place: "the whole run".to_owned(),
            what: "steps played",
            first: first_log.len().to_string(),
            second: second_log.len().to_string(),
        });
    }
    for (one, other) in first_log.iter().zip(&second_log) {
        comparison.steps += 1;
        step(one, other, &mut comparison.differences);
    }

    let first_stages = disk::file_names(&first.join(STAGES))?;
    let second_stages = disk::file_names(&second.join(STAGES))?;
    if first_stages != second_stages {
        comparison.differences.push(Difference {
            place: "the whole run".to_owned(),
            what: "database copies kept",
            first: first_stages.join(", "),
            second: second_stages.join(", "),
        });
    }
    for name in first_stages
        .iter()
        .filter(|name| second_stages.contains(name))
    {
        let read = |folder: &Path| {
            let path = folder.join(STAGES).join(name);
            dump::read(&path).map_err(|error| Error::Dump(path.display().to_string(), error))
        };
        comparison.stages += 1;
        stage(
            name,
            &read(first)?,
            &read(second)?,
            &mut comparison.differences,
        );
    }
    Ok(comparison)
}

fn step(one: &Record, other: &Record, differences: &mut Vec<Difference>) {
    let place = format!("step {}", one.n);
    let mut differ = |what: &'static str, first: String, second: String| {
        if first != second {
            differences.push(Difference {
                place: place.clone(),
                what,
                first,
                second,
            });
        }
    };
    differ("step number", one.n.to_string(), other.n.to_string());
    differ(
        "whether the step could be done",
        outcome(one),
        outcome(other),
    );
    let titles = |record: &Record| {
        record
            .windows
            .iter()
            .map(|window| differences::title(&window.title))
            .collect::<Vec<_>>()
            .join(" | ")
    };
    differ("open windows", titles(one), titles(other));
    for (first, second) in one.windows.iter().zip(&other.windows) {
        differ(
            "words on a window",
            first.texts.join(" | "),
            second.texts.join(" | "),
        );
    }
    let boxes = |record: &Record| {
        record
            .boxes
            .iter()
            .map(|message| {
                format!(
                    "[{}] {} -> {}",
                    message.title, message.text, message.pressed
                )
            })
            .collect::<Vec<_>>()
            .join(" | ")
    };
    differ("message boxes", boxes(one), boxes(other));
}

fn outcome(record: &Record) -> String {
    match &record.outcome {
        Outcome::Done => "done".to_owned(),
        // The reason is the driver's own wording, which differs between
        // drivers, so only the fact is compared.
        Outcome::CouldNot { .. } => "could not".to_owned(),
    }
}

fn stage(name: &str, first: &Dump, second: &Dump, differences: &mut Vec<Difference>) {
    let compared = |table: &&String| !differences::TABLES_NOT_COMPARED.contains(&table.as_str());
    let mut tables: Vec<&String> = first.keys().chain(second.keys()).filter(compared).collect();
    tables.sort();
    tables.dedup();
    for table in tables {
        let place = format!("stage {name}, table {table}");
        let (Some(one), Some(other)) = (first.get(table), second.get(table)) else {
            differences.push(Difference {
                place,
                what: "table is in one database only",
                first: first.get(table).map_or("missing", |_| "there").to_owned(),
                second: second.get(table).map_or("missing", |_| "there").to_owned(),
            });
            continue;
        };
        if one.len() != other.len() {
            differences.push(Difference {
                place: place.clone(),
                what: "number of rows",
                first: one.len().to_string(),
                second: other.len().to_string(),
            });
        }
        let only = |here: &[Vec<String>], there: &[Vec<String>]| {
            here.iter()
                .filter(|row| !there.contains(row))
                .take(MOST_ROWS)
                .map(|row| row.join("; "))
                .collect::<Vec<_>>()
        };
        let (mine, theirs) = (only(one, other), only(other, one));
        for at in 0..mine.len().max(theirs.len()) {
            differences.push(Difference {
                place: place.clone(),
                what: "a row",
                first: mine
                    .get(at)
                    .cloned()
                    .unwrap_or_else(|| "(no such row)".to_owned()),
                second: theirs
                    .get(at)
                    .cloned()
                    .unwrap_or_else(|| "(no such row)".to_owned()),
            });
        }
    }
}

impl Comparison {
    /// Whether the two runs were the same.
    #[must_use]
    pub const fn same(&self) -> bool {
        self.differences.is_empty()
    }

    /// The comparison as a page for a person (Markdown).
    #[must_use]
    pub fn report(&self) -> String {
        let mut page = String::new();
        // Writing to a String cannot fail.
        let _ = writeln!(page, "# Side by side: {} and {}\n", self.first, self.second);
        let _ = writeln!(
            page,
            "Compared {} steps and {} database stages. {}\n",
            self.steps,
            self.stages,
            if self.same() {
                "Nothing differs.".to_owned()
            } else {
                format!("{} things differ.", self.differences.len())
            }
        );
        for difference in &self.differences {
            let _ = writeln!(page, "## {}: {}\n", difference.place, difference.what);
            let _ = writeln!(page, "- {}: `{}`", self.first, difference.first);
            let _ = writeln!(page, "- {}: `{}`\n", self.second, difference.second);
        }
        page
    }
}

/// A page that puts the two runs' pictures next to each other, step by
/// step, for a person to look through. Pictures are not compared by
/// the suite: the port draws with another toolkit.
///
/// # Errors
///
/// Fails when a results folder cannot be read.
pub fn pictures_page(first: &Path, second: &Path) -> Result<String, Error> {
    let (_, first_log) = run::read(first)?;
    let (_, second_log) = run::read(second)?;
    let mut page = String::from(
        "<!doctype html>\n<html lang=\"en-US\"><meta charset=\"utf-8\"><title>AV4 side by side</title>\n\
         <style>img{max-width:48vw;vertical-align:top;border:1px solid #888}h2{font:16px sans-serif}</style>\n",
    );
    for (one, other) in first_log.iter().zip(&second_log) {
        if let (Some(left), Some(right)) = (&one.picture, &other.picture) {
            let _ = writeln!(
                page,
                "<h2>Step {}</h2><img alt=\"first, step {}\" src=\"{}/{left}\"> <img alt=\"second, step {}\" src=\"{}/{right}\">",
                one.n,
                one.n,
                first.display(),
                other.n,
                second.display()
            );
        }
    }
    page.push_str("</html>\n");
    Ok(page)
}
