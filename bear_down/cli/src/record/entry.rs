//! One line of the published record: what every guide on the live site said
//! at one build, read back from the site itself, so the record is what fans
//! were shown and never a rebuild.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, bail};
use serde::{Deserialize, Serialize};

/// One published build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// The guides' `generated_at`, RFC 3339 UTC.
    pub published_at: String,
    /// The commit the site was deployed from, from its `/version.json`.
    pub commit: Option<String>,
    /// The model version the guides name (`bear_down_core::MODEL_VERSION`);
    /// `None` for guides built before they named one.
    pub model: Option<String>,
    pub season: u16,
    /// The guides' current week, a playoff round's week included.
    pub week: u8,
    /// The playoff round, or `None` in the regular season.
    pub round: Option<String>,
    /// Every team's season odds, by nflverse abbreviation.
    pub teams: BTreeMap<String, SeasonOdds>,
    /// The week's games still to be played, with their win chances.
    pub games: Vec<GameChance>,
}

/// A team's chance to make the playoffs and to win the Super Bowl.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SeasonOdds {
    pub playoffs: f64,
    pub champion: f64,
}

/// One game's published win chance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameChance {
    pub id: String,
    pub away: String,
    pub home: String,
    pub home_win_probability: f64,
    /// `line` or `elo`; `None` in guides older than the field.
    pub odds_source: Option<String>,
}

/// The parts of a published guide the record keeps. Anything else in the
/// file is ignored, so the record reads every guide version.
#[derive(Deserialize)]
struct Published {
    generated_at: String,
    season: u16,
    week: Option<u8>,
    #[serde(default)]
    round: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default = "bears")]
    team: String,
    #[serde(alias = "bears")]
    focus: Focus,
    games: Vec<GameChance>,
}

#[derive(Deserialize)]
struct Focus {
    odds: SeasonOdds,
}

fn bears() -> String {
    bear_down_core::BEARS.to_string()
}

/// `/version.json`'s commit (deploy/AGENTS.md), or `None` if unreadable.
pub fn commit(version_json: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Version {
        commit: String,
    }
    serde_json::from_str::<Version>(version_json)
        .ok()
        .map(|version| version.commit)
}

/// The entry for one build from all 32 published guides, or `None` once
/// the season is over (no week to record). Fails unless every team has a
/// guide and all of them come from the same build, so a half-read site is
/// never recorded.
pub fn from_guides(guides: &[String], commit: Option<String>) -> anyhow::Result<Option<Entry>> {
    let mut published = Vec::with_capacity(guides.len());
    for text in guides {
        published.push(serde_json::from_str::<Published>(text).context("a guide didn't parse")?);
    }
    let Some(first) = published.first() else {
        bail!("no guides");
    };
    let same_build = |guide: &Published| {
        guide.generated_at == first.generated_at
            && guide.season == first.season
            && guide.week == first.week
    };
    if let Some(odd) = published.iter().find(|guide| !same_build(guide)) {
        bail!(
            "{}'s guide is from another build ({}) than {}'s ({})",
            odd.team,
            odd.generated_at,
            first.team,
            first.generated_at
        );
    }
    let teams: BTreeMap<String, SeasonOdds> = published
        .iter()
        .map(|guide| (guide.team.clone(), guide.focus.odds))
        .collect();
    let missing: Vec<&str> = bear_down_core::Team::all()
        .map(bear_down_core::Team::abbr)
        .filter(|abbr| !teams.contains_key(*abbr))
        .collect();
    if !missing.is_empty() {
        bail!("no guide for {}", missing.join(", "));
    }
    let Some(week) = first.week else {
        return Ok(None);
    };
    Ok(Some(Entry {
        published_at: first.generated_at.clone(),
        commit,
        model: first.model.clone(),
        season: first.season,
        week,
        round: first.round.clone(),
        teams,
        games: first.games.clone(),
    }))
}

/// The week's file in the record folder, as `2026-week-15.jsonl`.
pub fn path(dir: &Path, season: u16, week: u8) -> PathBuf {
    dir.join(format!("{season}-week-{week:02}.jsonl"))
}

/// Appends `entry` as one line to its week's file, unless the file's last
/// line is already this build. Earlier lines are never rewritten. Returns
/// whether a line was added.
pub fn append(dir: &Path, entry: &Entry) -> anyhow::Result<bool> {
    std::fs::create_dir_all(dir).with_context(|| format!("couldn't create {}", dir.display()))?;
    let file = path(dir, entry.season, entry.week);
    let existing = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            return Err(error).with_context(|| format!("couldn't read {}", file.display()));
        }
    };
    let last = existing
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| serde_json::from_str::<Entry>(line).ok());
    if last.is_some_and(|last| last.published_at == entry.published_at) {
        return Ok(false);
    }
    let mut line = serde_json::to_string(entry)?;
    if !existing.is_empty() && !existing.ends_with('\n') {
        line.insert(0, '\n');
    }
    line.push('\n');
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut out| out.write_all(line.as_bytes()))
        .with_context(|| format!("couldn't append to {}", file.display()))?;
    Ok(true)
}

/// Every entry in the record folder, oldest week first and in the order
/// each week's file lists them. A folder that doesn't exist is an empty
/// record; a line that doesn't parse is an error, since skipping it would
/// hide a prediction.
pub fn read_all(dir: &Path) -> anyhow::Result<Vec<Entry>> {
    let listing = match std::fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(error).with_context(|| format!("couldn't read {}", dir.display()));
        }
    };
    let mut files: Vec<PathBuf> = listing
        .filter_map(Result::ok)
        .map(|item| item.path())
        .filter(|file| file.extension().is_some_and(|ext| ext == "jsonl"))
        .collect();
    files.sort();
    let mut entries = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("couldn't read {}", file.display()))?;
        for (number, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            entries.push(serde_json::from_str(line).with_context(|| {
                format!(
                    "{} line {} isn't a record entry",
                    file.display(),
                    number + 1
                )
            })?);
        }
    }
    Ok(entries)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A guide for `team` as the site publishes it.
    pub fn guide(team: &str, generated_at: &str, week: Option<u8>) -> String {
        serde_json::json!({
            "generated_at": generated_at,
            "season": 2026,
            "week": week,
            "round": null,
            "simulations": 100,
            "model": "2026-12-05",
            "team": team,
            "focus": { "record": { "wins": 1, "losses": 0, "ties": 0 }, "odds": { "playoffs": 0.5, "champion": 0.03 } },
            "games": [{ "id": "2026_15_CHI_GB", "away": "CHI", "home": "GB", "home_win_probability": 0.6, "odds_source": "line", "extra": 1 }]
        })
        .to_string()
    }

    pub fn site(generated_at: &str, week: Option<u8>) -> Vec<String> {
        bear_down_core::Team::all()
            .map(|team| guide(team.abbr(), generated_at, week))
            .collect()
    }

    #[test]
    fn an_entry_keeps_every_team_and_game() {
        let entry = from_guides(&site("2026-12-13T06:00:00Z", Some(15)), Some("abc".into()))
            .unwrap_or_else(|error| panic!("{error:#}"))
            .unwrap_or_else(|| panic!("week 15 should be recorded"));
        assert_eq!(entry.teams.len(), 32);
        assert_eq!(entry.week, 15);
        assert_eq!(entry.model.as_deref(), Some("2026-12-05"));
        assert_eq!(entry.commit.as_deref(), Some("abc"));
        assert_eq!(entry.games.len(), 1);
        assert!((entry.games[0].home_win_probability - 0.6).abs() < 1e-12);
    }

    #[test]
    fn a_half_read_or_mixed_site_is_refused() {
        let mut guides = site("2026-12-13T06:00:00Z", Some(15));
        guides.pop();
        assert!(from_guides(&guides, None).is_err());
        guides.push(guide("WAS", "2026-12-13T07:00:00Z", Some(15)));
        assert!(from_guides(&guides, None).is_err());
        assert!(from_guides(&[], None).is_err());
    }

    #[test]
    fn nothing_is_recorded_once_the_season_is_over() {
        assert!(matches!(
            from_guides(&site("2027-02-20T06:00:00Z", None), None),
            Ok(None)
        ));
    }

    #[test]
    fn the_commit_comes_from_version_json() {
        assert_eq!(
            commit(r#"{"project":"bear_down/cloudflare","commit":"abc","deployed_at":"x"}"#),
            Some("abc".to_string())
        );
        assert_eq!(commit("not json"), None);
    }

    #[test]
    fn append_adds_each_build_once_and_never_rewrites() {
        let dir = std::env::temp_dir().join(format!("bear_down_record_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let entry = |at: &str| {
            from_guides(&site(at, Some(15)), None)
                .ok()
                .flatten()
                .unwrap_or_else(|| panic!("an entry"))
        };
        let first = entry("2026-12-13T06:00:00Z");
        assert!(matches!(append(&dir, &first), Ok(true)));
        assert!(matches!(append(&dir, &first), Ok(false)));
        let second = entry("2026-12-13T21:15:00Z");
        assert!(matches!(append(&dir, &second), Ok(true)));
        let text = std::fs::read_to_string(path(&dir, 2026, 15)).unwrap_or_default();
        assert_eq!(text.lines().count(), 2);
        let all = read_all(&dir).unwrap_or_else(|error| panic!("{error:#}"));
        assert_eq!(all, vec![first, second]);
        std::fs::write(path(&dir, 2026, 16), "{broken\n").unwrap_or_default();
        assert!(read_all(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(read_all(&dir), Ok(entries) if entries.is_empty()));
    }
}
