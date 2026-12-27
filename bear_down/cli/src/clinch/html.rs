//! The section as the web app first draws it (`Clinch` in
//! `web/src/clinch.rs`): what is certain, above any odds.

use std::fmt::Write as _;

use super::entry::{Clinch, GoalEntry};
use super::ways::StrengthEntry;
use crate::prerender::escape;

/// The whole section.
pub fn section(clinch: &Clinch) -> String {
    let mut html = String::from(
        "<div class=\"clinch\"><h3 class=\"ds-eyebrow clinch-head\">What's certain</h3><ul class=\"clinch-goals\">",
    );
    for entry in &clinch.goals {
        html += &goal(entry);
    }
    html += "</ul>";
    if let Some(rule) = &clinch.rule {
        let _ = write!(
            html,
            "<details class=\"clinch-rule\"><summary>What the numbers mean</summary><p>{}",
            escape(rule)
        );
        if let Some(url) = &clinch.rule_url {
            let _ = write!(
                html,
                " <a href=\"{}\" rel=\"noopener\">What is a magic number?</a>",
                escape(url)
            );
        }
        html += "</p></details>";
    }
    html += "</div>";
    html
}

/// One row, a line with all its details behind one tap when it has any.
fn goal(entry: &GoalEntry) -> String {
    let value = entry.number.map_or_else(
        || escape(&entry.value),
        |number| {
            let value = escape(&entry.value);
            format!(
                "<span aria-hidden=\"true\">\u{1fa84} {number}</span><span class=\"sr-only\">{value}</span>"
            )
        },
    );
    let more = entry.more.as_ref().map_or_else(String::new, |more| {
        format!(" <span class=\"clinch-other\">{}</span>", escape(more))
    });
    let line = format!(
        "<span class=\"clinch-title\">{}</span> <span class=\"clinch-short\">{}</span> <strong class=\"clinch-value\">{value}</strong>{more}",
        escape(&entry.title),
        escape(&entry.short),
    );
    let details = details(entry);
    let row = if details.is_empty() {
        format!("<p class=\"clinch-line\">{line}</p>")
    } else {
        format!(
            "<details class=\"clinch-more\"><summary class=\"clinch-line\">{line}</summary>{details}</details>"
        )
    };
    format!(
        "<li class=\"clinch-goal\" data-state=\"{}\">{row}</li>",
        entry.state
    )
}

fn details(entry: &GoalEntry) -> String {
    let mut html = String::new();
    for line in &entry.lines {
        let _ = write!(html, "<p>{}</p>", escape(line));
    }
    if !entry.every.is_empty() {
        html += "<ul class=\"clinch-ways\">";
        for way in &entry.every {
            let _ = write!(html, "<li><strong>{}</strong>", escape(&way.title));
            if let Some(why) = &way.why {
                let _ = write!(html, " <span>{}</span>", escape(why));
            }
            html += &strength(&way.strength, VICTORY);
            html += "</li>";
        }
        html += "</ul>";
    }
    if let Some(maybe) = &entry.maybe {
        let _ = write!(
            html,
            "<p>{}:</p><ul class=\"clinch-ways\">",
            escape(&maybe.title)
        );
        for (index, way) in maybe.ways.iter().enumerate() {
            let _ = write!(html, "<li><strong>{}</strong>", escape(way));
            let table = |tables: &[Vec<StrengthEntry>], of| {
                let teams = tables.get(index);
                teams.map_or_else(String::new, |teams| strength(teams, of))
            };
            html += &table(&maybe.strength, VICTORY);
            if let Some(level) = maybe.level.get(index).filter(|level| !level.is_empty()) {
                let _ = write!(
                    html,
                    "<span class=\"clinch-level\">{}</span>",
                    escape(level)
                );
            }
            html += &table(&maybe.strength_of_schedule, SCHEDULE);
            html += "</li>";
        }
        html += "</ul>";
        if let Some(schedule) = &maybe.schedule {
            let _ = write!(html, "<p>{}</p>", escape(schedule));
        }
    }
    if !entry.ways.is_empty() {
        let _ = write!(
            html,
            "<p>{}:</p><ul class=\"clinch-ways\">",
            escape(&entry.ways_title)
        );
        for way in &entry.ways {
            let _ = write!(html, "<li>{}</li>", escape(way));
        }
        html += "</ul>";
    }
    if let Some(note) = &entry.note {
        let _ = write!(html, "<p>{}</p>", escape(note));
    }
    html
}

/// What a table's numbers are.
const VICTORY: &str = "Strength of victory";
const SCHEDULE: &str = "Strength of schedule";

/// Where two teams' strength of victory (or of schedule) is and can still
/// end.
fn strength(teams: &[StrengthEntry], of: &str) -> String {
    if teams.is_empty() {
        return String::new();
    }
    let mut html = format!(
        "<table class=\"clinch-strength\"><thead><tr><th>{of}</th><th>Now</th><th>Lowest</th><th>Highest</th></tr></thead><tbody>",
    );
    for entry in teams {
        let _ = write!(
            html,
            "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td></tr>",
            escape(&entry.team),
            escape(&entry.now),
            escape(&entry.low),
            escape(&entry.high)
        );
    }
    html += "</tbody></table>";
    html
}
