//! The playoff picture if the scores hold ("As it stands, the Bears would
//! be the 3 seed"), phase 4 of `docs/plans/2026-12-real-time.md`
//! (the estimate loop). While a game is on, the page reads
//! the build's `results.json` once and counts each game on as won by the
//! team ahead (`bear_down_core::picture`). It is always labeled an estimate
//! with the live scores' age, and shows nothing when no fresh score is on,
//! in the playoffs or on a past week. Nothing is prerendered: no game is on
//! when the page is built.

use bear_down_core::Record;
use bear_down_core::picture::{Now, Results, picture};
use dioxus::prelude::*;

use crate::live::{self, Feed};
use crate::teams;

/// Where the build writes the season's finals (`bear_down standings
/// --results`).
pub const RESULTS_PATH: &str = "/results.json";

/// What the section shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// "As it stands, the Bears would be the 3 seed in the NFC."
    pub line: String,
    /// The seeds, 1 first: nickname, record, and whether it is the team.
    pub seeds: Vec<(String, String, bool)>,
    /// What it rests on and how old the scores are.
    pub note: String,
}

/// The section for `team`'s guide while games are on. `results` must be
/// `season`'s; `now` is the page's clock in milliseconds.
pub fn shown(feed: &Feed, results: &Results, team: &str, season: u16, now: f64) -> Option<Shown> {
    if results.season != season {
        return None;
    }
    // Only scores the page would show: a game on with a fresh score, or a
    // final (the trust rules in `live.rs`).
    let counted: Vec<_> = feed
        .games
        .iter()
        .filter(|g| feed.score(&g.id, now).is_some())
        .collect();
    let any_on = counted
        .iter()
        .any(|g| matches!(g.state.as_str(), "in_progress" | "halftime"));
    if !any_on {
        return None;
    }
    let p = picture(
        results,
        counted.iter().map(|g| Now {
            id: &g.id,
            away: &g.away,
            home: &g.home,
            away_score: g.away_score,
            home_score: g.home_score,
        }),
        team,
    )?;
    let nick = teams::nickname(team);
    let conference = p.conference;
    let line = match p.seed {
        Some(seed) => format!(
            "As it stands, the {nick} would be the {seed} seed in the {conference}, at {}.",
            record(p.record)
        ),
        None => format!(
            "As it stands, the {nick} would miss the playoffs, at {}.",
            record(p.record)
        ),
    };
    let age = feed.age_seconds(now).map_or_else(String::new, |a| {
        format!(", from live scores updated {}", live::ago(a))
    });
    Some(Shown {
        line,
        seeds: p
            .seeds
            .iter()
            .map(|(t, r)| {
                (
                    teams::nickname(t.abbr()).to_string(),
                    record(*r),
                    t.abbr() == team,
                )
            })
            .collect(),
        note: format!(
            "An estimate{age}: each game on counts as won by the team ahead now, a tie as a tie, with the NFL's tiebreakers. The odds above don't change until the next update."
        ),
    })
}

/// "8-4" or "8-3-1".
fn record(r: Record) -> String {
    if r.ties == 0 {
        format!("{}-{}", r.wins, r.losses)
    } else {
        format!("{}-{}-{}", r.wins, r.losses, r.ties)
    }
}

/// The section, on this week's regular-season guide only. It reads
/// `results.json` once a game is on, and again only if games stop and
/// start again.
#[component]
pub fn LivePicture(
    team: String,
    season: u16,
    live_feed: Signal<Option<Feed>>,
    clock: Signal<f64>,
) -> Element {
    let on = use_memo(move || live_feed.read().as_ref().is_some_and(Feed::any_on));
    let results = use_resource(move || async move {
        if on() {
            Some(
                crate::fetch_text(RESULTS_PATH)
                    .await
                    .and_then(|t| Results::parse(&t)),
            )
        } else {
            None
        }
    });
    let now = clock();
    let feed = live_feed.read();
    let results = results.read();
    let (Some(feed), Some(Some(Ok(results)))) = (feed.as_ref(), results.as_ref()) else {
        return rsx! {};
    };
    let Some(shown) = shown(feed, results, &team, season, now) else {
        return rsx! {};
    };
    rsx! {
        section { class: "live-picture", aria_labelledby: "live-picture-head",
            h3 { id: "live-picture-head", class: "ds-eyebrow", "If today's scores hold" }
            p { class: "live-picture-line", "{shown.line}" }
            ol { class: "live-picture-seeds",
                for (nick, rec, mine) in shown.seeds {
                    li { key: "{nick}", class: if mine { "mine" },
                        "{nick} "
                        span { class: "ds-num", "{rec}" }
                    }
                }
            }
            p { class: "live-picture-note", "{shown.note}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::picture::{FORMAT, Final, Winner};

    const FETCHED: &str = "2026-12-20T19:42:10Z";

    fn now_plus(seconds: f64) -> f64 {
        live::rfc3339_ms(FETCHED).unwrap() + seconds * 1000.0
    }

    fn feed(games: &str) -> Feed {
        Feed::parse(&format!(
            r#"{{"format":"bear-down-live/1","state":"live","source":"balldontlie","fetched_at":"{FETCHED}","next_poll_seconds":15,"games":[{games}]}}"#
        ))
        .unwrap()
    }

    fn game(id: &str, state: &str, away: u16, home: u16) -> String {
        let mut parts = id.split('_').skip(2);
        let (a, h) = (parts.next().unwrap(), parts.next().unwrap());
        format!(
            r#"{{"id":"{id}","state":"{state}","away":"{a}","home":"{h}","away_score":{away},"home_score":{home},"period":3,"clock":"4:12"}}"#
        )
    }

    fn results(games: &[(&str, Winner)]) -> Results {
        Results {
            format: FORMAT.to_string(),
            generated_at: "2026-12-20T12:00:00Z".to_string(),
            season: 2026,
            games: games
                .iter()
                .map(|(id, winner)| {
                    let mut parts = id.split('_').skip(2);
                    Final {
                        id: (*id).to_string(),
                        away: parts.next().unwrap().to_string(),
                        home: parts.next().unwrap().to_string(),
                        winner: *winner,
                    }
                })
                .collect(),
        }
    }

    #[test]
    fn names_the_seed_if_the_scores_hold() {
        let r = results(&[("2026_01_GB_CHI", Winner::Home)]);
        let f = feed(&game("2026_16_CHI_DET", "in_progress", 17, 10));
        let s = shown(&f, &r, "CHI", 2026, now_plus(8.0)).unwrap();
        assert_eq!(
            s.line,
            "As it stands, the Bears would be the 1 seed in the NFC, at 2-0."
        );
        assert_eq!(s.seeds.len(), 7);
        assert_eq!(s.seeds[0], ("Bears".to_string(), "2-0".to_string(), true));
        assert!(
            s.note
                .starts_with("An estimate, from live scores updated 8 seconds ago:")
        );
    }

    #[test]
    fn says_when_the_team_would_miss_the_playoffs() {
        let f = feed(
            &[
                game("2026_16_CHI_DET", "in_progress", 0, 10),
                game("2026_16_ARI_SF", "halftime", 0, 7),
                game("2026_16_ATL_NO", "in_progress", 0, 7),
                game("2026_16_CAR_TB", "in_progress", 0, 7),
                game("2026_16_DAL_PHI", "in_progress", 0, 7),
                game("2026_16_NYG_WAS", "in_progress", 0, 7),
                game("2026_16_LA_SEA", "in_progress", 0, 7),
                game("2026_16_MIN_GB", "in_progress", 0, 7),
            ]
            .join(","),
        );
        let s = shown(&f, &results(&[]), "CHI", 2026, now_plus(5.0)).unwrap();
        assert_eq!(
            s.line,
            "As it stands, the Bears would miss the playoffs, at 0-1."
        );
        assert!(s.seeds.iter().all(|(_, _, mine)| !mine));
    }

    #[test]
    fn shows_nothing_without_a_fresh_game_on() {
        let r = results(&[]);
        // Only a final: nothing is on.
        let f = feed(&game("2026_16_CHI_DET", "final", 3, 10));
        assert!(shown(&f, &r, "CHI", 2026, now_plus(5.0)).is_none());
        // A game on, but its score is over 2 minutes old.
        let f = feed(&game("2026_16_CHI_DET", "in_progress", 3, 10));
        assert!(shown(&f, &r, "CHI", 2026, now_plus(150.0)).is_none());
        // Another season's results.
        assert!(shown(&f, &r, "CHI", 2027, now_plus(5.0)).is_none());
    }

    #[test]
    fn a_final_counts_beside_the_games_on_and_ties_say_so() {
        let f = feed(
            &[
                game("2026_16_CHI_DET", "in_progress", 7, 7),
                game("2026_16_GB_MIN", "final", 3, 10),
            ]
            .join(","),
        );
        let s = shown(&f, &results(&[]), "CHI", 2026, now_plus(5.0)).unwrap();
        assert!(s.line.ends_with("at 0-0-1."), "{}", s.line);
        assert_eq!(s.seeds[0].0, "Vikings");
    }
}
