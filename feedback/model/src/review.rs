//! The staff review toolbar's comments and the `feedback.jsonl` line
//! format ([eval engine plan](../../../evals/docs/plans/2026-11-eval-engine.md#in-app-feedback-pin-a-comment-to-the-thing-itself)).
//!
//! `<project>/evals/feedback.jsonl` holds one JSON object per line, each
//! with a `type`: a pinned `comment`, a `reply` or a `resolve` on one, and
//! pane's `rating` and `dispute` actions. Product owners and engineers
//! write these through pane; no product build carries this code's senders.

use serde::{Deserialize, Serialize};

use crate::anchor::Anchor;
use crate::{Error, check};

/// The most characters in a comment or a reply.
pub const MAX_TEXT: usize = 2000;

/// The most console errors a comment keeps.
pub const MAX_ERRORS: usize = 20;

const MAX_ERROR: usize = 500;
const MAX_NAME: usize = 40;

/// What a pin says about the thing it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Bug,
    Idea,
    NotMet,
    LooksGood,
}

/// Which build a comment was left on, from the page's `jimhillr-build`
/// tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Build {
    /// The commit SHA, 7 to 40 hex digits.
    pub commit: String,
    /// The deploy's id.
    pub deploy: String,
}

/// A pin left on a page, with what an agent needs to reproduce it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comment {
    /// `fb-YYYYMMDD-HHMM-<suffix>`, unique in the project.
    pub id: String,
    pub at: String,
    pub by: String,
    pub project: String,
    pub kind: Kind,
    /// The requirement it is about, such as `COOK-001`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requirement: Option<String>,
    pub text: String,
    pub build: Build,
    pub anchor: Anchor,
    /// `feedback/<id>.webp`, next to the `feedback.jsonl` file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<String>,
    /// The page's last console errors, newest last.
    #[serde(default)]
    pub errors: Vec<String>,
}

/// A reply on a comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reply {
    /// The comment's id.
    pub id: String,
    pub at: String,
    pub by: String,
    pub text: String,
    /// The pull request that answers it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr: Option<u32>,
}

/// A comment closed, usually by the pull request that fixed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resolve {
    pub id: String,
    pub at: String,
    pub by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr: Option<u32>,
}

/// Pane's Rate action on a requirement, for the current production deploy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Met,
    NotMet,
    NotSure,
}

/// A rating of one requirement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rating {
    pub at: String,
    pub by: String,
    pub requirement: String,
    pub deploy: String,
    pub rating: Verdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Pane's Dispute action: "this eval is wrong".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dispute {
    pub at: String,
    pub by: String,
    /// The eval's id in the project's `evals.toml`.
    pub eval: String,
    /// Why it is wrong.
    pub dispute: String,
}

/// One line of `feedback.jsonl`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Line {
    Comment(Box<Comment>),
    Reply(Reply),
    Resolve(Resolve),
    Rating(Rating),
    Dispute(Dispute),
}

impl Line {
    /// The line with every field checked.
    ///
    /// # Errors
    /// When a field breaks its rule.
    pub fn checked(self) -> Result<Self, Error> {
        Ok(match self {
            Line::Comment(comment) => Line::Comment(Box::new(comment.checked()?)),
            Line::Reply(reply) => Line::Reply(Reply {
                id: comment_id(&reply.id)?,
                at: check::utc("at", &reply.at)?,
                by: check::name("by", &reply.by, MAX_NAME)?,
                text: staff_text("text", &reply.text)?,
                pr: reply.pr,
            }),
            Line::Resolve(resolve) => Line::Resolve(Resolve {
                id: comment_id(&resolve.id)?,
                at: check::utc("at", &resolve.at)?,
                by: check::name("by", &resolve.by, MAX_NAME)?,
                pr: resolve.pr,
            }),
            Line::Rating(rating) => Line::Rating(Rating {
                at: check::utc("at", &rating.at)?,
                by: check::name("by", &rating.by, MAX_NAME)?,
                requirement: requirement(&rating.requirement)?,
                deploy: check::name("deploy", &rating.deploy, MAX_NAME)?,
                rating: rating.rating,
                note: rating
                    .note
                    .map(|note| staff_text("note", &note))
                    .transpose()?,
            }),
            Line::Dispute(dispute) => Line::Dispute(Dispute {
                at: check::utc("at", &dispute.at)?,
                by: check::name("by", &dispute.by, MAX_NAME)?,
                eval: check::name("eval", &dispute.eval, 64)?,
                dispute: staff_text("dispute", &dispute.dispute)?,
            }),
        })
    }

    /// The line as one line of JSON, without the newline.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

impl Comment {
    fn checked(self) -> Result<Self, Error> {
        let id = comment_id(&self.id)?;
        let screenshot = match self.screenshot {
            None => None,
            Some(path) if path == format!("feedback/{id}.webp") => Some(path),
            Some(_) => return Err(Error::field("screenshot", format!("feedback/{id}.webp"))),
        };
        if self.errors.len() > MAX_ERRORS {
            return Err(Error::field("errors", format!("at most {MAX_ERRORS}")));
        }
        Ok(Self {
            at: check::utc("at", &self.at)?,
            by: check::name("by", &self.by, MAX_NAME)?,
            project: check::name("project", &self.project, MAX_NAME)?,
            kind: self.kind,
            requirement: self.requirement.as_deref().map(requirement).transpose()?,
            text: staff_text("text", &self.text)?,
            build: Build {
                commit: commit(&self.build.commit)?,
                deploy: check::name("deploy", &self.build.deploy, MAX_NAME)?,
            },
            anchor: self.anchor.checked()?,
            screenshot,
            errors: self
                .errors
                .iter()
                .map(|error| error.chars().take(MAX_ERROR).collect())
                .collect(),
            id,
        })
    }
}

/// Reads a whole `feedback.jsonl` file, skipping blank lines.
///
/// # Errors
/// The first line that isn't a valid line, counted from 1.
pub fn parse_lines(text: &str) -> Result<Vec<Line>, Error> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str::<Line>(line)
                .map_err(|error| Error::Json(error.to_string()))
                .and_then(Line::checked)
                .map_err(|error| Error::Line {
                    line: index + 1,
                    error: Box::new(error),
                })
        })
        .collect()
}

/// A comment with its replies, and how it was resolved if it was.
#[derive(Debug, Clone, PartialEq)]
pub struct Thread {
    pub comment: Comment,
    pub replies: Vec<Reply>,
    pub resolved: Option<Resolve>,
}

impl Thread {
    /// Whether the pin still shows as open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.resolved.is_none()
    }
}

/// Gathers the comments in `lines`, in order, each with its replies and
/// resolve. Ratings and disputes are not threads and are skipped.
///
/// # Errors
/// A second comment with an id already used, or a reply or resolve for a
/// comment that isn't earlier in the file.
pub fn threads(lines: &[Line]) -> Result<Vec<Thread>, Error> {
    let mut threads: Vec<Thread> = Vec::new();
    for line in lines {
        match line {
            Line::Comment(comment) => {
                if threads.iter().any(|thread| thread.comment.id == comment.id) {
                    return Err(Error::field(
                        "id",
                        format!("unique, {} is used twice", comment.id),
                    ));
                }
                threads.push(Thread {
                    comment: (**comment).clone(),
                    replies: Vec::new(),
                    resolved: None,
                });
            }
            Line::Reply(reply) => find(&mut threads, &reply.id)?.replies.push(reply.clone()),
            Line::Resolve(resolve) => {
                find(&mut threads, &resolve.id)?.resolved = Some(resolve.clone());
            }
            Line::Rating(_) | Line::Dispute(_) => {}
        }
    }
    Ok(threads)
}

fn find<'a>(threads: &'a mut [Thread], id: &str) -> Result<&'a mut Thread, Error> {
    threads
        .iter_mut()
        .find(|thread| thread.comment.id == id)
        .ok_or_else(|| Error::field("id", format!("an earlier comment's id, not {id}")))
}

/// `fb-YYYYMMDD-HHMM-<suffix>`, the suffix 2 to 8 lowercase letters or
/// digits.
fn comment_id(id: &str) -> Result<String, Error> {
    let parts: Vec<&str> = id.split('-').collect();
    let digits =
        |part: &str, len: usize| part.len() == len && part.bytes().all(|b| b.is_ascii_digit());
    let ok = matches!(parts.as_slice(), ["fb", day, time, suffix]
        if digits(day, 8)
            && digits(time, 4)
            && (2..=8).contains(&suffix.len())
            && suffix.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
    if ok {
        Ok(id.to_string())
    } else {
        Err(Error::field("id", "like fb-20261202-1804-k3"))
    }
}

/// A requirement id such as `COOK-001`: capital letters, `-`, digits.
fn requirement(value: &str) -> Result<String, Error> {
    let ok = value.split_once('-').is_some_and(|(prefix, number)| {
        (2..=8).contains(&prefix.len())
            && prefix.bytes().all(|b| b.is_ascii_uppercase())
            && (1..=4).contains(&number.len())
            && number.bytes().all(|b| b.is_ascii_digit())
    });
    if ok {
        Ok(value.to_string())
    } else {
        Err(Error::field("requirement", "an id like COOK-001"))
    }
}

fn commit(value: &str) -> Result<String, Error> {
    if (7..=40).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(value.to_string())
    } else {
        Err(Error::field("commit", "7 to 40 hex digits"))
    }
}

/// Staff text is kept as written (it may quote a phone number shown on the
/// page), but must say something and fit.
fn staff_text(field: &'static str, value: &str) -> Result<String, Error> {
    let count = value.chars().count();
    if value.trim().is_empty() || count > MAX_TEXT {
        Err(Error::field(field, format!("1 to {MAX_TEXT} characters")))
    } else {
        Ok(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three lines from the eval engine plan, as written there.
    const PLAN: &str = r#"{"type":"comment","id":"fb-20261202-1804-k3","at":"2026-12-02T18:04:00Z","by":"jim","project":"cookbook","kind":"bug","requirement":"COOK-001","text":"Header overflows on my phone","build":{"commit":"abc1234","deploy":"123456"},"anchor":{"url":"/recipes/42","selector":"header > nav","text":"Shopping list","offset":[0.92,0.4],"viewport":[390,844]},"screenshot":"feedback/fb-20261202-1804-k3.webp","errors":[]}
{"type":"reply","id":"fb-20261202-1804-k3","at":"2026-12-03T09:10:00Z","by":"agent","text":"Fixed in #640","pr":640}
{"type":"resolve","id":"fb-20261202-1804-k3","at":"2026-12-03T09:10:00Z","by":"agent","pr":640}
"#;

    const RATINGS: &str = r#"{"type":"rating","at":"2026-12-02T18:04:00Z","by":"jim","requirement":"COOK-001","deploy":"123456","rating":"not_met","note":"Header overflows on my phone"}

{"type":"dispute","at":"2026-12-02T18:05:00Z","by":"jim","eval":"recipe-lcp","dispute":"threshold too strict for a cold cache"}"#;

    #[test]
    fn the_plans_lines_parse_and_write_back_the_same() {
        let lines = parse_lines(PLAN).unwrap();
        assert_eq!(lines.len(), 3);
        for (line, text) in lines.iter().zip(PLAN.lines()) {
            let again: Line = serde_json::from_str(&line.to_json()).unwrap();
            assert_eq!(&again, line, "{text}");
        }
        let Line::Comment(comment) = &lines[0] else {
            panic!("first line is a comment")
        };
        assert_eq!(comment.kind, Kind::Bug);
        assert_eq!(comment.anchor.selector, "header > nav");
    }

    #[test]
    fn ratings_and_disputes_share_the_file() {
        let lines = parse_lines(RATINGS).unwrap();
        assert!(matches!(
            &lines[0],
            Line::Rating(Rating {
                rating: Verdict::NotMet,
                ..
            })
        ));
        assert!(matches!(&lines[1], Line::Dispute(_)));
        assert_eq!(threads(&lines).unwrap(), Vec::new());
    }

    #[test]
    fn a_reply_and_resolve_close_the_thread() {
        let threads = threads(&parse_lines(PLAN).unwrap()).unwrap();
        assert_eq!(threads.len(), 1);
        assert_eq!(threads[0].replies.len(), 1);
        assert!(!threads[0].is_open());
        let open = super::threads(&parse_lines(PLAN.lines().next().unwrap()).unwrap()).unwrap();
        assert!(open[0].is_open());
    }

    #[test]
    fn a_bad_line_names_its_number() {
        let text = format!(
            "{PLAN}{{\"type\":\"rating\",\"at\":\"2026-12-02T18:04:00Z\",\"by\":\"jim\",\"requirement\":\"cook-1\",\"deploy\":\"1\",\"rating\":\"met\"}}\n"
        );
        let error = parse_lines(&text).unwrap_err();
        assert!(matches!(&error, Error::Line { line: 4, .. }), "{error}");
        assert!(error.to_string().contains("requirement"));
        let error = parse_lines("{\"type\":\"cheer\"}").unwrap_err();
        assert!(matches!(error, Error::Line { line: 1, .. }));
        let error = parse_lines("{\"type\":\"resolve\",\"id\":\"fb-20261202-1804-k3\",\"at\":\"2026-12-03T09:10:00Z\",\"by\":\"a\",\"extra\":1}").unwrap_err();
        assert!(error.to_string().contains("unknown field"), "{error}");
    }

    fn comment_line(change: impl FnOnce(&mut Comment)) -> Result<Line, Error> {
        let Line::Comment(mut comment) = parse_lines(PLAN).unwrap().remove(0) else {
            unreachable!()
        };
        change(&mut comment);
        Line::Comment(comment).checked()
    }

    #[test]
    fn comment_fields_are_checked() {
        assert!(comment_line(|_| {}).is_ok());
        assert!(comment_line(|c| c.id = "fb-2026-1804-k3".into()).is_err());
        assert!(comment_line(|c| c.id = "fb-20261202-1804-K3".into()).is_err());
        assert!(comment_line(|c| c.screenshot = Some("../../secrets.webp".into())).is_err());
        assert!(comment_line(|c| c.build.commit = "main".into()).is_err());
        assert!(comment_line(|c| c.text = " ".into()).is_err());
        assert!(comment_line(|c| c.errors = vec![String::new(); MAX_ERRORS + 1]).is_err());
        let long = comment_line(|c| c.errors = vec!["e".repeat(900)]).unwrap();
        let Line::Comment(long) = long else {
            unreachable!()
        };
        assert_eq!(long.errors[0].len(), MAX_ERROR);
        // Staff text is not scrubbed: it may quote what the page shows.
        let quoted =
            comment_line(|c| c.text = "Shows 312 555 1234 as the help line".into()).unwrap();
        assert!(quoted.to_json().contains("312 555 1234"));
    }

    #[test]
    fn replies_need_an_earlier_comment_and_ids_are_unique() {
        let reply_first: Vec<&str> = PLAN.lines().skip(1).collect();
        assert!(threads(&parse_lines(&reply_first.join("\n")).unwrap()).is_err());
        let first = PLAN.lines().next().unwrap();
        assert!(threads(&parse_lines(&format!("{first}\n{first}")).unwrap()).is_err());
    }
}
