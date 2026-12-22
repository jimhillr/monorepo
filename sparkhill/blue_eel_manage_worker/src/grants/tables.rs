//! The tables for guardian-approved grants (sparkhill decision 0006 item
//! 5, rights phase 3), in Blue Eel's own D1 database through
//! `product_db`. `migrations/0009_blue_eel_grants.sql` is [`migration`],
//! and a test keeps the two equal. Every column is named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.
//!
//! Decision 0005's `blue_eel_learner_grants`, keyed to a device's key,
//! stays as it is until its Share panel moves to these tables
//! (`issues/blue-eel-rights-3-retire-device-sharing.md`).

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
        // The grantee's email, as their guardian knows them: the one the
        // guardian typed, or the verified one the grantee signed in with.
        Column::new("email", Kind::Text),
        // `expert` or `educator`.
        Column::new("kind", Kind::Text),
        // `progress`, `drawings` and `programs`, comma separated.
        Column::new("scopes", Kind::Text),
        // The guardian who approved it.
        Column::new("approved_by", Kind::Text),
        Column::new("approved_at", Kind::Integer),
        Column::new("expires_at", Kind::Integer),
        // The learner notice version the guardian approved under.
        Column::new("notice", Kind::Integer),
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
/// (`share`).
pub static REQUESTS: Table = Table {
    name: "blue_eel_grant_requests",
    columns: &[
        // For a link, the SHA-256 of its code; the code is never kept.
        Column::new("request_id", Kind::Text),
        // `ask`, `follow` or `share`.
        Column::new("via", Kind::Text),
        // Empty for a follow link, until a guardian picks a learner.
        Column::new("learner_id", Kind::Text),
        // Empty for a share link, until someone accepts it.
        Column::new("grantee_sub", Kind::Text),
        Column::new("email", Kind::Text),
        Column::new("kind", Kind::Text),
        Column::new("scopes", Kind::Text),
        Column::new("asked_by", Kind::Text),
        Column::new("made_at", Kind::Integer),
        Column::new("expires_at", Kind::Integer),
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
/// in the restore replay. The form itself is sealed: AES-256-GCM under a
/// key used once, and that key sealed with X-Wing (X25519 with
/// ML-KEM-768) to Blue Eel's public recipient, so the Worker can keep a
/// form but never read one back. `migrations/0010_blue_eel_consent_forms.sql`.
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
        // The form's one-use key, sealed to Blue Eel's recipient.
        Column::new("sealed_key", Kind::Text),
        // The form, AES-256-GCM, in base64.
        Column::new("sealed_form", Kind::Text),
    ],
    key: &["form_id"],
    indexes: &[Index {
        name: "blue_eel_consent_forms_by_learner",
        columns: &["learner_id"],
    }],
};

/// Every table this module writes.
pub static ALL: [&Table; 3] = [&GRANTS, &REQUESTS, &FORMS];

/// The migration that made the grant tables (`0009`).
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&GRANTS, &REQUESTS])
}

/// The migration that makes the consent forms' table (`0010`).
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn forms_migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&FORMS])
}
