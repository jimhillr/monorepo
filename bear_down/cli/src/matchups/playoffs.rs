//! Matchups once the seeds are set: who a team still in the playoffs can
//! meet, in which round, and which games have to go which way first, after
//! every playoff final. From results and the NFL's bracket alone
//! (`bracket.rs`), with no odds or ratings (decision 0028).

use std::fmt::Write as _;

use bear_down_clinch::Field;
use bear_down_clinch::field::DIVISION_SEEDS;
use bear_down_clinch::rules::{seed_range, unsettled};
use bear_down_core::kickoff::moment_label;
use bear_down_core::names::name;
use bear_down_core::{Conference, Game, GameType, Season, Team};

use super::bracket::{Bracket, Meeting, Need, ROUNDS, Win};
use super::{capital, round_name, short_name};
use crate::prerender::escape;
use crate::why::{list, other_conference, possessive, the};
use bear_down_clinch::meet::Round;

/// Both brackets, and the Super Bowl once it is played.
pub struct Playoffs {
    afc: Side,
    nfc: Side,
    games: Vec<Game>,
}

/// One conference: its playoff teams, the No. 1 seed first, and its bracket.
struct Side {
    teams: Vec<Team>,
    bracket: Bracket,
}

impl Side {
    fn new(field: &Field, season: &Season<'_>, conference: Conference) -> Option<Side> {
        let teams = field
            .standings
            .seeds(conference, field.wild_cards, &mut |_| 0);
        // A seed left to a coin toss, or to the points we don't count, could
        // be another team's.
        let open = |tie: &bear_down_core::Tiebreak| unsettled(tie, true);
        let sure = |(index, &team): (usize, &Team)| {
            seed_range(&field.standings, team, field.wild_cards, &open) == (index + 1, index + 1)
        };
        if !teams.iter().enumerate().all(sure) {
            return None;
        }
        // By team, since the games file has the old names of teams that moved.
        let seed = |abbr: &str| {
            let team = Team::from_abbr(abbr)?;
            Some(1 + teams.iter().position(|&other| other == team)?)
        };
        let in_it = |game: &&Game| {
            let team = Team::from_abbr(&game.home_team);
            team.is_some_and(|team| team.conference() == conference)
        };
        let done = season
            .playoffs()
            .filter(|game| game.is_played())
            .filter(in_it)
            .filter_map(|game| Some((round_index(game.game_type)?, game)))
            .map(|(round, game)| {
                Some(Win {
                    round,
                    winner: seed(game.winner()?)?,
                    loser: seed(game.loser()?)?,
                })
            })
            .collect::<Option<Vec<Win>>>()?;
        let bracket = Bracket::new(DIVISION_SEEDS + field.wild_cards, done)?;
        Some(Side { teams, bracket })
    }

    fn team(&self, seed: usize) -> Team {
        self.teams[seed - 1]
    }

    fn seed(&self, team: Team) -> Option<usize> {
        Some(1 + self.teams.iter().position(|&other| other == team)?)
    }

    fn alive(&self) -> Vec<Team> {
        let alive = self.bracket.alive();
        alive.into_iter().map(|seed| self.team(seed)).collect()
    }
}

impl Playoffs {
    /// The playoffs of a season whose regular season is over. `None` when a
    /// seed isn't certain from results and our tiebreakers, or a playoff
    /// game was played that our seeds don't lead to.
    pub fn new(field: &Field, season: &Season<'_>) -> Option<Playoffs> {
        Some(Playoffs {
            afc: Side::new(field, season, Conference::Afc)?,
            nfc: Side::new(field, season, Conference::Nfc)?,
            games: season.playoffs().cloned().collect(),
        })
    }

    fn side(&self, conference: Conference) -> &Side {
        match conference {
            Conference::Afc => &self.afc,
            Conference::Nfc => &self.nfc,
        }
    }

    /// "The Eagles beat the Chiefs in the Super Bowl, 40-22.", once it is
    /// played.
    fn champion(&self) -> Option<String> {
        let game = self
            .games
            .iter()
            .find(|game| game.game_type == GameType::SuperBowl)?;
        let winner = Team::from_abbr(game.winner()?)?;
        let loser = Team::from_abbr(game.loser()?)?;
        Some(format!(
            "{} beat {} in the Super Bowl, {}.",
            capital(&the(winner)),
            the(loser),
            points(game)?
        ))
    }

    /// What `/matchups` says above its list of teams.
    pub fn league(&self) -> String {
        if let Some(champion) = self.champion() {
            return format!("<p>The season is over. {champion}</p>\n");
        }
        let still = |conference| {
            let teams: Vec<String> = self
                .side(conference)
                .alive()
                .into_iter()
                .map(link)
                .collect();
            format!("<li><strong>{conference}:</strong> {}.</li>", list(&teams))
        };
        format!(
            "<p>The seeds are set. Still in the playoffs, best seed first:</p>\n<ul>\n{}\n{}\n</ul>\n",
            still(Conference::Afc),
            still(Conference::Nfc)
        )
    }

    /// What `ours`' page says under its heading.
    pub fn sections(&self, ours: Team, built_at: &str) -> String {
        let source = source(ours, built_at);
        let status = self.status(ours);
        let in_it = self.side(ours.conference()).alive().contains(&ours);
        if let Some(champion) = self.champion() {
            // The two that played in it have nothing to add.
            let own = if in_it { String::new() } else { status + " " };
            return format!("<p>{own}The season is over. {champion}</p>\n{source}");
        }
        let mut html = format!("<p>{status}</p>\n");
        if in_it {
            html += &self.conference(ours);
            html += &self.super_bowl(ours);
        }
        html + &source
    }

    /// Where `ours` stands, and its next game.
    fn status(&self, ours: Team) -> String {
        let conference = ours.conference();
        let side = self.side(conference);
        let us = capital(&the(ours));
        let Some(seed) = side.seed(ours) else {
            return format!("{us} didn't make the playoffs, so there is no one to meet.");
        };
        if let Some(lost) = self
            .games
            .iter()
            .filter(|game| game.game_type != GameType::SuperBowl)
            .find(|game| game.loser() == Some(ours.abbr()))
        {
            let to = lost.winner().and_then(Team::from_abbr).map(the);
            let round = round_index(lost.game_type)
                .map_or("playoffs", |round| round_name(rounds(round), conference));
            return format!(
                "{us} are out of the playoffs: they lost to {} in the {round}, {}.",
                to.unwrap_or_default(),
                points(lost).unwrap_or_default()
            );
        }
        let Some((round, rivals)) = side.bracket.next(seed) else {
            let theirs = self.side(other_conference(conference)).alive();
            let next = match theirs[..] {
                [rival] => format!("against {}", the(rival)),
                _ => format!("against the {} champion", other_conference(conference)),
            };
            return format!("{us} won the {conference}. Next: the Super Bowl, {next}.");
        };
        let round_named = round_name(rounds(round), conference);
        let next = match rivals[..] {
            [rival] => format!(
                "Next: {} in the {round_named}, {}.",
                the(side.team(rival)),
                self.place(ours, side.team(rival), seed < rival, round)
            ),
            _ => {
                let names: Vec<String> = rivals.iter().map(|&r| the(side.team(r))).collect();
                format!("Next: the {round_named}, against {}.", either(&names))
            }
        };
        let bye = if round == 1 && side.bracket.has_bye(seed) {
            " with the wild card round off"
        } else {
            ""
        };
        format!("{us} are the No. {seed} seed in the {conference}{bye}. {next}")
    }

    /// Where a game between `ours` and `theirs` is played: the better seed's
    /// home, unless the schedule has moved it.
    fn place(&self, ours: Team, theirs: Team, home: bool, round: usize) -> String {
        let listed = self.games.iter().find(|game| {
            round_index(game.game_type) == Some(round)
                && game.involves(ours.abbr())
                && game.involves(theirs.abbr())
        });
        if listed.is_some_and(|game| game.neutral_site) {
            return "at a neutral site".to_string();
        }
        format!("at {} home", possessive(if home { ours } else { theirs }))
    }

    /// The teams of its own conference `ours` can still meet, each folded.
    fn conference(&self, ours: Team) -> String {
        let conference = ours.conference();
        let side = self.side(conference);
        let rivals: Vec<Team> = side.alive().into_iter().filter(|&t| t != ours).collect();
        let Some(seed) = side.seed(ours).filter(|_| !rivals.is_empty()) else {
            return String::new();
        };
        let mut html = format!(
            "<h2>{conference} teams</h2>\n<p>Tap a team to see the round and what has to happen first.</p>\n"
        );
        for theirs in rivals {
            let Some(other) = side.seed(theirs) else {
                continue;
            };
            let found = side.bracket.meetings(seed, other);
            let when: Vec<&str> = found
                .iter()
                .map(|meeting| short_name(rounds(meeting.round), conference))
                .collect();
            let _ = writeln!(
                html,
                "<details class=\"report-game\" id=\"{id}\"><summary><h3>{name}</h3> <span class=\"when\">{when}</span></summary>\n<div class=\"report-body\">\n<ul>",
                id = theirs.abbr().to_ascii_lowercase(),
                name = escape(name(theirs.abbr())),
                when = capital(&when.join(" or ")),
            );
            for meeting in &found {
                let _ = writeln!(
                    html,
                    "<li><strong>{}</strong>, {}. {}</li>",
                    capital(round_name(rounds(meeting.round), conference)),
                    self.place(ours, theirs, seed < other, meeting.round),
                    takes(side, meeting, conference)
                );
            }
            html += "</ul>\n</div></details>\n";
        }
        let _ = writeln!(
            html,
            "<p>Every other {conference} team is out of the playoffs.</p>"
        );
        html
    }

    /// The teams `ours` could meet in the Super Bowl.
    fn super_bowl(&self, ours: Team) -> String {
        let far = other_conference(ours.conference());
        let theirs = self.side(far).alive();
        let won = self.side(ours.conference()).alive() == [ours];
        let line = match (&theirs[..], won) {
            // The line at the top has the game.
            ([_], true) => return String::new(),
            ([rival], false) => format!(
                "{} won the {far}. {} have to win the {} to meet them.",
                capital(&the(*rival)),
                capital(&the(ours)),
                ours.conference()
            ),
            (several, _) => {
                let names: Vec<String> = several.iter().copied().map(the).collect();
                let (would, who) = if won {
                    ("will", "whichever wins the conference")
                } else {
                    ("would", "and both teams have to win their conference first")
                };
                format!("It {would} be {}, {who}.", either(&names))
            }
        };
        format!(
            "<h2>{far} teams: only in the Super Bowl</h2>\n<p>{line}</p>\n<p>Every other {far} team is out of the playoffs.</p>\n"
        )
    }
}

/// What `meeting` still takes, as sentences.
fn takes(side: &Side, meeting: &Meeting, conference: Conference) -> String {
    if meeting.needs.is_empty() && meeting.enough {
        return "This game is set.".to_string();
    }
    let mut parts = Vec::new();
    for round in 0..ROUNDS {
        let wins: Vec<String> = meeting
            .needs
            .iter()
            .filter(|need| need.round == round)
            .map(|need| win(side, need))
            .collect();
        if !wins.is_empty() {
            parts.push(format!(
                "In the {}, {}.",
                round_name(rounds(round), conference),
                list(&wins)
            ));
        }
    }
    if !meeting.enough {
        parts.push("Other games have to fall right too.".to_string());
    }
    format!("It takes this: {}", parts.join(" "))
}

/// "the Bears beat the Packers", or "the Bears win" over whoever it is.
fn win(side: &Side, need: &Need) -> String {
    let winner = the(side.team(need.winner));
    need.loser.map_or_else(
        || format!("{winner} win"),
        |loser| format!("{winner} beat {}", the(side.team(loser))),
    )
}

/// "the Bears, the Lions or the Rams".
fn either(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} or {last}", first.join(", ")),
    }
}

/// The final score, the winner's points first.
fn points(game: &Game) -> Option<String> {
    let score = game.score?;
    let (high, low) = (score.home.max(score.away), score.home.min(score.away));
    Some(format!("{high}-{low}"))
}

fn link(team: Team) -> String {
    format!(
        "<a href=\"{}/{}\">{}</a>",
        super::PATH,
        team.abbr(),
        the(team)
    )
}

/// A conference round's place in the order they are played; `None` for the
/// Super Bowl and the regular season.
fn round_index(game_type: GameType) -> Option<usize> {
    match game_type {
        GameType::WildCard => Some(0),
        GameType::Divisional => Some(1),
        GameType::Conference => Some(2),
        GameType::Regular | GameType::SuperBowl => None,
    }
}

fn rounds(index: usize) -> Round {
    Round::CONFERENCE
        .get(index)
        .copied()
        .unwrap_or(Round::SuperBowl)
}

/// What the page rests on, and where the whole field is.
fn source(ours: Team, built_at: &str) -> String {
    format!(
        "<p class=\"source\">Worked out by Bear Down from nflverse results, the seeds and the NFL's rule that the best seed left plays the worst, with no odds or ratings; built {}. The playoff field is on <a href=\"{}\">Standings</a>.</p>\n",
        moment_label(built_at),
        bear_down_core::nav::keep_team(crate::standings::PATH, Some(ours.abbr()))
    )
}

#[cfg(test)]
mod tests;
