//! The rows as they come out of the database, and the notes they make.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use super::wire::{Note, Practice, Reply, State};
use crate::whats_new::Marks;

/// How `blue_eel_feedback.kind` names a note on a letter.
pub const LETTER: &str = "letter";

/// And a note on the practice.
pub const PRACTICE: &str = "practice";

#[derive(Debug, Deserialize)]
pub struct FeedbackRow {
    pub id: String,
    pub version: String,
    pub aligned: i64,
    pub letter: String,
    pub tags: String,
    pub body: String,
    pub author_sub: String,
    pub author_name: String,
    pub at: i64,
    pub state: String,
    pub done_in: Option<String>,
    pub keep_out_of_repo: i64,
    pub practice: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReplyRow {
    pub feedback_id: String,
    pub body: String,
    pub author_sub: String,
    pub author_name: String,
    pub at: i64,
}

/// The notes from `notes`, each with its replies from `replies` (which come
/// oldest first), with `marks` on what is new. `moved` holds the IDs of the
/// notes someone else moved since.
#[must_use]
pub fn notes(
    notes: Vec<FeedbackRow>,
    replies: Vec<ReplyRow>,
    moved: &HashSet<String>,
    marks: &Marks<'_>,
) -> Vec<Note> {
    let mut by_note: HashMap<String, Vec<Reply>> = HashMap::new();
    for reply in replies {
        by_note.entry(reply.feedback_id).or_default().push(Reply {
            new: marks.is_new(&reply.author_sub, reply.at),
            text: reply.body,
            author: reply.author_name,
            at: seconds(reply.at),
        });
    }
    notes
        .into_iter()
        .map(|row| Note {
            replies: by_note.remove(&row.id).unwrap_or_default(),
            new: marks.is_new(&row.author_sub, row.at),
            moved: marks.own(&row.author_sub) && moved.contains(&row.id),
            id: row.id,
            version: row.version,
            aligned: row.aligned != 0,
            letter: row.letter,
            tags: row
                .tags
                .split(',')
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
                .collect(),
            text: row.body,
            author: row.author_name,
            at: seconds(row.at),
            state: State::parse(&row.state),
            done_in: row.done_in,
            keep_out_of_repo: row.keep_out_of_repo != 0,
            practice: setup(row.practice.as_deref()),
        })
        .collect()
}

/// The setup kept as `json`; `None` when there is none.
#[must_use]
pub fn setup(json: Option<&str>) -> Option<Practice> {
    json.and_then(|j| serde_json::from_str(j).ok())
}

fn seconds(at: i64) -> u64 {
    u64::try_from(at).unwrap_or(0)
}
