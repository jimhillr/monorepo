//! The tables for guardian-approved grants (sparkhill decision 0006 item
//! 5, rights phase 3), in Blue Eel's own D1 database through
//! `product_db`. `migrations/0009_blue_eel_grants.sql` is [`migration`] but for `0038`'s columns,
//! and a test keeps the two equal. Every column is named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.
//!
//! The practice a live grant carries is kept per grant ([`LETTERS`],
//! [`DRAWINGS`], `super::practice`), so a grant never sees what was
//! practiced before it went live and its practice goes when it does.

use product_db::requests::{Clock, OnClose};
use product_db::{Column, Index, Kind, Table};

/// One live grant: a learner shared with one expert or educator, approved
/// by a guardian, until it expires. Deleting the row ends it at once.
pub static GRANTS: Table = Table {
    name: "blue_eel_access_grants",
    columns: &[
        // The SHA-256 of the learner and the grantee, so a grant has one
        // row and an ID that names neither.
        Column::new("grant_id", Kind::Text),
        Column::new("learner_id", Kind::Text),
        // The expert's or educator's Auth0 `sub`.
        Column::new("grantee_sub", Kind::Text),
        // The grantee's email from their request: the one the guardian
        // typed, or the verified one the grantee signed in with. Read only
        // when there is no label, and going in
        // `sparkhill/issues/blue-eel-emails-2-stop.md`.
        Column::new("email", Kind::Text),
        // `expert` or `educator`.
        Column::new("kind", Kind::Text),
        // `progress`, `drawings`, `programs` and `sessions`, comma
        // separated.
        Column::new("scopes", Kind::Text),
        // The guardian who approved it.
        Column::new("approved_by", Kind::Text),
        Column::new("approved_at", Kind::Integer),
        Column::new("expires_at", Kind::Integer),
        // The learner notice version the guardian approved under.
        Column::new("notice", Kind::Integer),
        // What a guardian calls the grantee (standards decision 0056).
        Column::optional("label", Kind::Text),
    ],
    key: &["grant_id"],
    indexes: &[
        Index {
            name: "blue_eel_access_grants_by_learner",
            columns: &["learner_id"],
        },
        Index {
            name: "blue_eel_access_grants_by_grantee",
            columns: &["grantee_sub"],
        },
    ],
};

/// Requests and invitations waiting for an answer, 14 days at most:
/// a learner session's Share panel asking (`ask`), an expert's or
/// educator's follow link (`follow`), or a guardian's share link
/// (`share`), or a grant waiting for its signed form (`consent`). An open
/// request may hold the grantee's email and name; its row is deleted when
/// it closes, for any reason (standards/docs/account-ids.md PID-102 and
/// PID-103), so [`product_db::requests::open`] writes it.
pub static REQUESTS: Table = Table {
    name: "blue_eel_grant_requests",
    columns: &[
        // For a link, the SHA-256 of its code; the code is never kept.
        Column::new("request_id", Kind::Text),
        // `ask`, `follow`, `share` or `consent`.
        Column::new("via", Kind::Text),
        // Empty for a follow link, until a guardian picks a learner.
        Column::new("learner_id", Kind::Text),
        // Empty for a share link, until someone accepts it.
        Column::asker("grantee_sub"),
        // The grantee's; empty for a share link.
        Column {
            required: true,
            ..Column::shared_email("email")
        },
        Column::new("kind", Kind::Text),
        Column::new("scopes", Kind::Text),
        Column::new("asked_by", Kind::Text),
        Column::new("made_at", Kind::Integer),
        Column::ends_at("expires_at", OnClose::DeleteRow, Clock::Seconds),
        // What the grantee said to call them, or once a guardian approved,
        // what the guardian does.
        Column::shared_name("name"),
    ],
    key: &["request_id"],
    indexes: &[Index {
        name: "blue_eel_grant_requests_by_learner",
        columns: &["learner_id"],
    }],
};

/// The signed consent form behind each grant (consent level 2's method,
/// `signed-form`, Jim 2026-12-21; `super::forms`). One row a grant, kept
/// as long as the grant's row and deleted with it, with the learner and
/// in the restore replay. The form is kept as uploaded, like the rest of
/// Blue Eel's data (secrets decision 0005 item 2), beside a plain record
/// of what it is, which the learner's history keeps too
/// (`super::forms::Record`). `migrations/0010_blue_eel_consent_forms.sql`,
/// then `0021_blue_eel_consent_forms_plain.sql`.
pub static FORMS: Table = Table {
    name: "blue_eel_consent_forms",
    columns: &[
        // The grant's ID: one form a grant.
        Column::new("form_id", Kind::Text),
        Column::new("learner_id", Kind::Text),
        // The expert or educator who confirmed consent and uploaded it.
        Column::new("grantee_sub", Kind::Text),
        // The guardian whose approval it confirms.
        Column::new("guardian_sub", Kind::Text),
        // `signed-form`, the consent method it meets (`consent.toml`).
        Column::new("method", Kind::Text),
        Column::new("confirmed_at", Kind::Integer),
        // `application/pdf`, `image/jpeg` or `image/png`, read from the
        // file's first bytes.
        Column::new("content_type", Kind::Text),
        Column::new("bytes", Kind::Integer),
        // The SHA-256 of the form as uploaded, so a copy can be checked.
        Column::new("sha256", Kind::Text),
        // The version of the consent form's wording Blue Eel gave out when
        // it was uploaded (`super::forms::wording`).
        Column::new("wording", Kind::Integer),
        // The form as uploaded, in base64.
        Column::new("form", Kind::Text),
    ],
    key: &["form_id"],
    indexes: &[Index {
        name: "blue_eel_consent_forms_by_learner",
        columns: &["learner_id"],
    }],
};

/// A learner's tries and passes on each letter or word, kept for one grant
/// that carries `progress` (`super::practice`), from when it went live.
/// One row a grant and letter or word; deleted with the grant.
/// `migrations/0013_blue_eel_grant_practice.sql`.
pub static LETTERS: Table = Table {
    name: "blue_eel_grant_letters",
    columns: &[
        Column::new("grant_id", Kind::Text),
        Column::new("learner_id", Kind::Text),
        // The expert or educator who holds the grant.
        Column::new("grantee_sub", Kind::Text),
        // The guardian who approved the grant.
        Column::new("guardian_sub", Kind::Text),
        Column::new("expression", Kind::Text),
        // `letter`, `word` or `capital`.
        Column::new("level", Kind::Text),
        Column::new("tries", Kind::Integer),
        // Tries Blue Eel's check passed.
        Column::new("passes", Kind::Integer),
        Column::new("last_at", Kind::Integer),
    ],
    key: &["grant_id", "expression"],
    indexes: &[Index {
        name: "blue_eel_grant_letters_by_learner",
        columns: &["learner_id"],
    }],
};

/// The newest few drawings of each letter or word
/// ([`crate::progress::KEEP_PER_EXPRESSION`]), kept for one grant that
/// carries `drawings`, from when it went live; deleted with the grant.
pub static DRAWINGS: Table = Table {
    name: "blue_eel_grant_drawings",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("grant_id", Kind::Text),
        Column::new("learner_id", Kind::Text),
        Column::new("grantee_sub", Kind::Text),
        Column::new("guardian_sub", Kind::Text),
        Column::new("expression", Kind::Text),
        Column::new("at", Kind::Integer),
        Column::new("passed", Kind::Integer),
        Column::new("technique", Kind::Text),
        Column::new("lettering", Kind::Text),
        // The guide lines and the points as JSON, written by the Worker
        // from the typed fields only (`crate::progress::Recording`).
        Column::new("recording", Kind::Text),
    ],
    key: &["id"],
    indexes: &[
        Index {
            name: "blue_eel_grant_drawings_by_grant",
            columns: &["grant_id", "expression"],
        },
        Index {
            name: "blue_eel_grant_drawings_by_learner",
            columns: &["learner_id"],
        },
    ],
};

/// Every table this module writes.
pub static ALL: [&Table; 5] = [&GRANTS, &REQUESTS, &FORMS, &LETTERS, &DRAWINGS];

/// The migration that made the grant tables (`0009`), with the columns
/// `0038` added.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&GRANTS, &REQUESTS])
}

/// The migration that makes the tables for a grant's practice (`0013`).
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn practice_migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&LETTERS, &DRAWINGS])
}
