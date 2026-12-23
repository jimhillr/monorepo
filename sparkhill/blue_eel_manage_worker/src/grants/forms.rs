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
//! (`../docs/privacy/consent-form.toml`, filled in with the learner's
//! nickname, what is shared, with whom and how to stop), has the guardian
//! sign it, and uploads it ([`confirm`]). Then, in one batch, the form is
//! kept sealed ([`seal`]), the grant goes live, the learner's consent
//! level becomes 2, and the history records who confirmed and when.
//!
//! The form is sealed for keeping: AES-256-GCM under a key made for this
//! form only, and that key sealed with X-Wing (X25519 with ML-KEM-768, the
//! same seal as `auth_sdk` decision 0001's grants) to Blue Eel's public
//! recipient (`../authz/recipient.pub`). The Worker holds no opening key,
//! so a leaked database or Worker reads no form; only the opening key,
//! a secret in the deploy environment, opens one. Moving forms to their
//! own data key is `../issues/blue-eel-consent-forms-own-key.md`.

use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{Aead, KeyInit as _, Payload};
use auth_sdk_authz::access::{Access, AccessStore};
use auth_sdk_authz::seal::Recipient;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use chacha20::ChaCha20Rng;
use product_db::{Delete, Insert, Op, Select, Update, Write};
use rand_core::{Rng as _, SeedableRng as _};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};
use zeroize::Zeroizing;

use super::tables::{FORMS, REQUESTS};
use super::wire::{MAX_FORM_BYTES, REQUEST_SECONDS, SIGNED_FORM};
use super::{
    NO_CONSENT, Once, Outcome, Request, RequestFields, approve, check, event, grant_id, live_grant,
    live_request, may_receive, room_for,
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

/// Blue Eel's public recipient, which seals every form's key.
pub const RECIPIENT: &str = include_str!("../../../authz/recipient.pub");

/// What a wait that ended, or isn't this adult's, answers.
pub const ENDED: &str = "that share has ended or was stopped; ask the guardian to share again";

/// What a file that isn't a form answers.
pub const NOT_A_FORM: &str = "upload the signed form as a PDF, a JPEG or a PNG";

/// What a form past [`MAX_FORM_BYTES`] answers.
pub const TOO_BIG: &str =
    "that file is bigger than 1 MB; scan the signed form as a PDF or take a smaller photo";

/// Each form's sealed key starts so, so it is never mistaken for a sealed
/// grant's subject (an Auth0 `sub`).
const KEY_SUBJECT: &str = "blue-eel-consent-form-key ";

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
    pub bytes: Zeroizing<Vec<u8>>,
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
    let bytes = Zeroizing::new(B64.decode(base64.trim()).map_err(|_| (400, NOT_A_FORM))?);
    if bytes.len() > MAX_FORM_BYTES {
        return Err((413, TOO_BIG));
    }
    let content_type = content_type(&bytes).ok_or((400, NOT_A_FORM))?;
    Ok(Form {
        bytes,
        content_type,
    })
}

/// A form sealed for keeping, as [`FORMS`] holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    /// The form's one-use key, sealed to the recipient.
    pub sealed_key: String,
    /// The form, AES-256-GCM, base64.
    pub sealed_form: String,
}

/// What binds a sealed form to its row, so a form moved to another grant
/// doesn't open.
fn associated_data(form_id: &str) -> String {
    format!("jimhillr blue-eel consent-form v1 {form_id}")
}

/// Seals `form` for the grant `form_id` to `recipient`. `random` is 32
/// bytes from `crypto.getRandomValues`, which `ChaCha20` stretches into the
/// form's key and the seal's randomness.
///
/// # Errors
///
/// When AES-256-GCM or the seal refuse, which they don't for a form of
/// [`MAX_FORM_BYTES`] or less.
pub fn seal(
    recipient: &Recipient,
    form_id: &str,
    form: &[u8],
    random: &[u8; 32],
) -> Result<Sealed, auth_sdk_authz::Error> {
    let refused = || auth_sdk_authz::Error::Seal {
        message: "AES-256-GCM refused the form".into(),
    };
    let mut rng = ChaCha20Rng::from_seed(*random);
    let mut key = Zeroizing::new([0u8; 32]);
    rng.fill_bytes(key.as_mut_slice());
    let aad = associated_data(form_id);
    // The key seals this one form only, so the all-zero nonce is never
    // used twice under it.
    let sealed_form = Aes256Gcm::new_from_slice(key.as_slice())
        .map_err(|_| refused())?
        .encrypt(
            &aes_gcm::Nonce::default(),
            Payload {
                msg: form,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| refused())?;
    let subject = Zeroizing::new(format!("{KEY_SUBJECT}{}", B64.encode(key.as_slice())));
    let sealed_key = recipient.seal(&subject, &mut rng)?;
    Ok(Sealed {
        sealed_key,
        sealed_form: B64.encode(sealed_form),
    })
}

/// Opens a sealed form with Blue Eel's opening key: what an audit of a
/// consent does, never the Worker, which holds no opening key.
///
/// # Errors
///
/// When the key, the form or its ID don't match.
pub fn open(
    key: &auth_sdk_authz::seal::OpeningKey,
    form_id: &str,
    sealed: &Sealed,
) -> Result<Vec<u8>, auth_sdk_authz::Error> {
    let wrong = || auth_sdk_authz::Error::Seal {
        message: "not a sealed consent form".into(),
    };
    let subject = Zeroizing::new(key.open(&sealed.sealed_key)?);
    let form_key = subject.strip_prefix(KEY_SUBJECT).ok_or_else(wrong)?;
    let form_key = Zeroizing::new(B64.decode(form_key).map_err(|_| wrong())?);
    let sealed_form = B64.decode(&sealed.sealed_form).map_err(|_| wrong())?;
    let aad = associated_data(form_id);
    Aes256Gcm::new_from_slice(&form_key)
        .map_err(|_| wrong())?
        .decrypt(
            &aes_gcm::Nonce::default(),
            Payload {
                msg: &sealed_form,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| wrong())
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
    may_receive(access, db, req.sub, kind).await?;
    may_ask(consent)?;
    let learner = waiting.learner_id.as_str();
    must_guard(db, &waiting.asked_by, learner)
        .await
        .map_err(|_| ApiResponse::error(404, ENDED))?;
    room_for(db, learner, req.sub, req.now).await?;
    let Form {
        bytes,
        content_type,
    } = read(form).map_err(|(status, words)| ApiResponse::error(status, words))?;
    let sealed = Recipient::parse(RECIPIENT)
        .and_then(|r| seal(&r, grant, &bytes, req.random))
        .map_err(|_| {
            ApiResponse::error(503, "the form could not be kept; try again in a minute")
        })?;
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
            .value("method", SIGNED_FORM)
            .value("confirmed_at", at(req.now))
            .value("content_type", content_type)
            .value("bytes", i64::try_from(bytes.len()).unwrap_or(i64::MAX))
            .value(
                "sha256",
                crate::guardians::check::hex(&Sha256::digest(bytes.as_slice())),
            )
            .value("sealed_key", sealed.sealed_key.as_str())
            .value("sealed_form", sealed.sealed_form.as_str())
            .or_update(&[
                "grantee_sub",
                "guardian_sub",
                "method",
                "confirmed_at",
                "content_type",
                "bytes",
                "sha256",
                "sealed_key",
                "sealed_form",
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
    let kept = crate::guardians::count(db, Select::all(&FORMS).filter("form_id", Op::Eq, grant))
        .await
        .map_err(|_| unreadable())?;
    Ok(kept > 0)
}

/// One kept form, as the guardian's Data page and export list it: never
/// the form itself, which Blue Eel can't read back.
#[derive(Debug, Deserialize)]
pub(crate) struct KeptRow {
    pub(crate) form_id: String,
    pub(crate) method: String,
    pub(crate) confirmed_at: i64,
    pub(crate) content_type: String,
    pub(crate) bytes: i64,
    pub(crate) sha256: String,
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
    use auth_sdk_authz::seal::OpeningKey;

    use super::*;

    const FORM: &[u8] = b"%PDF-1.7 I, Pat, consent to sharing Robin";

    fn key(seed: u8) -> OpeningKey {
        OpeningKey::generate("sparkhill", &mut ChaCha20Rng::from_seed([seed; 32])).unwrap()
    }

    #[test]
    fn a_kept_form_opens_only_with_the_key_for_its_own_grant() {
        let key = key(1);
        let sealed = seal(&key.recipient(), "g1", FORM, &[2; 32]).unwrap();
        assert_eq!(open(&key, "g1", &sealed).unwrap(), FORM);
        assert!(!sealed.sealed_form.contains("Pat"));
        assert!(
            B64.decode(&sealed.sealed_form)
                .unwrap()
                .windows(3)
                .all(|w| w != b"Pat")
        );
        // Moved to another grant, or opened with another key, it doesn't open.
        assert!(open(&key, "g2", &sealed).is_err());
        assert!(open(&self::key(3), "g1", &sealed).is_err());
        // Each form has its own key: the same bytes seal differently.
        let again = seal(&key.recipient(), "g1", FORM, &[4; 32]).unwrap();
        assert_ne!(again, sealed);
        // A sealed grant's subject is never a form's key.
        let grant = key
            .recipient()
            .seal("auth0|pat", &mut ChaCha20Rng::from_seed([5; 32]));
        let not_a_form = Sealed {
            sealed_key: grant.unwrap(),
            sealed_form: sealed.sealed_form,
        };
        assert!(open(&key, "g1", &not_a_form).is_err());
    }

    #[test]
    fn the_committed_recipient_seals_forms() {
        let recipient = Recipient::parse(RECIPIENT).unwrap();
        assert_eq!(recipient.product(), "sparkhill");
        assert!(seal(&recipient, "g1", FORM, &[6; 32]).is_ok());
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
