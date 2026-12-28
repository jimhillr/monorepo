//! ISS-008: a `fix` whose text says people who use a live product can be
//! harmed today has `priority: user-hazard`, so it never waits in the
//! backlog (standards/docs/issue-management.md, "User hazards come first").
//! A word list can't tell a live hazard from one nobody can meet yet, so an
//! issue may say why it isn't live in `not_live`.

use crate::issues::{Issue, USER_HAZARD};

/// Words that name a hazard to the people who use what we run. Lowercase,
/// with straight apostrophes and single spaces, the way [`plain`] writes text.
const WORDS: &[&str] = &[
    "live exposure",
    "users at risk",
    "users at hazard",
    "visitors at risk",
    "learners at risk",
    "children at risk",
    "people at risk",
    "user's sign-in",
    "user's account",
    "user's data",
    "user's token",
    "collect their token",
    "visitor's data",
    "learner's data",
    "child's data",
    "children's data",
    "another user's",
    "another person's",
    "someone else's",
    "without consent",
    "without their consent",
    "without asking them",
];

/// `text` in lowercase, with line breaks and curly apostrophes flattened.
fn plain(text: &str) -> String {
    text.replace('\u{2019}', "'")
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first words in `text` that name a hazard to users.
pub fn named(text: &str) -> Option<&'static str> {
    let text = plain(text);
    WORDS.iter().copied().find(|w| text.contains(w))
}

/// What ISS-008 says about one issue, if anything.
fn error(issue: &Issue) -> Option<String> {
    if issue.is_human() {
        return None;
    }
    let hazard = issue.priority == USER_HAZARD;
    match issue.not_live.as_deref() {
        Some("") => Some("'not_live' must say why nobody can be harmed today".into()),
        Some(_) if hazard => Some(format!(
            "'not_live' says nobody can be harmed today, so 'priority' can't be {USER_HAZARD}"
        )),
        Some(_) => None,
        None if hazard || issue.kind != "fix" => None,
        None => named(&issue.body).map(|words| {
            format!(
                "says \"{words}\": give it 'priority: {USER_HAZARD}', or say in 'not_live' why nobody can be harmed today"
            )
        }),
    }
}

/// ISS-008 for every issue.
pub fn errors(all: &[Issue]) -> Vec<String> {
    all.iter()
        .filter_map(|i| error(i).map(|e| format!("{}: {e}", i.path)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issues;

    fn issue(path: &str, front: &str, body: &str) -> Issue {
        let text = format!("---\n{front}\nadded: 2026-12-28\n---\n\n{body}\n");
        issues::parse(path, &text).expect("front matter")
    }

    const LIVE: &str = "Any preview can receive a real user\u{2019}s\nsign-in.";

    #[test]
    fn a_fix_that_names_a_hazard_needs_the_level() {
        for level in ["priority", "backlog", "polish"] {
            let i = issue(
                "a/issues/x.md",
                &format!("kind: fix\npriority: {level}"),
                LIVE,
            );
            let errors = errors(&[i]);
            assert_eq!(errors.len(), 1, "{level}");
            assert!(errors[0].starts_with("a/issues/x.md: says \"user's sign-in\""));
        }
        let i = issue("a/issues/x.md", "kind: fix\npriority: user-hazard", LIVE);
        assert!(errors(&[i]).is_empty());
    }

    #[test]
    fn other_issues_pass() {
        let todo = issue("a/issues/t.md", "kind: todo\npriority: backlog", LIVE);
        let human = issue("issues/human/h.md", "kind: fix", LIVE);
        let plain = issue(
            "a/issues/p.md",
            "kind: fix\npriority: backlog",
            "The week header overlaps on phones.",
        );
        assert!(errors(&[todo, human, plain]).is_empty());
    }

    #[test]
    fn not_live_says_why() {
        let with = |level: &str, why: &str| {
            let front = format!("kind: fix\npriority: {level}\nnot_live: {why}");
            errors(&[issue("a/issues/x.md", &front, LIVE)])
        };
        assert!(with("backlog", "\"No product uses it yet\"").is_empty());
        assert!(with("backlog", "")[0].contains("must say why"));
        assert!(with("user-hazard", "Off")[0].contains("can't be user-hazard"));
    }
}
