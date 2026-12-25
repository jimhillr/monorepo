//! Signed consent forms: consent level 2's method (`signed-form` in
//! `../authz/consent.toml`). Jim, 2026-12-21: "Let's verify consent via a
//! consent form. So the app should merely inform the expert or the
//! educator that a guardian is wanting to share, the expert or educator
//! then does a process outside of the app and returns to the app to
//! approve that consent has been given." He also chose that the expert or
//! educator uploads the signed form and Blue Eel keeps it, since Blue Eel,
//! not the expert, answers for the consent.
//!
//! So a guardian's approval (share, share link, approving a follow link or
//! a request) no longer makes a live grant: it makes the grant **wait for
//! the form** ([`wait_for_form`]), a row in the requests table that ends
//! after 14 days like any request. Nothing is shared meanwhile and `open`
//! finds no grant. The expert or educator downloads the form in Blue Eel
//! (`../docs/privacy/consent-form.txt`, filled in with the learner's
//! nickname, what is shared, with whom and how to stop), has the guardian
//! sign it, and uploads it ([`confirm`]). Then, in one batch, the form is
//! kept, the grant goes live, the learner's consent level becomes 2, and
//! the history records who confirmed and when, with the form's
//! [`Record`].
//!
//! The form is kept as uploaded, protected like the rest of Blue Eel's
//! data (secrets decision 0005 item 2): Cloudflare's encryption, the
//! deploy token and the Worker's checks. No route answers it. Beside it,
//! its row says in plain columns what it is, down to the version of the
//! wording and the SHA-256, and the history event carries the same facts
//! for three years, so proof that a form was signed outlives the form and
//! its row (item 6).

use auth_sdk_authz::access::{Access, AccessStore};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use product_db::{Delete, Insert, Op, Select, Update, Write};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use super::tables::{FORMS, REQUESTS};
use super::wire::{MAX_FORM_BYTES, REQUEST_SECONDS, SIGNED_FORM};
use super::{
    NO_CONSENT, Once, Outcome, Request, RequestFields, approve, check, event, grant_id, live_grant,
    live_request, may_take, room_for,
};
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::consent::Consent;
use crate::guardians::tables::LEARNERS;
use crate::guardians::{at, history, must_guard, unreadable};
use crate::retention::mail::{About, Notice as MailNotice, queue_for_guardians};

/// How a grant waiting for its signed form is kept in the requests
/// table's `via`. Its `request_id` is the grant's ID, so a learner and an
/// expert or educator have at most one wait.
pub const VIA: &str = "consent";

/// The form's words, which guardians sign (`blue_eel` fills them in).
pub(crate) const TEMPLATE: &str = include_str!("../../../docs/privacy/consent-form.txt");

/// What a wait that ended, or isn't this adult's, answers.
pub const ENDED: &str = "that share has ended or was stopped; ask the guardian to share again";

/// What a file that isn't a form answers.
pub const NOT_A_FORM: &str = "upload the signed form as a PDF, a JPEG or a PNG";

/// What a form past [`MAX_FORM_BYTES`] answers.
pub const TOO_BIG: &str =
    "that file is bigger than 1 MB; scan the signed form as a PDF or take a smaller photo";

/// The version of the consent form's wording Blue Eel gives out, read from
/// the form's own `Form version N` line, or 0 if it has none (a test keeps
/// it above 0). A form downloaded before the words last changed prints its
/// own, older version.
#[must_use]
pub fn wording() -> u32 {
    TEMPLATE
        .lines()
        .find_map(|line| line.strip_prefix("Form version "))
        .and_then(|rest| rest.split(',').next())
        .and_then(|version| version.parse().ok())
        .unwrap_or(0)
}

/// The plain record of a signed form, as the [`event::FORM_CONFIRMED`]
/// history row's detail holds it (JSON): with that row's own learner,
/// actor (the expert or educator) and time, every fact the form's row in
/// [`FORMS`] has but the form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// The grant's ID.
    pub form_id: String,
    /// The `sub` of the guardian whose approval it confirms.
    pub guardian: String,
    pub method: String,
    pub wording: u32,
    pub content_type: String,
    pub bytes: usize,
    pub sha256: String,
}

impl Record {
    /// The record of `form`, confirming `guardian`'s approval of `grant`.
    #[must_use]
    pub fn new(grant: &str, guardian: &str, form: &Form) -> Self {
        Self {
            form_id: grant.to_owned(),
            guardian: guardian.to_owned(),
            method: SIGNED_FORM.to_owned(),
            wording: wording(),
            content_type: form.content_type.to_owned(),
            bytes: form.bytes.len(),
            sha256: crate::guardians::check::hex(&Sha256::digest(&form.bytes)),
        }
    }

    /// The record as a history row's detail.
    #[must_use]
    pub fn detail(&self) -> String {
        serde_json::json!(self).to_string()
    }

    /// The record in a history row's detail, if it holds one.
    #[must_use]
    pub fn read(detail: &str) -> Option<Self> {
        serde_json::from_str(detail).ok()
    }
}

/// Refuses unless `consent.toml` lets a signed form reach level 2.
pub(crate) fn may_ask(consent: &Consent) -> Result<(), ApiResponse> {
    if consent.allows(2, SIGNED_FORM) {
        Ok(())
    } else {
        Err(ApiResponse::error(403, NO_CONSENT))
    }
}

/// A guardian's approval of `row`: the grant waits for its signed form,
/// for 14 days, with the history row `event_name` by `actor`.
/// `approved_by` is the guardian whose approval it is.
pub(crate) fn wait_for_form(
    row: RequestFields<'_>,
    approved_by: &str,
    actor: &str,
    event_name: &str,
    now: u64,
) -> Vec<Write> {
    let id = grant_id(row.learner, row.grantee);
    vec![
        Insert::row(&REQUESTS)
            .value("request_id", id.as_str())
            .value("via", VIA)
            .value("learner_id", row.learner)
            .value("grantee_sub", row.grantee)
            .value("email", row.email)
            .value("kind", check::kind_name(row.kind))
            .value("scopes", check::kept(row.scopes))
            .value("asked_by", approved_by)
            .value("made_at", at(now))
            .value("expires_at", at(now + REQUEST_SECONDS))
            .or_update(&[
                "via",
                "email",
                "kind",
                "scopes",
                "asked_by",
                "made_at",
                "expires_at",
            ])
            .into(),
        history(row.learner, actor, event_name, &id, now),
    ]
}

/// The MIME type of a signed form, read from its first bytes: a PDF, a
/// JPEG or a PNG, nothing else.
#[must_use]
pub fn content_type(form: &[u8]) -> Option<&'static str> {
    if form.starts_with(b"%PDF-") {
        Some("application/pdf")
    } else if form.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if form.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else {
        None
    }
}

/// An uploaded form, read.
#[derive(Debug)]
pub struct Form {
    pub bytes: Vec<u8>,
    /// As [`content_type`] read it.
    pub content_type: &'static str,
}

/// The status and plain words a form is refused with.
pub type Refusal = (u16, &'static str);

/// The form in `base64`, if it is one of [`content_type`]'s kinds and at
/// most [`MAX_FORM_BYTES`].
///
/// # Errors
///
/// What to fix, in plain words, with its status.
pub fn read(base64: &str) -> Result<Form, Refusal> {
    if base64.len() > MAX_FORM_BYTES.div_ceil(3) * 4 {
        return Err((413, TOO_BIG));
    }
    let bytes = B64.decode(base64.trim()).map_err(|_| (400, NOT_A_FORM))?;
    if bytes.len() > MAX_FORM_BYTES {
        return Err((413, TOO_BIG));
    }
    let content_type = content_type(&bytes).ok_or((400, NOT_A_FORM))?;
    Ok(Form {
        bytes,
        content_type,
    })
}

/// The expert or educator confirms consent for the grant `grant` waiting
/// for them, uploading the signed `form` (base64). The guardian who
/// approved must still look after the learner, the grantee must still
/// receive grants, and the learner must have room.
pub(crate) async fn confirm<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    consent: &Consent,
    req: Request<'_>,
    grant: &str,
    form: &str,
) -> Outcome {
    let waiting = live_request(db, grant, VIA, req.now)
        .await?
        .filter(|w| w.grantee_sub == req.sub)
        .ok_or_else(|| ApiResponse::error(404, ENDED))?;
    let kind = check::kind(&waiting.kind).ok_or_else(unreadable)?;
    may_take(access, db, req.sub, kind).await?;
    may_ask(consent)?;
    let learner = waiting.learner_id.as_str();
    must_guard(db, &waiting.asked_by, learner)
        .await
        .map_err(|_| ApiResponse::error(404, ENDED))?;
    room_for(db, learner, req.sub, req.now).await?;
    let form = read(form).map_err(|(status, words)| ApiResponse::error(status, words))?;
    let record = Record::new(grant, &waiting.asked_by, &form);
    let scopes = check::read(&waiting.scopes);
    // Every guardian is told the share started (decision 0006 item 8).
    let about = About {
        notice: MailNotice::Shared,
        learner,
        email: &waiting.email,
        until: check::term(kind, req.now),
    };
    let told = queue_for_guardians(db, "", about, req.now)
        .await
        .map_err(|_| unreadable())?;
    let row = RequestFields {
        learner,
        grantee: req.sub,
        email: &waiting.email,
        kind,
        scopes: &scopes,
    };
    let mut writes = vec![
        Insert::row(&FORMS)
            .value("form_id", grant)
            .value("learner_id", learner)
            .value("grantee_sub", req.sub)
            .value("guardian_sub", waiting.asked_by.as_str())
            .value("method", record.method.as_str())
            .value("confirmed_at", at(req.now))
            .value("content_type", record.content_type.as_str())
            .value("bytes", i64::try_from(record.bytes).unwrap_or(i64::MAX))
            .value("sha256", record.sha256.as_str())
            .value("wording", i64::from(record.wording))
            .value("form", B64.encode(&form.bytes))
            .or_update(&[
                "grantee_sub",
                "guardian_sub",
                "method",
                "confirmed_at",
                "content_type",
                "bytes",
                "sha256",
                "wording",
                "form",
            ])
            .into(),
    ];
    // A grant going live starts with no practice: none from an earlier
    // grant to the same expert or educator that ended.
    if live_grant(db, grant, req.now).await?.is_none() {
        writes.extend(super::practice::delete_grant(grant));
    }
    writes.extend(approve(
        row,
        &waiting.asked_by,
        req.sub,
        event::FORM_CONFIRMED,
        &record.detail(),
        req.now,
    ));
    writes.push(
        Update::rows(&LEARNERS)
            .set("consent_level", 2_i64)
            .filter("learner_id", Op::Eq, learner)
            .into(),
    );
    writes.push(
        Delete::rows(&REQUESTS)
            .filter("request_id", Op::Eq, grant)
            .filter("via", Op::Eq, VIA)
            .into(),
    );
    writes.extend(told);
    Ok((writes, Once::default()))
}

/// Whether the grant `grant` has its signed form kept, as a renewal needs.
pub(crate) async fn has_form<D: Db>(db: &D, grant: &str) -> Result<bool, ApiResponse> {
    let kept = crate::guardians::count(
        db,
        Select::all(&FORMS).filter("form_id", Op::Eq, grant).filter(
            "wording",
            Op::Eq,
            i64::from(wording()),
        ),
    )
    .await
    .map_err(|_| unreadable())?;
    Ok(kept > 0)
}

/// One kept form, as the guardian's Data page and export list it: never
/// the form itself.
#[derive(Debug, Deserialize)]
pub(crate) struct KeptRow {
    pub(crate) form_id: String,
    pub(crate) method: String,
    pub(crate) confirmed_at: i64,
    pub(crate) content_type: String,
    pub(crate) bytes: i64,
    pub(crate) sha256: String,
    pub(crate) wording: i64,
}

/// Every form kept for `learner`, oldest first.
pub(crate) async fn kept_for<D: Db>(db: &D, learner: &str) -> Result<Vec<KeptRow>, ApiResponse> {
    db.all(
        &Select::all(&FORMS)
            .columns(&[
                "form_id",
                "method",
                "confirmed_at",
                "content_type",
                "bytes",
                "sha256",
                "wording",
            ])
            .filter("learner_id", Op::Eq, learner)
            .order_by("confirmed_at", product_db::Order::Asc)
            .limit(50),
    )
    .await
    .map_err(|_| unreadable())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORM: &[u8] = b"%PDF-1.7 I, Pat, consent to sharing Robin";

    #[test]
    fn the_record_says_what_was_signed_without_the_form() {
        let form = read(&B64.encode(FORM)).unwrap();
        let record = Record::new("g1", "auth0|pat", &form);
        assert_eq!(record.form_id, "g1");
        assert_eq!(record.guardian, "auth0|pat");
        assert_eq!(record.method, "signed-form");
        assert_eq!(record.wording, wording());
        assert_eq!(record.content_type, "application/pdf");
        assert_eq!(record.bytes, FORM.len());
        // `printf '%PDF-1.7 I, Pat, consent to sharing Robin' | sha256sum`
        assert_eq!(
            record.sha256,
            "ad6e841899441ea25692304a8940d8929e95c6e9e2738b30f8f9acf8b2c38baf"
        );
        let detail = record.detail();
        assert_eq!(Record::read(&detail), Some(record));
        assert!(!detail.contains("Robin"), "{detail}");
        // Other events' details are no record.
        for other in ["", "10", "ends 1797041700", "auth0|pat", "{}"] {
            assert_eq!(Record::read(other), None, "{other}");
        }
    }

    #[test]
    fn the_wording_version_is_the_one_the_form_prints() {
        assert!(wording() > 0);
        assert!(TEMPLATE.contains(&format!("\nForm version {}, made ", wording())));
    }

    #[test]
    fn a_form_is_a_pdf_jpeg_or_png_of_1_mb_or_less() {
        assert_eq!(content_type(FORM), Some("application/pdf"));
        assert_eq!(content_type(b"\xFF\xD8\xFF\xE1"), Some("image/jpeg"));
        assert_eq!(content_type(b"\x89PNG\r\n\x1a\n"), Some("image/png"));
        assert_eq!(content_type(b"GIF89a"), None);
        assert_eq!(content_type(b""), None);
        let mut at_most = b"%PDF-".to_vec();
        at_most.resize(MAX_FORM_BYTES, b' ');
        assert!(read(&B64.encode(&at_most)).is_ok());
        let over = [at_most.as_slice(), b" "].concat();
        assert_eq!(read(&B64.encode(&over)).unwrap_err().0, 413);
        assert_eq!(read("%%%").unwrap_err().0, 400);
        assert_eq!(read(&B64.encode(b"hello")).unwrap_err(), (400, NOT_A_FORM));
    }
}
