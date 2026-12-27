//! The section as the web app first draws it (`Clinch` in
//! `web/src/clinch.rs`): what is certain, above any odds.

use std::fmt::Write as _;

use super::entry::{Clinch, GoalEntry};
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
        let _ = write!(html, "<p class=\"clinch-rule\">{}", escape(rule));
        if let Some(url) = &clinch.rule_url {
            let _ = write!(
                html,
                " <a href=\"{}\" rel=\"noopener\">What is a magic number?</a>",
                escape(url)
            );
        }
        html += "</p>";
    }
    html += "</div>";
    html
}

fn goal(entry: &GoalEntry) -> String {
    let mut html = format!(
        "<li class=\"clinch-goal\" data-state=\"{}\"><p class=\"clinch-line\"><span class=\"clinch-title\">{}</span> <strong class=\"clinch-value\">{}</strong></p>",
        entry.state,
        escape(&entry.title),
        escape(&entry.value),
    );
    for line in &entry.lines {
        let _ = write!(html, "<p class=\"clinch-note\">{}</p>", escape(line));
    }
    if !entry.ways.is_empty() {
        let _ = write!(
            html,
            "<details class=\"clinch-ways\"><summary>{}</summary><ul>",
            escape(&entry.ways_title)
        );
        for way in &entry.ways {
            let _ = write!(html, "<li>{}</li>", escape(way));
        }
        html += "</ul></details>";
    }
    if !entry.choices.is_empty() {
        html += "<ul class=\"clinch-choices\">";
        for choice in &entry.choices {
            let _ = write!(html, "<li>{}</li>", escape(choice));
        }
        html += "</ul>";
    }
    for path in &entry.paths {
        let _ = write!(
            html,
            "<details class=\"clinch-path\"><summary>{}</summary><ul>",
            escape(&path.title)
        );
        for result in &path.results {
            let _ = write!(
                html,
                "<li><span>{}</span> <span class=\"clinch-when\">{}</span></li>",
                escape(&result.text),
                escape(&result.when)
            );
        }
        html += "</ul>";
        if let Some(why) = &path.why {
            let _ = write!(html, "<p class=\"clinch-why\">{}</p>", escape(why));
        }
        html += "</details>";
    }
    if let Some(maybe) = &entry.maybe {
        let _ = write!(
            html,
            "<details class=\"clinch-path clinch-maybe\"><summary>{}</summary><ul>",
            escape(&maybe.title)
        );
        for way in &maybe.ways {
            let _ = write!(html, "<li>{}</li>", escape(way));
        }
        html += "</ul></details>";
    }
    html += "</li>";
    html
}
