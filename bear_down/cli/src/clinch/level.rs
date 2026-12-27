//! What a way that could come down to strength of victory says about ending
//! exactly level on it, when a finish proves it can (Jim, 2026-12-27: "Maybe
//! include the scenarios where it could go level and current SoS values when
//! it's possible").

use bear_down_clinch::Field;
use bear_down_clinch::level::Level;
use bear_down_core::Team;

use super::ways::thousandths;
use crate::why::{list, nickname};

/// One way's rival and what a level strength of victory means there.
pub(super) struct Tied {
    pub rival: Team,
    pub level: Level,
}

/// "Level if, in the other games, teams the 49ers beat win exactly 4 more
/// than teams the Bears beat.": every finish that ends level, in one line.
pub(super) fn when(team: Team, tied: &Tied) -> String {
    if tied.level.always {
        return "Strength of victory ends level, so strength of schedule decides.".to_string();
    }
    let (us, them) = (nickname(team), nickname(tied.rival));
    match tied.level.gap {
        None => "The two can end exactly level.".to_string(),
        Some(0) => format!(
            "Level if, in the other games, teams the {us} beat win exactly as many as teams the {them} beat."
        ),
        Some(gap) => {
            let (more, fewer) = if gap > 0 { (them, us) } else { (us, them) };
            format!(
                "Level if, in the other games, teams the {more} beat win exactly {} more than teams the {fewer} beat.",
                gap.abs()
            )
        }
    }
}

/// "If it ends level, strength of schedule decides, and the Bears win it.
/// Now: Bears .505, 49ers .463." `None` when no way can end level, or each
/// one that can has its own table.
pub(super) fn schedule(field: &Field, team: Team, ways: &[Option<Tied>]) -> Option<String> {
    let can: Vec<&Tied> = ways
        .iter()
        .flatten()
        .filter(|tied| !tied.level.always)
        .collect();
    let first = can.first()?;
    let same = can
        .iter()
        .all(|tied| tied.level.winner == first.level.winner);
    let who = match first.level.winner {
        Some(winner) if same => format!(", and the {} win it", nickname(winner)),
        None if same => ", and can still go either way".to_string(),
        _ => String::new(),
    };
    let mut teams = vec![team];
    for tied in &can {
        if !teams.contains(&tied.rival) {
            teams.push(tied.rival);
        }
    }
    let now: Vec<String> = teams
        .iter()
        .map(|&of| {
            let share = field.standings.strength_of_schedule(of).pct();
            format!("{} {}", nickname(of), thousandths(share))
        })
        .collect();
    Some(format!(
        "If it ends level, strength of schedule decides{who}. Now: {}.",
        if now.len() > 2 {
            list(&now)
        } else {
            now.join(", ")
        }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::Schedule;

    fn team(abbr: &str) -> Team {
        Team::from_abbr(abbr).unwrap_or_else(|| panic!("{abbr} is no team"))
    }

    fn tied(rival: &str, always: bool, gap: Option<i64>, winner: Option<&str>) -> Option<Tied> {
        Some(Tied {
            rival: team(rival),
            level: Level {
                always,
                gap,
                winner: winner.map(team),
                finish: Vec::new(),
            },
        })
    }

    #[test]
    fn a_way_says_when_it_ends_level() {
        let said = |always, gap| {
            let tied = tied("SF", always, gap, None);
            tied.map(|tied| when(team("CHI"), &tied))
                .unwrap_or_default()
        };
        assert_eq!(
            said(true, Some(0)),
            "Strength of victory ends level, so strength of schedule decides."
        );
        assert_eq!(said(false, None), "The two can end exactly level.");
        assert_eq!(
            said(false, Some(0)),
            "Level if, in the other games, teams the Bears beat win exactly as many as teams the 49ers beat."
        );
    }

    /// The winner is named only when it is the same one in every way.
    #[test]
    fn strength_of_schedule_names_a_winner_only_when_it_is_sure() {
        let text = include_str!("../../../core/fixtures/season-2026-week-15.csv");
        let Ok(schedule_2026) = Schedule::parse(text) else {
            panic!("the fixture should parse");
        };
        let Some(Ok(field)) = schedule_2026.season(2026).map(|season| Field::new(&season)) else {
            panic!("2026 should be ranked by wins");
        };
        let said = |ways: &[Option<Tied>]| schedule(&field, team("CHI"), ways).unwrap_or_default();
        let bears = || tied("SF", false, None, Some("CHI"));
        let open = || tied("SF", false, None, None);
        let start = "If it ends level, strength of schedule decides";
        assert!(
            said(&[None, bears()])
                .starts_with(&format!("{start}, and the Bears win it. Now: Bears ."))
        );
        assert!(
            said(&[open()]).starts_with(&format!("{start}, and can still go either way. Now: "))
        );
        assert!(said(&[open(), bears()]).starts_with(&format!("{start}. Now: Bears .")));
        let three = said(&[bears(), tied("DET", false, None, Some("CHI"))]);
        assert!(three.contains(" and Lions ."), "{three}");
        assert_eq!(said(&[None, tied("SF", true, Some(0), None)]), "");
    }
}
