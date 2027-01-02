//! `bear_down matchups`: the Matchups pages (BEAR-027). `/matchups/<team>`
//! says, for every other team, whether the two can still meet in the
//! playoffs, in which round, and which seeds get them there, each with one
//! way the regular season can end on those seeds. `/matchups` links to
//! every team's page.
//!
//! The answers are `bear_down_clinch::meet`'s: results, the games left and
//! the NFL's tiebreakers, with no odds or ratings (decision 0028). A way
//! shown was played through the standings code, and "can't happen" is said
//! only with a proof. The pages open with four weeks of the regular season
//! left (Jim, 2026-12-28) and say so before that. Once the seeds are set they
//! follow the bracket, after each playoff game (`matchups/playoffs.rs`).
//!
//! Static HTML in the app's look (`chrome.rs`): it reads with JavaScript
//! off (WEB-201) and links nothing off the site. When the games file can't
//! be read the pages say so and the build goes on (decision 0018, rule 2).
//!
//! `bear_down matchups [--site <dir>] [--games <path or URL>]` writes
//! `<site>/matchups.html` and `<site>/matchups/<team>.html`, after
//! `bear_down page --site`, which writes the stylesheet they link.

use std::fmt::Write as _;
use std::path::Path;
use std::time::SystemTime;

use anyhow::{Context, bail};
use bear_down_clinch::Field;
use bear_down_clinch::meet::{
    Answer, Meeting, Round, Scenario, Table, Verdict, Why, Work, expected, meetings,
};
use bear_down_clinch::rules::played;
use bear_down_core::kickoff::moment_label;
use bear_down_core::names::{self, name};
use bear_down_core::nav::Place;
use bear_down_core::{Conference, Outcome, Season, Team};

use crate::chrome::{Content, newer_script};
use crate::prerender::escape;
use crate::standings;
use crate::why::{list, nickname, other_conference, possessive, the};

mod bracket;
mod playoffs;

use playoffs::Playoffs;

/// Where the pages are served: `/matchups` and `/matchups/<team>`.
pub const PATH: &str = "/matchups";

/// The pages open once this many weeks of the regular season are left.
const MOST_WEEKS_LEFT: u8 = 4;

const DESCRIPTION: &str = "Which teams each NFL team can still meet in the playoffs, in which round, and the seeds that get them there, from results and tiebreakers alone.";

/// The `matchups` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    site: String,
    games: String,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        site: ".".to_string(),
        games: crate::GAMES_URL.to_string(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--site" => parsed.site = value()?,
            "--games" => parsed.games = value()?,
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down matchups [--site <dir>] [--games <path or URL>]"
            ),
        }
    }
    Ok(parsed)
}

/// What the pages have to say.
pub enum Matchups {
    /// The season's games couldn't be read or ranked.
    Unavailable,
    /// More than [`MOST_WEEKS_LEFT`] weeks are left: the pages open once
    /// this week has been played.
    Early {
        opens_after_week: u8,
    },
    /// The seeds are set, and the page follows the playoffs.
    Playoffs(Box<Playoffs>),
    /// The regular season is over, but we can't say who has which seed.
    Over,
    Open(Box<Open>),
}

/// The answers, while the pages are open.
pub struct Open {
    field: Field,
    table: Table,
}

impl Matchups {
    /// The answers for `season` as it stands.
    pub fn new(season: &Season<'_>) -> Matchups {
        let Ok(field) = Field::new(season) else {
            return Matchups::Unavailable;
        };
        if field.left.is_empty() {
            return Playoffs::new(&field, season).map_or(Matchups::Over, |playoffs| {
                Matchups::Playoffs(Box::new(playoffs))
            });
        }
        let (Some(week), Some(last)) = (field.week, field.left.iter().map(|g| g.week).max()) else {
            return Matchups::Over;
        };
        if last - week >= MOST_WEEKS_LEFT {
            return Matchups::Early {
                opens_after_week: last - MOST_WEEKS_LEFT,
            };
        }
        let table = Table::search(&field, Work::BUILD);
        Matchups::Open(Box::new(Open { field, table }))
    }
}

/// Writes every page. It fails only when it can't write.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let built_at = crate::rfc3339(SystemTime::now());
    let schedule = crate::read_games(&args.games)
        .and_then(|text| crate::schedule::parse(&text))
        .map_err(|error| eprintln!("bear_down: matchups without the schedule: {error:#}"))
        .ok();
    let season = schedule.as_ref().and_then(|s| s.latest_season());
    let matchups = season.as_ref().map_or(Matchups::Unavailable, Matchups::new);
    if let Matchups::Open(open) = &matchups {
        eprintln!(
            "bear_down: matchups: {} ways the {} games left can go played{}",
            open.table.played,
            open.field.left.len(),
            if open.table.every_finish {
                ", which is all of them"
            } else {
                ""
            }
        );
    }
    // Any answers the live Worker has beat none.
    let newer_than = match &matchups {
        Matchups::Unavailable => "",
        _ => &built_at,
    };
    let site = Path::new(&args.site);
    let dir = site.join("matchups");
    std::fs::create_dir_all(&dir).with_context(|| format!("couldn't make {}", dir.display()))?;
    for (abbr, content) in contents(&matchups, season.as_ref(), &built_at) {
        let path = abbr.map_or_else(
            || site.join("matchups.html"),
            |abbr| dir.join(format!("{abbr}.html")),
        );
        let html = shell(abbr, &content, &scripts(abbr, &content, newer_than));
        std::fs::write(&path, html)
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    eprintln!(
        "bear_down: wrote matchups.html and {} team pages to {}",
        names::ALL.len(),
        site.display()
    );
    Ok(())
}

/// What the odds Container answers for these pages (`compute/pages.rs`).
///
/// # Errors
///
/// When nflverse's games can't be read or ranked: the live Worker then keeps
/// the pages it has.
pub fn latest(games: &str, built_at: &str) -> anyhow::Result<Vec<(Option<&'static str>, Content)>> {
    let schedule = crate::schedule::parse(&crate::read_games(games)?)?;
    let season = schedule.latest_season().context("games.csv has no games")?;
    let matchups = Matchups::new(&season);
    if matches!(matchups, Matchups::Unavailable) {
        bail!("the season couldn't be ranked");
    }
    Ok(contents(&matchups, Some(&season), built_at))
}

/// What `/matchups` and every `/matchups/<team>` say, as of `built_at`
/// (RFC 3339 UTC), by team; `None` is `/matchups`. While the answers can
/// still change, each says when it should have the next final.
pub fn contents(
    matchups: &Matchups,
    season: Option<&Season<'_>>,
    built_at: &str,
) -> Vec<(Option<&'static str>, Content)> {
    let open = !matches!(
        matchups,
        Matchups::Unavailable | Matchups::Early { .. } | Matchups::Over
    );
    let next = season.filter(|_| open).and_then(|season| {
        season
            .games()
            .iter()
            .filter(|game| !game.is_played())
            .min_by_key(|game| (game.gameday, game.gametime))
    });
    let behind = next.map_or_else(String::new, |game| {
        standings::behind_note(game, built_at, "matchups")
    });
    let teams = names::ALL
        .into_iter()
        .map(|abbr| (Some(abbr), team_content(matchups, abbr, built_at)));
    std::iter::once((None, league_content(matchups)))
        .chain(teams)
        .map(|(abbr, mut content)| {
            // Under the heading, where the standings have theirs.
            content.body = content
                .body
                .replacen("</h1>\n", &format!("</h1>\n{behind}"), 1);
            (abbr, content)
        })
        .collect()
}

/// The scripts on `abbr`'s page, or on `/matchups`: one takes newer answers
/// than `built_at`'s from the live Worker, and one shows the note on a final
/// that should be here.
fn scripts(abbr: Option<&str>, content: &Content, built_at: &str) -> String {
    let stale = if content.body.contains("data-stale-after") {
        standings::stale_script()
    } else {
        String::new()
    };
    let from = format!("/api{}", Place::Matchups.href(abbr));
    stale + &newer_script(&from, built_at)
}

/// The whole page of `abbr`'s team, or `/matchups`, with `scripts` last.
fn shell(abbr: Option<&str>, content: &Content, scripts: &str) -> String {
    let description = abbr.map_or_else(
        || DESCRIPTION.to_string(),
        |abbr| {
            format!(
                "Which teams the {} can still meet in the playoffs, in which round, and the seeds that get them there.",
                escape(name(abbr))
            )
        },
    );
    crate::chrome::page(
        &Place::Matchups.href(abbr),
        Some(Place::Matchups),
        abbr,
        &content.title,
        &description,
        &format!("{}{scripts}", content.body),
    )
}

/// `/matchups` as it reads with script off.
#[cfg(test)]
pub fn league(matchups: &Matchups) -> String {
    shell(None, &league_content(matchups), "")
}

/// `/matchups/<team>` as it reads with script off.
#[cfg(test)]
pub fn team(matchups: &Matchups, abbr: &str, built_at: &str) -> String {
    shell(Some(abbr), &team_content(matchups, abbr, built_at), "")
}

/// `/matchups`: what the pages are, and every team.
fn league_content(matchups: &Matchups) -> Content {
    let title = "Playoff matchups";
    let mut body = format!(
        "<h1>{title}</h1>\n<p>Can your team still meet a certain team in the playoffs? Pick your team to see who, in which round, and the seeds that get them there.</p>\n"
    );
    body += &closed(matchups, None);
    if let Matchups::Playoffs(playoffs) = matchups {
        body += &playoffs.league();
    }
    body += "<h2>Pick a team</h2>\n<ul class=\"team-links\">\n";
    for abbr in names::ALL {
        let _ = writeln!(
            body,
            "<li><a href=\"{PATH}/{abbr}\">{}</a></li>",
            escape(name(abbr))
        );
    }
    body += "</ul>\n";
    Content {
        title: title.to_string(),
        body,
    }
}

/// What the pages say while they have no answers; nothing while open.
fn closed(matchups: &Matchups, ours: Option<&str>) -> String {
    let standings = bear_down_core::nav::keep_team(crate::standings::PATH, ours);
    match matchups {
        Matchups::Unavailable => "<p>We couldn't read this season's results at the last build. The matchups return with the next build.</p>\n".to_string(),
        Matchups::Early { opens_after_week } => format!(
            "<p>This opens after week {opens_after_week}, with four weeks of the regular season left. Before that, too much can still happen to list.</p>\n"
        ),
        Matchups::Over => format!(
            "<p>The regular season is over and the seeds are set. The playoff field is on <a href=\"{standings}\">Standings</a>.</p>\n"
        ),
        Matchups::Open(_) | Matchups::Playoffs(_) => String::new(),
    }
}

/// `/matchups/<team>`: who `abbr`'s team can meet.
fn team_content(matchups: &Matchups, abbr: &str, built_at: &str) -> Content {
    let nick = escape(names::nickname(abbr));
    let title = format!("Who can the {nick} meet in the playoffs?");
    let mut body = format!("<h1>{title}</h1>\n");
    body += &closed(matchups, Some(abbr));
    if let (Matchups::Open(open), Some(ours)) = (matchups, Team::from_abbr(abbr)) {
        body += &open.sections(ours, built_at);
    }
    if let (Matchups::Playoffs(playoffs), Some(ours)) = (matchups, Team::from_abbr(abbr)) {
        body += &playoffs.sections(ours, built_at);
    }
    let _ = writeln!(
        body,
        "<p><a href=\"{}\">Every team's matchups</a></p>",
        bear_down_core::nav::keep_team(PATH, Some(abbr))
    );
    Content { title, body }
}

impl Open {
    fn sections(&self, ours: Team, built_at: &str) -> String {
        let answer = |theirs: Team| (theirs, self.table.answer(&self.field, ours, theirs));
        let own = ours.conference();
        let near: Vec<(Team, Answer)> = by_name(own).filter(|&t| t != ours).map(answer).collect();
        let far: Vec<(Team, Answer)> = by_name(other_conference(own)).map(answer).collect();
        let out = |(_, answer): &(Team, Answer)| {
            answer
                .rounds
                .iter()
                .any(|(_, verdict)| *verdict == Verdict::Cannot(Why::Out(ours)))
        };
        if near.iter().chain(&far).all(out) {
            return format!(
                "<p>{} are out of the playoffs, so there is no one left to meet.</p>\n{}",
                capital(&the(ours)),
                self.source(built_at)
            );
        }
        let mut html = String::from(
            "<p>Tap a team. The seeds decide who plays in the wild card round. Later rounds also take playoff wins, listed with each pair of seeds. Each pair comes with one way the season can end on it; there are often more. \"By record\" means the team with the better record today wins, or the home team when the two are level.</p>\n",
        );
        let _ = writeln!(html, "<h2>{own} teams</h2>");
        html += &self.group(ours, &near);
        let _ = writeln!(
            html,
            "<h2>{} teams: only in the Super Bowl</h2>\n<p>Both have to make the playoffs, and each has to win its conference.</p>",
            other_conference(own)
        );
        html += &self.group(ours, &far);
        html + &self.source(built_at)
    }

    /// One conference's teams: those `ours` can meet, each folded, then the
    /// rest in a sentence each.
    fn group(&self, ours: Team, answers: &[(Team, Answer)]) -> String {
        let mut html = String::new();
        let mut already = Vec::new();
        for (theirs, answer) in answers.iter().filter(|(_, answer)| answer.can()) {
            if answer.scenarios.is_empty() {
                already.push(the(*theirs));
            } else {
                html += &self.opponent(ours, *theirs, answer);
            }
        }
        if !already.is_empty() {
            let _ = writeln!(
                html,
                "<p><strong>Can meet, and both are already in the playoffs:</strong> {}.</p>",
                list(&already)
            );
        }
        let open: Vec<String> = answers
            .iter()
            .filter(|(_, answer)| !answer.can() && !answer.cannot())
            .map(|(theirs, _)| the(*theirs))
            .collect();
        if !open.is_empty() {
            let _ = writeln!(
                html,
                "<p><strong>Not known:</strong> {}. We found no way, and no proof that there is none.</p>",
                list(&open)
            );
        }
        let cannot: Vec<&(Team, Answer)> = answers.iter().filter(|(_, a)| a.cannot()).collect();
        if !cannot.is_empty() {
            let gone: Vec<String> = cannot
                .iter()
                .filter(|(theirs, answer)| answer.rounds[0].1 == Verdict::Cannot(Why::Out(*theirs)))
                .map(|(theirs, _)| the(*theirs))
                .collect();
            let other: Vec<String> = cannot
                .iter()
                .filter(|(theirs, answer)| answer.rounds[0].1 != Verdict::Cannot(Why::Out(*theirs)))
                .map(|(theirs, _)| the(*theirs))
                .collect();
            let mut parts = Vec::new();
            if !gone.is_empty() {
                parts.push(format!("{} (out of the playoffs)", list(&gone)));
            }
            if !other.is_empty() {
                let why = if self.table.every_finish {
                    "in none of the ways the games left can go"
                } else {
                    "no seeds the two can still end on lead to a game"
                };
                parts.push(format!("{} ({why})", list(&other)));
            }
            let _ = writeln!(
                html,
                "<p><strong>Can't meet:</strong> {}.</p>",
                parts.join("; ")
            );
        }
        html
    }

    /// One team `ours` can meet: the rounds, then every pair of seeds.
    fn opponent(&self, ours: Team, theirs: Team, answer: &Answer) -> String {
        let conference = ours.conference();
        let can: Vec<&str> = answer
            .rounds
            .iter()
            .filter(|(_, verdict)| *verdict == Verdict::Can)
            .map(|(round, _)| short_name(*round, conference))
            .collect();
        let can = if conference == theirs.conference() {
            capital(&can.join(", "))
        } else {
            "If both get in".to_string()
        };
        let mut html = format!(
            "<details class=\"report-game\" id=\"{id}\"><summary><h3>{name}</h3> <span class=\"when\">{can}</span></summary>\n<div class=\"report-body\">\n",
            id = theirs.abbr().to_ascii_lowercase(),
            name = escape(name(theirs.abbr())),
        );
        if !answer.rounds.iter().all(|(_, v)| *v == Verdict::Can) {
            html += "<ul>\n";
            for (round, verdict) in &answer.rounds {
                let _ = writeln!(
                    html,
                    "<li><strong>{}:</strong> {}.</li>",
                    capital(round_name(*round, conference)),
                    self.verdict(*verdict)
                );
            }
            html += "</ul>\n";
        }
        for scenario in &answer.scenarios {
            if conference == theirs.conference() {
                html += &self.scenario(ours, theirs, scenario);
            } else {
                let _ = writeln!(
                    html,
                    "<p>One way the season ends with both in the playoffs, {} as the No. {} seed and {} as the No. {} seed:</p>",
                    the(ours),
                    scenario.ours,
                    the(theirs),
                    scenario.theirs
                );
                html += &self.finish(ours, theirs, scenario);
            }
        }
        html + "</div></details>\n"
    }

    fn verdict(&self, verdict: Verdict) -> String {
        match verdict {
            Verdict::Can => "can happen".to_string(),
            Verdict::Cannot(Why::Out(team)) => {
                format!("can't happen, {} are out of the playoffs", the(team))
            }
            Verdict::Cannot(Why::Seeds) => {
                "can't happen, no seeds the two can still end on lead to it".to_string()
            }
            Verdict::Cannot(Why::EveryFinish) => format!(
                "can't happen, in none of the {} ways the games left can go",
                count(self.table.played)
            ),
            Verdict::NotKnown => {
                "not known. We found no way, and no proof that there is none".to_string()
            }
        }
    }

    /// One pair of seeds: the rounds it leads to, what the playoffs then
    /// have to do, and a way the season ends on it.
    fn scenario(&self, ours: Team, theirs: Team, scenario: &Scenario) -> String {
        let conference = ours.conference();
        let (us, them) = (nickname(ours), nickname(theirs));
        let last = bear_down_clinch::field::DIVISION_SEEDS + self.field.wild_cards;
        let found = meetings(last, scenario.ours, scenario.theirs);
        let rounds: Vec<&str> = found
            .iter()
            .map(|meeting| short_name(meeting.round, conference))
            .collect();
        let mut html = format!(
            "<details class=\"seeding\"><summary><span>{us} No. {}, {them} No. {} <span class=\"when\">{}</span></span></summary>\n<ul>\n",
            scenario.ours,
            scenario.theirs,
            rounds.join(" or ")
        );
        for meeting in &found {
            let _ = writeln!(html, "<li>{}</li>", takes(meeting, ours, theirs, scenario));
        }
        html += "</ul>\n<p>One way the season ends on these seeds:</p>\n";
        html += &self.finish(ours, theirs, scenario);
        html + "</details>\n"
    }

    /// One finish: what each of the two does in it, then the other games.
    fn finish(&self, ours: Team, theirs: Team, scenario: &Scenario) -> String {
        let mut html = String::from("<ul>\n");
        let standings = played(&self.field, |index| scenario.finish[index]);
        for team in [ours, theirs] {
            let record = standings.record(team);
            let ties = if record.ties == 0 {
                String::new()
            } else {
                format!("-{}", record.ties)
            };
            let games: Vec<String> = self
                .field
                .left
                .iter()
                .zip(&scenario.finish)
                .filter(|(game, _)| game.has(team))
                .map(|(game, &result)| {
                    let rival = the(game.opponent(team));
                    if game.win(team) == result {
                        format!("beat {rival}")
                    } else {
                        format!("lose to {rival}")
                    }
                })
                .collect();
            let how = if games.is_empty() {
                String::new()
            } else {
                format!(": {}", list(&games))
            };
            let _ = writeln!(
                html,
                "<li>{} finish {}-{}{ties}{how}.</li>",
                capital(&the(team)),
                record.wins,
                record.losses
            );
        }
        html += "</ul>\n";
        html + &self.others(ours, theirs, &scenario.finish)
    }

    /// The results this finish needs from the games neither team plays in:
    /// the ones that aren't a win for the team with the better record.
    fn others(&self, ours: Team, theirs: Team, finish: &[Outcome]) -> String {
        let mut upsets = Vec::new();
        let mut rest = 0;
        for (index, (game, &result)) in self.field.left.iter().zip(finish).enumerate() {
            if game.has(ours) || game.has(theirs) {
                continue;
            }
            if expected(&self.field, index) == Some(result) {
                rest += 1;
                continue;
            }
            let (winner, loser) = if result == Outcome::HomeWin {
                (game.home, game.away)
            } else {
                (game.away, game.home)
            };
            upsets.push(format!("{} beat {}", the(winner), the(loser)));
        }
        match (upsets.is_empty(), rest) {
            (true, 0) => String::new(),
            (true, _) => "<p>Every other game goes by record.</p>\n".to_string(),
            (false, 0) => format!("<p>Elsewhere, {}.</p>\n", list(&upsets)),
            (false, _) => format!(
                "<p>Elsewhere, {}. The rest go by record.</p>\n",
                list(&upsets)
            ),
        }
    }

    /// What the answers rest on.
    fn source(&self, built_at: &str) -> String {
        let tried = if self.table.every_finish {
            format!(
                "Every one of the {} ways the games left can go was played",
                count(self.table.played)
            )
        } else {
            format!(
                "{} ways the games left can go were tried",
                count(self.table.played)
            )
        };
        format!(
            "<p class=\"source\">Worked out by Bear Down from nflverse results, the {} games left and the NFL's tiebreakers, with no odds or ratings; built {}. {tried}, taking no game left to end in a tie. Each way shown was then checked with the standings rules. \"Can't\" is said only with a proof.</p>\n",
            self.field.left.len(),
            moment_label(built_at)
        )
    }
}

/// What a round takes once the seeds are set, as a sentence.
fn takes(meeting: &Meeting, ours: Team, theirs: Team, scenario: &Scenario) -> String {
    let conference = ours.conference();
    let round = capital(round_name(meeting.round, conference));
    // The better seed is at home.
    let site = if scenario.ours < scenario.theirs {
        format!("at {} home", possessive(ours))
    } else {
        format!("at {} home", possessive(theirs))
    };
    let seed = |seed: usize| {
        if seed == scenario.ours {
            the(ours)
        } else if seed == scenario.theirs {
            the(theirs)
        } else {
            format!("the No. {seed} seed")
        }
    };
    let wins: Vec<String> = meeting
        .wins
        .iter()
        .map(|&(winner, loser)| {
            let verb = if winner == scenario.ours || winner == scenario.theirs {
                "beat"
            } else {
                "beats"
            };
            format!("{} {verb} {}", seed(winner), seed(loser))
        })
        .collect();
    let first = if wins.is_empty() {
        String::new()
    } else {
        format!(" In the wild card round, {}.", list(&wins))
    };
    match meeting.round {
        Round::WildCard => format!("{round}, {site}. The seeds alone set this game."),
        Round::Divisional => format!("{round}, {site}.{first}"),
        Round::Championship => {
            let apart = if meeting.enough {
                ""
            } else {
                " They also have to be kept apart in the divisional round, where the best seed left plays the worst."
            };
            format!("{round}, {site}.{first} Then both win in the divisional round.{apart}")
        }
        Round::SuperBowl => format!("{round}."),
    }
}

/// A round's name inside a sentence.
fn round_name(round: Round, conference: Conference) -> &'static str {
    match (round, conference) {
        (Round::WildCard, _) => "wild card round",
        (Round::Divisional, _) => "divisional round",
        (Round::Championship, Conference::Afc) => "AFC championship",
        (Round::Championship, Conference::Nfc) => "NFC championship",
        (Round::SuperBowl, _) => "Super Bowl",
    }
}

/// A round's name in a list of rounds.
fn short_name(round: Round, conference: Conference) -> &'static str {
    match round {
        Round::WildCard => "wild card",
        Round::Divisional => "divisional",
        Round::Championship | Round::SuperBowl => round_name(round, conference),
    }
}

/// A conference's teams in the order of their full names.
fn by_name(conference: Conference) -> impl Iterator<Item = Team> {
    names::ALL
        .into_iter()
        .filter_map(Team::from_abbr)
        .filter(move |team| team.conference() == conference)
}

/// The phrase with its first letter in upper case.
fn capital(phrase: &str) -> String {
    let mut chars = phrase.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A count with commas: 1,048,576.
fn count(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod between_deploys_tests;

#[cfg(test)]
mod tests;
