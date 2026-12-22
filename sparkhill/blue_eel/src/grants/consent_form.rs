//! The signed consent form, consent level 2's method (Jim, 2026-12-21):
//! Blue Eel tells the expert or educator that a guardian wants to share,
//! they get the guardian to sign this form outside the app, and they
//! upload it to confirm. The words are `../docs/privacy/consent-form.txt`,
//! compiled in and filled with the learner's nickname, who it is shared
//! with, what (in the learner notice's words, [`super::scope_words`]),
//! for how long and how to stop. Both sides can download it: the expert
//! or educator on Learners shared with me, the guardian under Sharing.
//! The upload goes to the API Worker as base64, which checks it again,
//! seals it and keeps it (`../blue_eel_manage_worker/src/grants/forms.rs`).

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::wire::{Kind, MAX_FORM_BYTES, Scope};
use super::{kind_word, scope_words};
use crate::progress::js_string;

/// The form's words, with `{...}` for what [`fill`] puts in.
pub const TEMPLATE: &str = include_str!("../../../docs/privacy/consent-form.txt");

/// The form's version, printed on it. Raise it when the words change.
pub const FORM_VERSION: u32 = 1;

/// What a file that isn't a form is told.
pub const NOT_A_FORM: &str = "Upload the signed form as a PDF, or a photo of it as a JPEG or PNG.";

/// What a file past [`MAX_FORM_BYTES`] is told.
pub const TOO_BIG: &str =
    "That file is bigger than 1 MB. Scan the signed form as a PDF, or take a smaller photo.";

/// One share's form, to fill in.
#[derive(Debug, Clone, Copy)]
pub struct Share<'a> {
    pub nickname: &'a str,
    /// The expert's or educator's email, when the page knows it.
    pub grantee: Option<&'a str>,
    pub kind: Kind,
    pub scopes: &'a [Scope],
    /// Today, `YYYY-MM-DD`.
    pub today: &'a str,
}

/// How long a share lasts once confirmed, as the Worker's term says.
const fn term(kind: Kind) -> &'static str {
    match kind {
        Kind::Expert => {
            "90 days from when the expert uploads this signed form, unless you stop it sooner."
        }
        Kind::Educator => {
            "Until the next 31 July (the end of a US school year) after the educator uploads this signed form, never more than a year, unless you stop it sooner."
        }
    }
}

/// The form for `share`, ready to print and sign.
#[must_use]
pub fn fill(share: &Share<'_>) -> String {
    let shares: Vec<String> = share
        .scopes
        .iter()
        .map(|s| format!("- {}", scope_words(*s)))
        .collect();
    let grantee = share.grantee.map_or_else(
        || "____________________ (their name and the email they sign in with)".to_owned(),
        str::to_owned,
    );
    let kind = match share.kind {
        Kind::Expert => "one of Blue Eel's experts",
        Kind::Educator => "an educator",
    };
    TEMPLATE
        .replace("{form_version}", &FORM_VERSION.to_string())
        .replace("{today}", share.today)
        .replace("{nickname}", share.nickname)
        .replace("{grantee}", &grantee)
        .replace("{kind}", kind)
        .replace("{shares}", &shares.join("\n"))
        .replace("{term}", term(share.kind))
}

/// The file name the form downloads as: `blue-eel-consent-form-robin.txt`.
#[must_use]
pub fn file_name(nickname: &str, kind: Kind) -> String {
    let words: Vec<String> = nickname
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let who = if words.is_empty() {
        "learner".to_owned()
    } else {
        words.join("-")
    };
    format!("blue-eel-consent-form-{who}-{}.txt", kind_word(kind))
}

/// JavaScript that saves `text` as the download `name`, through a
/// short-lived object URL.
#[must_use]
pub fn download_js(name: &str, text: &str) -> String {
    format!(
        r"try {{
  const url = URL.createObjectURL(new Blob([{text}], {{ type: 'text/plain;charset=utf-8' }}));
  const a = document.createElement('a');
  a.href = url;
  a.download = {name};
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  return 'saved';
}} catch (e) {{
  return '';
}}",
        text = js_string(text),
        name = js_string(name),
    )
}

/// Whether `bytes` start as a PDF, a JPEG or a PNG, as the Worker checks.
#[must_use]
pub fn is_form(bytes: &[u8]) -> bool {
    bytes.starts_with(b"%PDF-")
        || bytes.starts_with(&[0xFF, 0xD8, 0xFF])
        || bytes.starts_with(b"\x89PNG\r\n\x1a\n")
}

/// The picked file as the Worker takes it, base64, or what to fix.
///
/// # Errors
///
/// [`TOO_BIG`] or [`NOT_A_FORM`].
pub fn encode(bytes: &[u8]) -> Result<String, &'static str> {
    if bytes.len() > MAX_FORM_BYTES {
        return Err(TOO_BIG);
    }
    if !is_form(bytes) {
        return Err(NOT_A_FORM);
    }
    Ok(STANDARD.encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn robin() -> Share<'static> {
        Share {
            nickname: "Robin",
            grantee: Some("ana@example.com"),
            kind: Kind::Expert,
            scopes: &[Scope::Progress, Scope::Drawings],
            today: "2026-12-12",
        }
    }

    #[test]
    fn the_form_names_the_learner_what_is_shared_with_whom_and_how_to_stop() {
        let form = fill(&robin());
        assert!(!form.contains('{'), "every blank is filled: {form}");
        assert!(form.contains("Learner (the nickname you gave them on Blue Eel): Robin"));
        assert!(form.contains("Shared with: ana@example.com, one of Blue Eel's experts"));
        assert!(form.contains(&format!("- {}", scope_words(Scope::Progress))));
        assert!(form.contains(&format!("- {}", scope_words(Scope::Drawings))));
        assert!(!form.contains(scope_words(Scope::Programs)));
        assert!(form.contains("90 days from when the expert uploads"));
        assert!(form.contains("Stop sharing"));
        assert!(form.contains("Signature:") && form.contains("Form version 1, made 2026-12-12"));
        let educator = fill(&Share {
            grantee: None,
            kind: Kind::Educator,
            ..robin()
        });
        assert!(educator.contains("their name and the email they sign in with"));
        assert!(educator.contains("next 31 July"));
    }

    #[test]
    fn the_form_downloads_as_a_text_file_named_for_the_learner() {
        assert_eq!(
            file_name("Robin O'Neil", Kind::Expert),
            "blue-eel-consent-form-robin-o-neil-expert.txt"
        );
        assert_eq!(
            file_name("!!", Kind::Educator),
            "blue-eel-consent-form-learner-educator.txt"
        );
        let js = download_js("f.txt", "Robin's \"form\"\n");
        assert!(js.contains(r#""Robin's \"form\"\n""#) && js.contains("text/plain"));
    }

    #[test]
    fn only_a_pdf_jpeg_or_png_of_1_mb_or_less_is_sent() {
        assert_eq!(encode(b"%PDF-1.7"), Ok(STANDARD.encode(b"%PDF-1.7")));
        assert!(encode(b"\xFF\xD8\xFF\xE0").is_ok() && encode(b"\x89PNG\r\n\x1a\n").is_ok());
        assert_eq!(encode(b"GIF89a"), Err(NOT_A_FORM));
        let mut big = b"%PDF-".to_vec();
        big.resize(MAX_FORM_BYTES + 1, b' ');
        assert_eq!(encode(&big), Err(TOO_BIG));
    }
}
