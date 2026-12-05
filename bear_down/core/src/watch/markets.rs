//! Each team's home TV market in plain words: `data/watch/markets.toml`.
//! Shown beside the in-market choice so a fan can tell which they are
//! without giving an address (Jim, 2026-12-05).

use std::collections::HashMap;

use serde::Deserialize;

use crate::games::Date;
use crate::standings::Team;

/// One team's home market.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    /// The team's nflverse abbreviation.
    pub team: String,
    /// The market's name, for example "Chicago".
    pub name: String,
    /// Where it is, in plain words, for the page.
    pub description: String,
    /// Where it was found.
    pub source: String,
    /// When it was last checked, `YYYY-MM-DD`.
    pub checked: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    market: Vec<Market>,
}

/// Parses the markets file and checks it has every team exactly once, each
/// with a description and a dated source. Keyed by team abbreviation.
///
/// # Errors
///
/// The first problem found, as a message naming the team.
pub fn parse_markets(text: &str) -> Result<HashMap<String, Market>, String> {
    let file: File = toml::from_str(text).map_err(|error| error.to_string())?;
    let mut markets = HashMap::new();
    for market in file.market {
        if Team::from_abbr(&market.team).is_none_or(|team| team.abbr() != market.team) {
            return Err(format!("{}: not a current team", market.team));
        }
        if market.description.trim().is_empty() || market.source.trim().is_empty() {
            return Err(format!("{}: needs a description and a source", market.team));
        }
        market
            .checked
            .parse::<Date>()
            .map_err(|error| format!("{}: checked: {error}", market.team))?;
        if let Some(old) = markets.insert(market.team.clone(), market) {
            return Err(format!("{}: listed twice", old.team));
        }
    }
    if let Some(missing) = Team::all().find(|team| !markets.contains_key(team.abbr())) {
        return Err(format!("{missing}: no market"));
    }
    Ok(markets)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file_with(teams: &[&str]) -> String {
        use std::fmt::Write;
        let mut text = String::new();
        for team in teams {
            let _ = write!(
                text,
                "[[market]]\nteam = \"{team}\"\nname = \"Town\"\ndescription = \"Around town.\"\n\
                     source = \"https://example.com\"\nchecked = \"2026-12-05\"\n\n"
            );
        }
        text
    }

    #[test]
    fn needs_every_team_once() {
        let all: Vec<&str> = Team::all().map(Team::abbr).collect();
        assert_eq!(parse_markets(&file_with(&all)).map(|m| m.len()), Ok(32));
        assert!(parse_markets(&file_with(&all[1..])).is_err());
        let mut twice = all.clone();
        twice.push("CHI");
        assert!(parse_markets(&file_with(&twice)).is_err());
        let mut old_name = all.clone();
        old_name[0] = "OAK";
        assert!(parse_markets(&file_with(&old_name)).is_err());
    }
}
