//! What the domain expert persona finds to look at: a few notes, one with
//! a reply, and three labeled tracings. All of it is made up here and
//! written by the tester's own sample account, so it goes when that
//! account's rows do. The tracings are Blue Eel's own letters, not anyone's
//! drawing, and each must pass the check an upload does.
//!
//! No history rows: nobody added, moved or uploaded these.

use product_db::{Delete, Insert, Op, Write};
use serde_json::{Value, json};
use sparkhill_tracing::labelled::{Label, LabelledTracing, Wrong};
use sparkhill_tracing::letters::LetterSet;
use sparkhill_tracing::letters::demonstration_json;

use super::id;
use crate::feedback::rows::{LETTER, PRACTICE};
use crate::feedback::tables::{FEEDBACK, REPLIES};
use crate::feedback::wire::State;
use crate::guardians::at;
use crate::tracings::tables::TRACINGS;
use crate::tracings::{check, rows};

/// Who the sample notes say they are from.
const AUTHOR: &str = "Sample expert";

const HOUR: u64 = 60 * 60;
const DAY: u64 = 24 * HOUR;

/// How far apart a sample tracing's points are, in milliseconds.
const POINT_MS: usize = 16;

/// One sample note.
struct SampleNote {
    letter: &'static str,
    tags: &'static str,
    body: &'static str,
    state: State,
    /// How long before the start it was written.
    ago: u64,
    /// Whether it is about the practice rather than the letter.
    practice: bool,
    reply: Option<&'static str>,
}

const NOTES: [SampleNote; 3] = [
    SampleNote {
        letter: "a",
        tags: "shape",
        body: "Sample note: the round part of the a could close a little sooner.",
        state: State::Open,
        ago: HOUR,
        practice: false,
        reply: None,
    },
    SampleNote {
        letter: "b",
        tags: "order,start point",
        body: "Sample note: the b should start at the top of its stem.",
        state: State::TakenUp,
        ago: 2 * DAY,
        practice: false,
        reply: Some("Sample reply: agreed, and the h too."),
    },
    SampleNote {
        letter: "hi",
        tags: "hints",
        body: "Sample note: the hint went away before I had read it.",
        state: State::Open,
        ago: 3 * DAY,
        practice: true,
        reply: None,
    },
];

/// The letters traced, and how the sample expert labeled each.
const TRACED: [(&str, Label); 3] = [
    ("a", Label::Right),
    ("b", Label::Right),
    ("o", Label::Wrong(Wrong::Direction)),
];

/// The deletes that make room for a fresh load: every note, reply and
/// tracing of `sub`, a sample account.
pub(super) fn clear(sub: &str) -> [Write; 3] {
    [
        (&FEEDBACK, "author_sub"),
        (&REPLIES, "author_sub"),
        (&TRACINGS, "uploaded_by"),
    ]
    .map(|(table, owner)| Delete::rows(table).filter(owner, Op::Eq, sub).into())
}

/// The sample notes, reply and tracings of `sub`, a sample account, for a
/// persona started at `now`.
pub(super) fn load(sub: &str, now: u64) -> Vec<Write> {
    let mut writes = notes(sub, now);
    for (n, (letter, label)) in TRACED.into_iter().enumerate() {
        let Some(mut checked) = tracing(letter, label).and_then(|f| check::file(&f).ok()) else {
            continue;
        };
        // An upload's ID is its file's hash, the same for every tester.
        checked.id = id(sub, &format!("tracing {n}"));
        let [row, _history, score] = rows(&checked, sub, at(now.saturating_sub(DAY)));
        writes.extend([row, score]);
    }
    writes
}

fn notes(sub: &str, now: u64) -> Vec<Write> {
    let version = LetterSet::LATEST.as_str();
    let mut writes = Vec::new();
    for (n, note) in NOTES.iter().enumerate() {
        let note_id = id(sub, &format!("note {n}"));
        let written = now.saturating_sub(note.ago);
        let setup = json!({
            "modes": {"letters": version},
            "on_screen": note.letter,
            "width": "medium",
            "input": "touch",
        });
        writes.push(
            Insert::row(&FEEDBACK)
                .value("id", note_id.as_str())
                .value("version", version)
                .value("aligned", false)
                .value("letter", note.letter)
                .value("tags", note.tags)
                .value("body", note.body)
                .value("author_sub", sub)
                .value("author_name", AUTHOR)
                .value("at", at(written))
                .value("state", note.state.as_str())
                .value("done_in", None::<String>)
                .value("keep_out_of_repo", false)
                .value("kind", if note.practice { PRACTICE } else { LETTER })
                .value("practice", note.practice.then(|| setup.to_string()))
                .into(),
        );
        if let Some(reply) = note.reply {
            writes.push(
                Insert::row(&REPLIES)
                    .value("id", id(sub, &format!("reply {n}")))
                    .value("feedback_id", note_id.as_str())
                    .value("body", reply)
                    .value("author_sub", sub)
                    .value("author_name", AUTHOR)
                    .value("at", at(written + HOUR))
                    .into(),
            );
        }
    }
    writes
}

/// `letter` as Blue Eel draws it in its latest lettering, saved as a tracing
/// labeled `label`; one drawn in the wrong direction runs backwards.
fn tracing(letter: &str, label: Label) -> Option<String> {
    let mut recording: Value =
        serde_json::from_str(&demonstration_json(LetterSet::LATEST, letter)?).ok()?;
    let path = recording.get_mut("path")?.as_array_mut()?;
    if label == Label::Wrong(Wrong::Direction) {
        path.reverse();
        for point in path.iter_mut() {
            let turned = match point.get("type").and_then(Value::as_str) {
                Some("start") => "end",
                Some("end") => "start",
                _ => continue,
            };
            point["type"] = turned.into();
        }
    }
    for (n, point) in path.iter_mut().enumerate() {
        point["t"] = (n * POINT_MS).into();
    }
    let tracing = LabelledTracing::new(letter, "Tracing", label, &recording.to_string())?
        .with_lettering(LetterSet::LATEST.version());
    serde_json::to_string(&tracing).ok()
}
