//! Programs in Blue Eel (sparkhill decision 0002 items 6 and 7, decision
//! 0008 item 6): which letters and words a learner practices, and which
//! technique. An educator (or a guardian) makes one on My students
//! (`pages/my_students.rs`), tries it at once, hands it out as a practice
//! link any guest device opens with no account (SPRK-008), and sets it on
//! the learners a guardian shared with them for programs. A guardian's
//! session form starts from the learner's program
//! (`pages/start_session.rs`), and the guardian can still change it there:
//! Blue Eel's defaults, then the program, then the device.
//!
//! The API Worker (`../blue_eel_manage_worker/src/programs.rs`) keeps
//! programs and decides who may set one. A practice link carries only the
//! letters, words and technique, never a program's name or a learner.

pub mod wire;

use dioxus::document::eval;
use wire::{PROGRAMS_PATH, Program, ProgramsAction, ProgramsPage};

use crate::Route;
use crate::learner_session::{Answer, call_path_js};

/// `GET` (no `action`) or `POST` one to [`PROGRAMS_PATH`] with `token`.
///
/// # Errors
///
/// The sentence to show when the Worker refused or couldn't be reached.
pub async fn send(token: &str, action: Option<&ProgramsAction>) -> Result<ProgramsPage, String> {
    let body = action.and_then(|a| serde_json::to_string(a).ok());
    let answer = Answer::parse(
        &eval(&call_path_js(PROGRAMS_PATH, token, body.as_deref()))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    read(answer.status, &answer.body)
}

/// What the Worker's `status` and `body` mean.
///
/// # Errors
///
/// The sentence to show.
pub fn read(status: i64, body: &str) -> Result<ProgramsPage, String> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| UNREADABLE.to_owned()),
        401 => Err("Your sign-in has run out. Sign in again.".to_owned()),
        503 if body.contains("aren't open") => Err(NOT_OPEN.to_owned()),
        -1 => Err(UNREADABLE.to_owned()),
        _ => Err(serde_json::from_str::<serde_json::Value>(body)
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_owned))
            .map_or_else(|| UNREADABLE.to_owned(), |why| sentence(&why))),
    }
}

/// What My students says while the Worker has programs switched off.
pub const NOT_OPEN: &str = "Programs aren't open yet. You can still pick letters in Practice settings and share that page's address.";

/// What it says when the Worker couldn't be read.
pub const UNREADABLE: &str =
    "Blue Eel couldn't reach its server. Check the connection and try again.";

/// The Worker's reason as a sentence: a capital first, a full stop last.
#[must_use]
pub fn sentence(why: &str) -> String {
    let mut chars = why.chars();
    let mut out: String = chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_default();
    out.push_str(chars.as_str());
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

/// The practice page a program opens on: Capital Practice for capitals
/// only, Letter Practice for small letters only, else Word Practice.
#[must_use]
pub fn level(practice: &[String]) -> Route {
    let single = |w: &String, upper: bool| {
        w.chars().count() == 1
            && w.chars().all(|c| {
                if upper {
                    c.is_ascii_uppercase()
                } else {
                    c.is_ascii_lowercase()
                }
            })
    };
    if !practice.is_empty() && practice.iter().all(|w| single(w, true)) {
        Route::Capital {}
    } else if practice.iter().all(|w| single(w, false)) {
        Route::Letter {}
    } else {
        Route::Word {}
    }
}

/// The address that practices `program` on any device, with no account:
/// its page, `?practice=` and, if it names one, `&tech=`.
#[must_use]
pub fn practice_path(program: &Program) -> String {
    let mut path = format!(
        "{}?practice={}",
        level(&program.practice),
        program.practice.join(",")
    );
    if !program.technique.is_empty() {
        path.push_str("&tech=");
        path.push_str(&program.technique);
    }
    path
}

/// The letters and words as typed in the program form: split on commas and
/// spaces.
#[must_use]
pub fn typed(words: &str) -> Vec<String> {
    words
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::practice_from_query;
    use crate::technique::Technique;
    use wire::Via;

    const WIRE: &str = include_str!("../../blue_eel_manage_worker/tests/programs-wire.json");

    #[derive(serde::Deserialize)]
    struct Wire {
        actions: Vec<ProgramsAction>,
        page: ProgramsPage,
    }

    fn program(practice: &[&str], technique: &str) -> Program {
        Program {
            id: "p".into(),
            name: "Week 1".into(),
            practice: practice.iter().map(|w| (*w).to_owned()).collect(),
            technique: technique.into(),
            mine: true,
        }
    }

    #[test]
    fn the_programs_wire_file_is_what_blue_eel_reads_and_writes() {
        let wire: Wire = serde_json::from_str(WIRE).unwrap();
        assert_eq!(wire.actions.len(), 5);
        assert_eq!(wire.page.learners[1].via, Via::Grant);
        assert_eq!(
            serde_json::to_value(&wire.actions[4]).unwrap(),
            serde_json::json!({"action": "assign", "learner": "l1", "program": null})
        );
    }

    #[test]
    fn a_practice_link_opens_the_right_page_with_the_programs_letters_and_technique() {
        let small = program(&["b", "d"], "Freeform");
        assert_eq!(practice_path(&small), "/letter?practice=b,d&tech=Freeform");
        assert_eq!(
            practice_path(&program(&["B", "D"], "")),
            "/capital?practice=B,D"
        );
        assert_eq!(
            practice_path(&program(&["b", "bed"], "")),
            "/word?practice=b,bed"
        );
        // The practice page reads back exactly what the program holds.
        let path = practice_path(&small);
        let query = &path[path.find('?').unwrap()..];
        assert_eq!(practice_from_query(query).unwrap(), small.practice);
        assert_eq!(Technique::choose(query, "Tracing"), Technique::Freeform);
    }

    #[test]
    fn the_workers_refusals_read_as_sentences() {
        assert_eq!(
            read(400, r#"{"error":"pick at least one letter or word"}"#).unwrap_err(),
            "Pick at least one letter or word."
        );
        assert_eq!(
            read(503, r#"{"error":"programs aren't open yet"}"#).unwrap_err(),
            NOT_OPEN
        );
        assert_eq!(read(-1, "").unwrap_err(), UNREADABLE);
        assert_eq!(typed("b, d  bed,"), ["b", "d", "bed"]);
    }
}
