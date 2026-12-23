//! The questions' tables in Blue Eel's own D1 database, declared for
//! `product_db` (decision 0021). The questions themselves are compiled in
//! ([`super::bank`]); only what the experts and the admin send is kept.
//! `migrations/0016_blue_eel_expert_questions.sql` made them and `0020`
//! added the answers' practice setup; a test checks they make these tables. Every change is also written to the feedback
//! history (`blue_eel_feedback_history`), which is append-only.

use product_db::{Column, Index, Kind, Table};

/// One expert's answer to one question.
pub static ANSWERS: Table = Table {
    name: "blue_eel_question_answers",
    columns: &[
        Column::new("id", Kind::Text),
        // The question's id in docs/expert-questions.toml.
        Column::new("question_id", Kind::Text),
        // One of the question's choices, if they picked one.
        Column::optional("choice", Kind::Text),
        // Their words; empty when they only picked a choice.
        Column::new("body", Kind::Text),
        Column::new("author_sub", Kind::Text),
        Column::new("author_name", Kind::Text),
        Column::new("at", Kind::Integer),
        // The setup of an answer sent from a practice page
        // (`feedback::wire::Practice`), as JSON.
        Column::optional("practice", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_question_answers_by_time",
        columns: &["at"],
    }],
};

/// A reply to an answer.
pub static REPLIES: Table = Table {
    name: "blue_eel_question_replies",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("answer_id", Kind::Text),
        Column::new("body", Kind::Text),
        Column::new("author_sub", Kind::Text),
        Column::new("author_name", Kind::Text),
        Column::new("at", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_question_replies_by_time",
        columns: &["at"],
    }],
};

/// A closed question's outcome, in the admin's words. No row: open.
pub static OUTCOMES: Table = Table {
    name: "blue_eel_question_outcomes",
    columns: &[
        Column::new("question_id", Kind::Text),
        Column::new("body", Kind::Text),
        Column::new("closed_by_sub", Kind::Text),
        Column::new("closed_by_name", Kind::Text),
        Column::new("at", Kind::Integer),
    ],
    key: &["question_id"],
    indexes: &[],
};

/// Every table here, for the test that the migrations make them.
#[cfg(test)]
pub static ALL: [&Table; 3] = [&ANSWERS, &REPLIES, &OUTCOMES];
