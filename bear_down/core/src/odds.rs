//! The odds in Bear Down's own D1 database (decision 0019 points 3 and 7):
//! one row per team per computation in `bear_down_odds`, never changed, and
//! one row in `bear_down_odds_current` naming the computation the API serves.
//! Moving that key removes all but the newest computations (a trigger in
//! `live/migrations/0006_bear_down_odds_bounded.sql`). The live Worker's migration makes the tables
//! (`live/migrations/0002_bear_down_odds.sql`); this module writes the SQL
//! the computing job sends with `wrangler d1 execute` and the deploy
//! token, so the Worker's tests can run the same text on SQLite.
//!
//! A computation is written in two steps. [`insert_rows`] adds its 32 rows,
//! `INSERT OR IGNORE`, so a retry after a failed or partial batch fills in
//! what is missing and a run with an unchanged key writes nothing. Only
//! then [`set_current`] points `bear_down_odds_current` at the key, and only
//! when the table holds a row for every team under it, so a reader never
//! sees half a computation and a failed batch leaves the old key current.

use std::fmt::Write as _;

use serde::Deserialize;

use crate::Team;

/// D1's longest SQL statement, in bytes.
pub const MAX_STATEMENT: usize = 100_000;

/// What reads the current key, as [`current_from_d1`] parses it.
pub const READ_CURRENT_SQL: &str = "SELECT inputs FROM bear_down_odds_current WHERE slot = 1";

/// What reads all 32 guides of the current computation, as [`guides_from_d1`]
/// parses it.
pub const READ_CURRENT_GUIDES_SQL: &str = "SELECT team, guide FROM bear_down_odds WHERE inputs = (SELECT inputs FROM bear_down_odds_current WHERE slot = 1)";

/// One team's guide from one computation.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The computation's inputs key (`bear_down_cli`'s `inputs.rs`).
    pub inputs: String,
    /// The team, by nflverse abbreviation.
    pub team: String,
    pub season: u16,
    /// The guide's week; `None` once the season is over.
    pub week: Option<u8>,
    /// The model version the guide names.
    pub model: Option<String>,
    /// The guide's `generated_at`, RFC 3339 UTC.
    pub computed_at: String,
    /// Computed on a final from our live feed rather than nflverse
    /// (decision 0019 point 5): the guide names those games in its
    /// `provisional` list. Never served on a monetized endpoint.
    pub provisional: bool,
    /// The guide, compact JSON in the shape of `teams/<team>.json`.
    pub guide: String,
}

/// Why a guide can't become a row.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OddsError {
    #[error("the guide isn't JSON a guide has: {0}")]
    NotAGuide(String),
    #[error("the {0} guide names no inputs key")]
    NoKey(String),
    #[error("{team}'s guide has inputs key {found}, the others {expected}")]
    MixedKeys {
        team: String,
        found: String,
        expected: String,
    },
    #[error("{0} is not an nflverse team")]
    UnknownTeam(String),
    #[error("there are {found} guides, one for each of the {expected} teams is needed")]
    Missing { found: usize, expected: usize },
    #[error("{team}'s guide is provisional and others aren't, or the other way round")]
    MixedProvisional { team: String },
    #[error("{team}'s row is {bytes} bytes of SQL, past D1's {MAX_STATEMENT}")]
    TooLong { team: String, bytes: usize },
}

impl Row {
    /// The row for one guide's JSON text (`rooting.json` or
    /// `teams/<team>.json`). It is `provisional` when the guide lists games
    /// whose finals came from our live feed and not nflverse (its
    /// `provisional` field, fast-guide-refresh step 4).
    ///
    /// # Errors
    ///
    /// Text that isn't a guide, or a guide without an inputs key.
    pub fn from_guide(text: &str) -> Result<Self, OddsError> {
        #[derive(Deserialize)]
        struct Head {
            generated_at: String,
            season: u16,
            week: Option<u8>,
            team: String,
            model: Option<String>,
            inputs: Option<String>,
            #[serde(default)]
            provisional: Vec<String>,
        }
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|error| OddsError::NotAGuide(error.to_string()))?;
        let head =
            Head::deserialize(&value).map_err(|error| OddsError::NotAGuide(error.to_string()))?;
        if Team::from_abbr(&head.team).is_none() {
            return Err(OddsError::UnknownTeam(head.team));
        }
        let inputs = head
            .inputs
            .ok_or_else(|| OddsError::NoKey(head.team.clone()))?;
        Ok(Row {
            inputs,
            team: head.team,
            season: head.season,
            week: head.week,
            model: head.model,
            computed_at: head.generated_at,
            provisional: !head.provisional.is_empty(),
            guide: value.to_string(),
        })
    }
}

/// One computation: a row for each team, all under one key.
#[derive(Debug, Clone, PartialEq)]
pub struct Computation {
    rows: Vec<Row>,
}

impl Computation {
    /// Checks that `rows` are one guide for every team, all under one key.
    ///
    /// # Errors
    ///
    /// A team missing or twice, or two keys.
    pub fn new(mut rows: Vec<Row>) -> Result<Self, OddsError> {
        rows.sort_by(|a, b| a.team.cmp(&b.team));
        rows.dedup_by(|a, b| a.team == b.team);
        let expected = Team::all().count();
        if rows.len() != expected {
            return Err(OddsError::Missing {
                found: rows.len(),
                expected,
            });
        }
        let key = rows[0].inputs.clone();
        if let Some(other) = rows.iter().find(|row| row.inputs != key) {
            return Err(OddsError::MixedKeys {
                team: other.team.clone(),
                found: other.inputs.clone(),
                expected: key,
            });
        }
        let provisional = rows[0].provisional;
        if let Some(other) = rows.iter().find(|row| row.provisional != provisional) {
            return Err(OddsError::MixedProvisional {
                team: other.team.clone(),
            });
        }
        Ok(Computation { rows })
    }

    /// The computation's inputs key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.rows[0].inputs
    }

    /// Computed on finals from our live feed that nflverse doesn't have yet
    /// (decision 0019 point 5): every row is, or none is.
    #[must_use]
    pub fn is_provisional(&self) -> bool {
        self.rows[0].provisional
    }

    #[must_use]
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
}

/// The SQL that adds every row of `computation`, one statement a row, each
/// `INSERT OR IGNORE` so a retry or an unchanged key adds nothing twice.
///
/// # Errors
///
/// A row longer than D1 takes in one statement.
pub fn insert_rows(computation: &Computation) -> Result<String, OddsError> {
    let mut sql = format!(
        "-- Odds for inputs key {}, from bear_down odds sql (decision 0019).\n",
        computation.key()
    );
    for row in computation.rows() {
        let statement = format!(
            "INSERT OR IGNORE INTO bear_down_odds (inputs, team, season, week, model, computed_at, provisional, guide) VALUES ({}, {}, {}, {}, {}, {}, {}, {});\n",
            text(&row.inputs),
            text(&row.team),
            row.season,
            row.week.map_or("NULL".to_string(), |week| week.to_string()),
            row.model.as_deref().map_or("NULL".to_string(), text),
            text(&row.computed_at),
            u8::from(row.provisional),
            text(&row.guide),
        );
        if statement.len() > MAX_STATEMENT {
            return Err(OddsError::TooLong {
                team: row.team.clone(),
                bytes: statement.len(),
            });
        }
        sql.push_str(&statement);
    }
    Ok(sql)
}

/// The SQL that makes `key` current at `at` (RFC 3339 UTC), only when
/// `bear_down_odds` holds a row for every team under it, then reads the
/// current key back. Setting the key that is already current changes
/// nothing, so `set_at` stays when it first became current.
#[must_use]
pub fn set_current(key: &str, at: &str) -> String {
    let teams = Team::all().count();
    let mut sql = String::new();
    let _ = writeln!(
        sql,
        "INSERT INTO bear_down_odds_current (slot, inputs, set_at) SELECT 1, {key}, {at} WHERE (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = {key}) = {teams} ON CONFLICT (slot) DO UPDATE SET inputs = excluded.inputs, set_at = excluded.set_at WHERE bear_down_odds_current.inputs <> excluded.inputs;",
        key = text(key),
        at = text(at),
    );
    let _ = writeln!(sql, "{READ_CURRENT_SQL};");
    sql
}

/// The current key from what `wrangler d1 execute --json` printed for
/// [`READ_CURRENT_SQL`] (or for [`set_current`], whose last statement it
/// is), or from the live Worker's `/infoz` JSON (`{"odds_inputs": ...}`);
/// `None` when no key is current yet.
///
/// # Errors
///
/// Text that isn't `wrangler`'s or `/infoz`'s answer.
pub fn current_from_d1(text: &str) -> Result<Option<String>, String> {
    #[derive(Deserialize)]
    struct Statement {
        results: Vec<Current>,
    }
    #[derive(Deserialize)]
    struct Current {
        inputs: String,
    }
    let value: serde_json::Value = serde_json::from_str(text)
        .map_err(|error| format!("the database's answer isn't a current key: {error}"))?;
    if let Some(object) = value.as_object() {
        let field = object
            .get("odds_inputs")
            .ok_or_else(|| "the API's /infoz answer has no odds_inputs field".to_string())?;
        return match field {
            serde_json::Value::Null => Ok(None),
            serde_json::Value::String(key) => Ok(Some(key.clone())),
            _ => Err("the API's odds_inputs field isn't a string or null".to_string()),
        };
    }
    let statements: Vec<Statement> = serde_json::from_value(value)
        .map_err(|error| format!("the database's answer isn't a current key: {error}"))?;
    Ok(statements
        .last()
        .and_then(|statement| statement.results.first())
        .map(|current| current.inputs.clone()))
}

/// Every team's guide from what `wrangler d1 execute --json` printed for
/// [`READ_CURRENT_GUIDES_SQL`], checked as one whole [`Computation`].
///
/// # Errors
///
/// Text that isn't `wrangler`'s answer, a guide that fails to parse, a
/// mismatched team column, a missing team, or mixed inputs keys.
pub fn guides_from_d1(text: &str) -> Result<Computation, String> {
    #[derive(Deserialize)]
    struct Statement {
        results: Vec<Stored>,
    }
    #[derive(Deserialize)]
    struct Stored {
        team: String,
        guide: String,
    }
    let statements: Vec<Statement> = serde_json::from_str(text)
        .map_err(|error| format!("the database's answer isn't an odds list: {error}"))?;
    let results = statements
        .into_iter()
        .last()
        .map(|statement| statement.results)
        .unwrap_or_default();
    let mut rows = Vec::with_capacity(results.len());
    for stored in results {
        let row = Row::from_guide(&stored.guide).map_err(|e| e.to_string())?;
        if row.team != stored.team {
            return Err(format!(
                "D1 row for team {} holds a guide for {}",
                stored.team, row.team
            ));
        }
        rows.push(row);
    }
    Computation::new(rows).map_err(|e| e.to_string())
}

/// `value` as an SQL string literal.
fn text(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn guide(team: &str, key: &str) -> String {
        serde_json::json!({
            "generated_at": "2026-12-14T04:27:37Z",
            "season": 2026,
            "week": 15,
            "model": "2026-12-14",
            "inputs": key,
            "team": team,
            "focus": { "odds": { "playoffs": 0.5, "champion": 0.03 } },
            "games": [{ "id": "2026_15_CHI_GB", "why": "Green Bay's loss is Chicago's gain" }]
        })
        .to_string()
    }

    fn computation(key: &str) -> Result<Computation, OddsError> {
        let rows = Team::all()
            .map(|team| Row::from_guide(&guide(team.abbr(), key)))
            .collect::<Result<_, _>>()?;
        Computation::new(rows)
    }

    #[test]
    fn a_guide_becomes_a_row() -> Test {
        let row = Row::from_guide(&guide("CHI", "abc"))?;
        assert_eq!(row.inputs, "abc");
        assert_eq!(row.team, "CHI");
        assert_eq!((row.season, row.week), (2026, Some(15)));
        assert_eq!(row.model.as_deref(), Some("2026-12-14"));
        assert_eq!(row.computed_at, "2026-12-14T04:27:37Z");
        assert!(!row.provisional);
        assert!(!row.guide.contains('\n'), "kept compact");
        Ok(())
    }

    /// `guide` with its `provisional` list naming `games`.
    fn provisional_guide(team: &str, key: &str, games: &[&str]) -> Result<String, OddsError> {
        let mut value: serde_json::Value = serde_json::from_str(&guide(team, key))
            .map_err(|error| OddsError::NotAGuide(error.to_string()))?;
        value["provisional"] = serde_json::json!(games);
        Ok(value.to_string())
    }

    #[test]
    fn a_guide_listing_live_finals_is_a_provisional_row() -> Test {
        let row = Row::from_guide(&provisional_guide("CHI", "abc", &["2026_15_CHI_GB"])?)?;
        assert!(row.provisional);
        // An empty list is an ordinary guide.
        assert!(!Row::from_guide(&provisional_guide("CHI", "abc", &[])?)?.provisional);
        let rows = Team::all()
            .map(|team| provisional_guide(team.abbr(), "abc", &["2026_15_CHI_GB"]))
            .map(|text| Row::from_guide(&text?))
            .collect::<Result<Vec<_>, _>>()?;
        assert!(Computation::new(rows.clone())?.is_provisional());
        assert!(!computation("abc")?.is_provisional());
        // One ordinary guide among provisional ones isn't one computation.
        let mut mixed = rows;
        mixed[5] = Row::from_guide(&guide(&mixed[5].team, "abc"))?;
        assert!(matches!(
            Computation::new(mixed),
            Err(OddsError::MixedProvisional { .. })
        ));
        Ok(())
    }

    #[test]
    fn a_guide_without_a_key_or_a_team_is_refused() -> Test {
        let no_key = guide("CHI", "abc").replace(r#""inputs":"abc","#, "");
        assert_eq!(
            Row::from_guide(&no_key),
            Err(OddsError::NoKey("CHI".into()))
        );
        assert!(matches!(
            Row::from_guide(&guide("XYZ", "abc")),
            Err(OddsError::UnknownTeam(_))
        ));
        assert!(matches!(
            Row::from_guide("<html>"),
            Err(OddsError::NotAGuide(_))
        ));
        Ok(())
    }

    #[test]
    fn a_computation_is_every_team_under_one_key() -> Test {
        assert_eq!(computation("abc")?.rows().len(), 32);
        assert_eq!(computation("abc")?.key(), "abc");
        let mut rows = computation("abc")?.rows().to_vec();
        rows.pop();
        assert!(matches!(
            Computation::new(rows.clone()),
            Err(OddsError::Missing { found: 31, .. })
        ));
        rows.push(Row::from_guide(&guide("WAS", "def"))?);
        assert!(matches!(
            Computation::new(rows),
            Err(OddsError::MixedKeys { .. })
        ));
        Ok(())
    }

    #[test]
    fn quotes_in_a_guide_are_escaped() -> Test {
        let sql = insert_rows(&computation("abc")?)?;
        assert_eq!(sql.lines().count(), 33);
        assert!(sql.contains("Green Bay''s loss"));
        assert!(!sql.contains("Bay's"));
        Ok(())
    }

    #[test]
    fn a_row_past_d1s_limit_is_refused() -> Test {
        let mut rows = computation("abc")?.rows().to_vec();
        rows[0].guide = "x".repeat(MAX_STATEMENT);
        let long = Computation::new(rows)?;
        assert!(matches!(insert_rows(&long), Err(OddsError::TooLong { .. })));
        Ok(())
    }

    #[test]
    fn the_current_key_is_read_from_wranglers_answer() -> Test {
        let answer = r#"[{"results":[],"success":true,"meta":{}},{"results":[{"inputs":"abc"}],"success":true,"meta":{}}]"#;
        assert_eq!(current_from_d1(answer), Ok(Some("abc".into())));
        let none = r#"[{"results":[],"success":true,"meta":{}}]"#;
        assert_eq!(current_from_d1(none), Ok(None));
        let infoz = r#"{"project":"bear_down/live","odds_inputs":"abc"}"#;
        assert_eq!(current_from_d1(infoz), Ok(Some("abc".into())));
        let infoz_none = r#"{"project":"bear_down/live","odds_inputs":null}"#;
        assert_eq!(current_from_d1(infoz_none), Ok(None));
        assert!(current_from_d1(r#"{"project":"bear_down/live"}"#).is_err());
        assert!(current_from_d1("not json").is_err());
        Ok(())
    }

    #[test]
    fn current_guides_are_read_from_wranglers_answer() -> Test {
        let results: Vec<_> = Team::all()
            .map(|team| {
                serde_json::json!({
                    "team": team.abbr(),
                    "guide": guide(team.abbr(), "abc"),
                })
            })
            .collect();
        let answer = serde_json::json!([{ "results": results, "success": true }]).to_string();
        let comp = guides_from_d1(&answer).map_err(std::io::Error::other)?;
        assert_eq!(comp.key(), "abc");
        assert_eq!(comp.rows().len(), 32);

        // Missing team or empty results is refused.
        let empty = r#"[{"results":[],"success":true}]"#;
        assert!(guides_from_d1(empty).is_err());
        assert!(guides_from_d1("not json").is_err());
        Ok(())
    }
}
