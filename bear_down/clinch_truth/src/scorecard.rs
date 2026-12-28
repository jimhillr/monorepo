//! A version's score as files in `bear_down/data/pick-versions/`: the
//! counts in `<version>.toml` and every proven answer in `<version>.csv`, so
//! that a later version can be held against it without running it again.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Write as _};
use std::path::PathBuf;

use bear_down_clinch::version::Version;
use bear_down_core::Team;
use serde::Deserialize;

use crate::score::{Counts, Week};

/// What is proven of one game for one team: who to root for, or `None` when
/// the game can't matter.
pub type Answers = BTreeMap<(String, String), Option<String>>;

/// One week's line in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub season: u16,
    pub week: u8,
    pub sides: usize,
    pub cannot_matter: usize,
    pub not_proven: usize,
    pub out_of_time: usize,
}

impl Line {
    pub fn counts(&self) -> Counts {
        Counts {
            sides: self.sides,
            cannot_matter: self.cannot_matter,
            not_proven: self.not_proven,
            out_of_time: self.out_of_time,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scorecard {
    pub version: String,
    /// The first number of the version.
    pub rules: u16,
    /// Answers the truth contradicts. One is enough to fail.
    pub wrong: usize,
    /// The longest a week took, all 32 teams, on the machine that ran it.
    pub slowest_week_seconds: f64,
    #[serde(default, rename = "week")]
    pub weeks: Vec<Line>,
    #[serde(skip)]
    pub answers: Answers,
}

fn file(version: &str, kind: &str) -> PathBuf {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/pick-versions");
    PathBuf::from(folder).join(format!("{version}.{kind}"))
}

impl Scorecard {
    /// Nothing asked yet.
    pub fn of(version: Version) -> Scorecard {
        Scorecard {
            version: version.to_string(),
            rules: version.rules,
            wrong: 0,
            slowest_week_seconds: 0.0,
            weeks: Vec::new(),
            answers: Answers::new(),
        }
    }

    pub fn add(&mut self, week: Week) {
        let counts = week.counts;
        self.weeks.push(Line {
            season: week.season,
            week: week.week,
            sides: counts.sides,
            cannot_matter: counts.cannot_matter,
            not_proven: counts.not_proven,
            out_of_time: counts.out_of_time,
        });
        self.wrong += week.wrong.len();
        self.slowest_week_seconds = self.slowest_week_seconds.max(week.seconds.ceil());
        for (game, answers) in week.answers {
            for (team, side) in answers {
                let side = side.map(|side: Team| side.to_string());
                self.answers.insert((game.clone(), team.to_string()), side);
            }
        }
    }

    /// The main number: how many of the questions have a proven answer.
    pub fn proven(&self) -> (usize, usize) {
        let counts = self.weeks.iter().map(Line::counts);
        counts.fold((0, 0), |(proven, all), counts| {
            (proven + counts.proven(), all + counts.questions())
        })
    }

    /// Reads a scored version's two files.
    ///
    /// # Errors
    ///
    /// When it has none or they can't be read.
    pub fn read(version: &str) -> Result<Scorecard, Box<dyn Error>> {
        let text = |kind| {
            std::fs::read_to_string(file(version, kind))
                .map_err(|error| format!("version {version} has no score: {error}"))
        };
        let mut card: Scorecard = toml::from_str(&text("toml")?)?;
        card.answers = parse(&text("csv")?)?;
        Ok(card)
    }

    /// Writes both files.
    pub fn write(&self) -> Result<(), Box<dyn Error>> {
        std::fs::write(file(&self.version, "toml"), self.toml()?)?;
        std::fs::write(file(&self.version, "csv"), self.csv())?;
        Ok(())
    }

    fn toml(&self) -> Result<String, fmt::Error> {
        let mut text = format!(
            "# {self}\n# Written by `clinch-truth score`; never edit it by hand (README.md).\n\nversion = \"{}\"\nrules = {}\nwrong = {}\nslowest_week_seconds = {:.1}\n",
            self.version, self.rules, self.wrong, self.slowest_week_seconds
        );
        for line in &self.weeks {
            write!(
                text,
                "\n[[week]]\nseason = {}\nweek = {}\nsides = {}\ncannot_matter = {}\nnot_proven = {}\nout_of_time = {}\n",
                line.season,
                line.week,
                line.sides,
                line.cannot_matter,
                line.not_proven,
                line.out_of_time
            )?;
        }
        Ok(text)
    }

    /// One line a game: its id, then `team=side` for each proven answer and
    /// `team=-` where it can't matter.
    fn csv(&self) -> String {
        let mut games: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for ((game, team), side) in &self.answers {
            let side = side.as_deref().unwrap_or("-");
            games
                .entry(game)
                .or_default()
                .push(format!("{team}={side}"));
        }
        let lines = games
            .iter()
            .map(|(game, answers)| format!("{game},{}\n", answers.join(" ")));
        std::iter::once("game_id,proven\n".to_string())
            .chain(lines)
            .collect()
    }

    /// Whether this version may replace `old` (decision 0030, point 3).
    pub fn against<'a>(&'a self, old: &'a Scorecard) -> Verdict<'a> {
        let mut opposite = Vec::new();
        if self.rules == old.rules {
            for (question, before) in &old.answers {
                if self.answers.get(question).is_some_and(|now| now != before) {
                    opposite.push(format!("{} for {}", question.0, question.1));
                }
            }
        }
        Verdict {
            old,
            new: self,
            opposite,
        }
    }
}

fn parse(text: &str) -> Result<Answers, Box<dyn Error>> {
    let mut answers = Answers::new();
    for line in text.lines().skip(1) {
        let (game, proven) = line.split_once(',').ok_or("a line without a comma")?;
        for answer in proven.split(' ') {
            let (team, side) = answer.split_once('=').ok_or("an answer without =")?;
            let side = (side != "-").then(|| side.to_string());
            answers.insert((game.to_string(), team.to_string()), side);
        }
    }
    Ok(answers)
}

#[allow(clippy::cast_precision_loss)]
fn percent((proven, all): (usize, usize)) -> f64 {
    100.0 * proven as f64 / all.max(1) as f64
}

impl fmt::Display for Scorecard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (proven, all) = self.proven();
        write!(
            f,
            "Version {} proves {proven} of {all} answers, {:.1}%, with {} wrong.",
            self.version,
            percent((proven, all)),
            self.wrong
        )
    }
}

/// Two versions held against each other.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict<'a> {
    pub old: &'a Scorecard,
    pub new: &'a Scorecard,
    /// Questions the two prove differently under the same rules, where one
    /// of them has to be wrong.
    pub opposite: Vec<String>,
}

impl Verdict<'_> {
    fn same_questions(&self) -> bool {
        let asked = |card: &Scorecard| -> Vec<(u16, u8, usize)> {
            let lines = card.weeks.iter();
            lines
                .map(|line| (line.season, line.week, line.counts().questions()))
                .collect()
        };
        asked(self.old) == asked(self.new)
    }

    /// Whether the new version may replace the old one.
    pub fn replaces(&self) -> bool {
        self.new.wrong == 0
            && self.opposite.is_empty()
            && self.same_questions()
            && self.new.proven().0 >= self.old.proven().0
    }
}

impl fmt::Display for Verdict<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}\n{}", self.old, self.new)?;
        if !self.same_questions() {
            writeln!(f, "They weren't asked the same questions.")?;
        }
        for question in &self.opposite {
            writeln!(f, "Proven differently under the same rules: {question}")?;
        }
        let verdict = if self.replaces() { "may" } else { "may not" };
        write!(
            f,
            "Version {} {verdict} replace version {}.",
            self.new.version, self.old.version
        )
    }
}
