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

/// Every table this module writes.
pub static ALL: [&Table; 2] = [&GRANTS, &REQUESTS];

/// The migration that makes the grant tables.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&ALL)
}
