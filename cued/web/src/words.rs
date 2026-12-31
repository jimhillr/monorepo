//! What Cued says, worked out from what the Worker answered.

use chrono::NaiveDate;
use cued_core::Day;
use cued_core::suggestion::State;
use cued_wire::{
    Card, EpisodeLine, Mark, Progress, Standing, TheirTitle, TitleId, What, Why, WithPartner,
};

/// `Dec 31, 2026`.
pub fn day(day: Day) -> String {
    let text = day.to_string();
    text.parse::<NaiveDate>()
        .map_or(text, |date| date.format("%b %-d, %Y").to_string())
}

/// `Dec 31, 2026, 6:13 AM`, where the person is.
pub fn moment(ms: u64) -> String {
    let at = i64::try_from(ms).ok();
    let at = at.and_then(chrono::DateTime::from_timestamp_millis);
    at.map_or_default(|at| {
        let here = at.with_timezone(&chrono::Local);
        here.format("%b %-d, %Y, %-I:%M %p").to_string()
    })
}

pub fn kind(id: TitleId) -> &'static str {
    match id {
        TitleId::Show(_) => "Show",
        TitleId::Film(_) => "Movie",
    }
}

/// `Show, 2014`, which tells two titles of one name apart.
pub fn kind_and_year(card: &Card) -> String {
    match card.year {
        Some(year) => format!("{}, {year}", kind(card.id)),
        None => kind(card.id).into(),
    }
}

pub fn progress(progress: Progress) -> String {
    let Progress { watched, released } = progress;
    let episodes = if released == 1 { "episode" } else { "episodes" };
    match watched {
        0 => format!("{released} {episodes}"),
        all if all == released => format!("All {released} {episodes} watched"),
        some => format!("{some} of {released} {episodes} watched"),
    }
}

/// `4 and 5`, `3, 4 and 5`.
fn numbers(numbers: &[u32]) -> String {
    let mut all: Vec<String> = numbers.iter().map(ToString::to_string).collect();
    match all.pop() {
        Some(last) if all.is_empty() => last,
        Some(last) => format!("{} and {last}", all.join(", ")),
        None => String::new(),
    }
}

/// `Seasons 4 and 5 left`.
pub fn seasons_left(seasons: &[u32]) -> String {
    let word = if seasons.len() == 1 {
        "Season"
    } else {
        "Seasons"
    };
    format!("{word} {} left", numbers(seasons))
}

/// `season 4, episode 1`.
fn place(season: u32, episode: &EpisodeLine) -> String {
    match episode.number {
        Some(number) => format!("season {season}, episode {number}"),
        None => format!("season {season}, “{}”", episode.name),
    }
}

pub fn why(why: &Why) -> String {
    match why {
        Why::Show {
            next,
            season,
            seasons_left: left,
        } => format!("{}. Next: {}.", seasons_left(left), place(*season, next)),
        Why::Series { series } => format!("Left in {series}."),
    }
}

/// What a tap did, for the line that offers to undo it.
pub fn done(card: &Card, mark: &Mark, why: Option<&Why>) -> String {
    let name = match (mark.what, why) {
        (What::Episode { .. }, Some(Why::Show { next, season, .. })) => {
            format!("{}, {}", card.title, place(*season, next))
        }
        _ => card.title.clone(),
    };
    if mark.watched {
        format!("Marked as watched: {name}.")
    } else {
        format!("No longer marked as watched: {name}.")
    }
}

/// A title on the partner's watchlist.
pub fn their_progress(title: &TheirTitle) -> String {
    let kind = kind_and_year(&title.card);
    match title.progress {
        Some(done) if done.watched > 0 => format!("{kind}. {}", progress(done)),
        _ => kind,
    }
}

/// A title the partner watched.
pub fn their_history(title: &TheirTitle) -> String {
    let what = match title.progress {
        Some(done) if done.watched == 0 => "Specials only".into(),
        Some(done) => progress(done),
        None => kind_and_year(&title.card),
    };
    match title.on {
        Some(on) => format!("{what}. Last on {}", day(on)),
        None => what,
    }
}

/// What a title is to the partner.
pub fn with_partner(with: &WithPartner) -> String {
    let theirs = match with.theirs {
        Standing::Listed => "Your partner has it on their list",
        Standing::Watched => "Your partner has watched it",
        Standing::Neither if with.offered => "Your partner suggests this",
        Standing::Neither => "Your partner doesn't have it on their list",
    };
    let mut words = format!("{theirs}.");
    if let Some(done) = with
        .progress
        .filter(|done| done.watched > 0 && with.theirs != Standing::Watched)
    {
        words = format!("{words} {} by them.", progress(done));
    }
    if let (Standing::Neither, Some(state)) = (with.theirs, with.sent) {
        let sent = match state {
            State::Waiting => "You suggested it, and they haven't answered yet.",
            State::Accepted => "They accepted it when you suggested it.",
            State::Rejected => "They rejected it when you suggested it. You can suggest it again.",
        };
        words = format!("{words} {sent}");
    }
    words
}

/// What a screen reader says after `Partner` in the header.
pub fn waiting(count: usize) -> String {
    let word = if count == 1 {
        "suggestion"
    } else {
        "suggestions"
    };
    format!(", {count} {word} waiting")
}

pub fn suggestion(state: State) -> &'static str {
    match state {
        State::Waiting => "Waiting",
        State::Accepted => "Accepted",
        State::Rejected => "Rejected",
    }
}

/// `TVmaze didn't answer, so shows may be missing.`
pub fn unanswered(sources: &[String]) -> Option<String> {
    let missing = match sources {
        [] => return None,
        [one] if one == "TVmaze" => "shows",
        [one] if one == "Wikidata" => "movies",
        _ => "shows and movies",
    };
    let names = sources.join(" and ");
    Some(format!(
        "{names} didn't answer, so {missing} may be missing. Try again in a minute."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{black_sails, episode};

    #[test]
    fn a_day_reads_as_people_write_it() {
        let day_ = Day::new(2026, 3, 9).ok().map(day);
        assert_eq!(day_.as_deref(), Some("Mar 9, 2026"));
    }

    #[test]
    fn progress_counts_released_episodes() {
        let say = |watched, released| progress(Progress { watched, released });
        assert_eq!(say(0, 38), "38 episodes");
        assert_eq!(say(0, 1), "1 episode");
        assert_eq!(say(3, 38), "3 of 38 episodes watched");
        assert_eq!(say(38, 38), "All 38 episodes watched");
    }

    #[test]
    fn cued_005_a_show_names_the_seasons_left_and_the_next_episode() {
        let rest = Why::Show {
            next: episode(1, true, false),
            season: 4,
            seasons_left: vec![4, 5],
        };
        assert_eq!(
            why(&rest),
            "Seasons 4 and 5 left. Next: season 4, episode 1."
        );
        assert_eq!(seasons_left(&[3]), "Season 3 left");
        assert_eq!(seasons_left(&[3, 4, 5]), "Seasons 3, 4 and 5 left");
        let next = What::Episode {
            show: cued_core::ShowId(2913),
            episode: cued_core::EpisodeId(1),
        };
        let mark = Mark {
            what: next,
            watched: true,
            go_ahead: false,
        };
        assert_eq!(
            done(&black_sails(), &mark, Some(&rest)),
            "Marked as watched: Black Sails, season 4, episode 1."
        );
    }

    #[test]
    fn cued_002_a_silent_source_is_named_with_what_may_be_missing() {
        assert_eq!(unanswered(&[]), None);
        let tvmaze = unanswered(&["TVmaze".into()]).unwrap_or_default();
        assert!(tvmaze.starts_with("TVmaze didn't answer, so shows may be missing."));
        let both = unanswered(&["TVmaze".into(), "Wikidata".into()]).unwrap_or_default();
        assert!(both.contains("shows and movies"), "{both}");
    }
}
