//! Dishes that have to be started long before dinner: a brine, a marinade or
//! an overnight rest.
//!
//! A recipe file says so with `Start Ahead: 8 hours`, the least time the dish
//! waits before the cook can go on. The recipe page, the week's plan and the
//! book turn it into words here, and [`longest_wait`] finds the steps that
//! need the line, so a test can refuse a recipe that leaves it out.

use chrono::NaiveDate;

use crate::Recipe;

/// A wait this long or longer, in minutes, doesn't fit in an evening, so the
/// recipe has to say so up front: 4 hours.
pub const MINUTES_TO_WARN: u32 = 4 * 60;

/// What "overnight" counts as, in minutes: 8 hours.
const OVERNIGHT: u32 = 8 * 60;

/// Words that mean the food waits with nobody cooking it. A braise or a slow
/// cooker isn't one: its hours are in the recipe's cook time.
const WAITING: [&str; 7] = [
    "refrigerat",
    "fridge",
    "chill",
    "marinat",
    "brine",
    "soak",
    "overnight",
];

/// When to start, for a reader of the recipe: `Start the night before, or at
/// least 4 hours before you cook`.
#[must_use]
pub fn advice(minutes: u32) -> String {
    let hours = minutes.div_ceil(60);
    if minutes < OVERNIGHT {
        format!("Start the night before, or at least {hours} hours before you cook")
    } else {
        format!("Start the night before, at least {hours} hours before you cook")
    }
}

/// When to start a dinner planned for `date`: `Start Friday night` for a
/// Saturday, or `Start the night before` when the plan has no dates.
#[must_use]
pub fn night_before(date: Option<NaiveDate>) -> String {
    date.and_then(|date| date.pred_opt()).map_or_else(
        || "Start the night before".to_string(),
        |eve| format!("Start {} night", eve.format("%A")),
    )
}

/// What is wrong with the recipe's `Start Ahead:` line, if anything: a step
/// that waits [`MINUTES_TO_WARN`] or more needs one at least that long.
#[must_use]
pub fn problem(recipe: &Recipe) -> Option<String> {
    let wait = longest_wait(recipe).filter(|wait| *wait >= MINUTES_TO_WARN)?;
    let hours = wait.div_ceil(60);
    match recipe.start_ahead_minutes {
        None => Some(format!(
            "a step waits {hours} hours but there is no \"Start Ahead:\" line"
        )),
        Some(stated) if stated < wait => Some(format!(
            "a step waits {hours} hours but \"Start Ahead:\" says less"
        )),
        Some(_) => None,
    }
}

/// The longest time, in minutes, that a step makes the cook wait for a
/// marinade, a brine or the fridge, or `None` when no step does.
#[must_use]
pub fn longest_wait(recipe: &Recipe) -> Option<u32> {
    recipe
        .instructions
        .iter()
        .flat_map(|step| step.split(". ").flat_map(|sentence| sentence.split(';')))
        .filter_map(shortest_wait)
        .max()
}

/// The least a clause asks the cook to wait, so "at least 1 hour, or
/// overnight" is 1 hour. `None` when it names no wait or no time.
fn shortest_wait(clause: &str) -> Option<u32> {
    let clause = clause.to_lowercase().replace(['-', '–'], " to ");
    if !WAITING.iter().any(|word| clause.contains(word)) {
        return None;
    }
    let words: Vec<&str> = clause
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .collect();
    (0..words.len())
        .filter_map(|i| match words[i] {
            "overnight" => Some(OVERNIGHT),
            "hour" | "hours" => Some(amount_before(&words[..i], 60)?),
            "minute" | "minutes" => Some(amount_before(&words[..i], 1)?),
            _ => None,
        })
        .min()
}

/// The amount `words` end with, in minutes of `unit` each, taking the low end
/// of a range: `8 to 24` is 8 and `2 1/2` is two and a half.
fn amount_before(words: &[&str], unit: u32) -> Option<u32> {
    let (most, used) = amount(words, unit)?;
    let rest = &words[..words.len() - used];
    match rest.split_last() {
        Some((&("to" | "or"), low)) => amount(low, unit).map(|(least, _)| least).or(Some(most)),
        _ => Some(most),
    }
}

/// The number `words` end with, in minutes, and how many words it took.
fn amount(words: &[&str], unit: u32) -> Option<(u32, usize)> {
    let (last, rest) = words.split_last()?;
    let Some((top, bottom)) = last.split_once('/') else {
        return number(last).map(|n| (n.saturating_mul(unit), 1));
    };
    let part = number(top)?
        .saturating_mul(unit)
        .checked_div(number(bottom)?)?;
    match rest.last().and_then(|whole| number(whole)) {
        Some(whole) => Some((whole.saturating_mul(unit).saturating_add(part), 2)),
        None => Some((part, 1)),
    }
}

/// A whole number, in figures or a word a recipe would use.
fn number(word: &str) -> Option<u32> {
    const WORDS: [(&str, u32); 8] = [
        ("an", 1),
        ("one", 1),
        ("two", 2),
        ("three", 3),
        ("four", 4),
        ("six", 6),
        ("eight", 8),
        ("twelve", 12),
    ];
    word.parse().ok().or_else(|| {
        WORDS
            .iter()
            .find_map(|(name, n)| (*name == word).then_some(*n))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(steps: &[&str], start_ahead: Option<u32>) -> Recipe {
        let mut recipe = Recipe::new("day-1".into(), "Test".into());
        recipe.instructions = steps.iter().map(ToString::to_string).collect();
        recipe.start_ahead_minutes = start_ahead;
        recipe
    }

    #[test]
    fn a_wait_is_the_least_a_step_allows() {
        for (step, minutes) in [
            ("Coat the chicken and chill 4 hours or overnight.", 240),
            (
                "Submerge the chops in the brine and refrigerate 8 to 24 hours.",
                480,
            ),
            ("Marinate for 6-8 hours.", 360),
            ("Cover and refrigerate overnight.", 480),
            ("Chill at least four hours.", 240),
            (
                "Marinate for at least 1 hour or overnight in the fridge.",
                60,
            ),
            ("Press in the fridge for 30 minutes, or up to 6 hours.", 30),
            ("Chill 2 1/2 hours.", 150),
            ("Chill 1/2 hour.", 30),
            ("Soak 10 minutes. Chill overnight.", 480),
        ] {
            assert_eq!(
                longest_wait(&recipe(&[step], None)),
                Some(minutes),
                "{step}"
            );
        }
    }

    #[test]
    fn cooking_time_is_not_a_wait() {
        for step in [
            "Cover and cook on low for 8 hours, until the pork pulls apart.",
            "Marinate the beef; braise 5 hours.",
            "Chill until firm.",
            "Chill for hours.",
        ] {
            assert_eq!(longest_wait(&recipe(&[step], None)), None, "{step}");
        }
    }

    #[test]
    fn a_long_wait_needs_a_line_at_least_as_long() {
        let steps = ["Chill 4 hours or overnight.", "Grill."];
        assert!(problem(&recipe(&steps, None)).is_some_and(|p| p.contains("no \"Start Ahead:\"")));
        assert!(problem(&recipe(&steps, Some(60))).is_some_and(|p| p.contains("says less")));
        assert_eq!(problem(&recipe(&steps, Some(240))), None);
        assert_eq!(problem(&recipe(&["Chill 1 hour."], None)), None);
    }

    #[test]
    fn advice_offers_the_same_day_only_when_it_can_work() {
        assert_eq!(
            advice(240),
            "Start the night before, or at least 4 hours before you cook"
        );
        assert_eq!(
            advice(480),
            "Start the night before, at least 8 hours before you cook"
        );
    }

    #[test]
    fn the_plan_names_the_night() {
        let saturday = NaiveDate::from_ymd_opt(2027, 1, 2);
        assert_eq!(night_before(saturday), "Start Friday night");
        let monday = NaiveDate::from_ymd_opt(2027, 1, 4);
        assert_eq!(night_before(monday), "Start Sunday night");
        assert_eq!(night_before(None), "Start the night before");
    }
}
