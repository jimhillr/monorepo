//! The automatic answer: one plain-text message, sent with Cloudflare's
//! `reply()` so it threads under the person's message (`In-Reply-To`),
//! marked `Auto-Submitted: auto-replied` so other robots don't answer it
//! back (RFC 3834).
//!
//! What it says is the privacy policy's promise
//! (design_system/docs/privacy/policy.md, "Your choices"): how to do it
//! yourself at once, and that a person answers the rest within 30 days.
//! Every value from the incoming message is made one line first, so it
//! can't add a header.

use crate::dates::{long_date, rfc5322};
use crate::mail::{SUBJECT_CHARS, answerable_address, one_line};
use crate::{ADDRESS, ANSWER_DAYS, DAY, FROM_NAME};

/// What the answer needs from the request.
#[derive(Debug, Clone)]
pub struct Answer<'a> {
    /// The envelope sender, who gets the answer.
    pub to: &'a str,
    /// The request's subject.
    pub subject: &'a str,
    /// The request's `Message-ID`, without angle brackets, or empty.
    pub message_id: &'a str,
    /// The request's ID in the store, quoted so a person can find it.
    pub request_id: &'a str,
    /// When it came, Unix seconds.
    pub received_at: u64,
}

/// The answer's subject.
#[must_use]
pub fn subject(request_subject: &str) -> String {
    let s = one_line(request_subject, SUBJECT_CHARS);
    if s.is_empty() {
        "We got your privacy request".to_string()
    } else if s.to_ascii_lowercase().starts_with("re:") {
        s
    } else {
        format!("Re: {s}")
    }
}

/// The answer's text: plain ASCII, lines under 78 characters.
#[must_use]
pub fn text(request_id: &str, received_at: u64) -> String {
    let due = long_date(received_at + ANSWER_DAYS * DAY);
    format!(
        "Hello,\n\
         \n\
         We got your message to {ADDRESS}. A person will answer it by\n\
         {due}, within 30 days.\n\
         \n\
         Some requests you can do yourself, right now:\n\
         \n\
         - Delete your account: where the app has Delete my account, on\n\
         \x20 your account page or under Privacy choices, it deletes your\n\
         \x20 account at once. For 90 days you can sign in to undo it.\n\
         - Change what an app keeps in your browser: Privacy choices, at\n\
         \x20 the bottom of its pages.\n\
         - Delete what an app keeps in your browser: clear that site's data\n\
         \x20 in your browser's settings.\n\
         \n\
         To see, correct or get a copy of what we hold about you, or for\n\
         anything else, you don't need to do anything more: we will answer.\n\
         \n\
         Please don't send passwords, ID documents or other private details\n\
         by email. We never ask for them.\n\
         \n\
         Your reference: {request_id}\n\
         \n\
         jimhillr privacy\n\
         https://jimhillr.com\n\
         \n\
         This is an automatic answer. Replies to this address are kept and\n\
         read by a person.\n"
    )
}

/// The whole answer as a raw RFC 5322 message with CRLF line ends, ready
/// for `EmailMessage::new`. `None` when the address can't be answered.
#[must_use]
pub fn raw(answer: &Answer<'_>, now: u64) -> Option<String> {
    let to = answer.to.trim();
    if !answerable_address(to) {
        return None;
    }
    let message_id = one_line(answer.message_id, 250);
    let mut headers = vec![
        format!("From: \"{FROM_NAME}\" <{ADDRESS}>"),
        format!("To: <{to}>"),
        format!("Subject: {}", encode_header(&subject(answer.subject))),
        format!("Date: {}", rfc5322(now)),
        format!(
            "Message-ID: <answer-{}@jimhillr.com>",
            one_line(answer.request_id, 64)
        ),
    ];
    if !message_id.is_empty() && !message_id.contains(['<', '>']) {
        headers.push(format!("In-Reply-To: <{message_id}>"));
        headers.push(format!("References: <{message_id}>"));
    }
    headers.extend([
        "Auto-Submitted: auto-replied".to_string(),
        "X-Auto-Response-Suppress: All".to_string(),
        "MIME-Version: 1.0".to_string(),
        "Content-Type: text/plain; charset=utf-8".to_string(),
        "Content-Transfer-Encoding: 7bit".to_string(),
    ]);
    let body = text(answer.request_id, answer.received_at).replace('\n', "\r\n");
    Some(format!("{}\r\n\r\n{body}", headers.join("\r\n")))
}

/// A header value as is when it is ASCII, else one RFC 2047 encoded word
/// per up to 45 bytes of UTF-8 (base64), folded.
#[must_use]
pub fn encode_header(value: &str) -> String {
    if value.is_ascii() {
        return value.to_string();
    }
    let mut words = Vec::new();
    let mut chunk = String::new();
    for c in value.chars() {
        if chunk.len() + c.len_utf8() > 45 {
            words.push(format!("=?UTF-8?B?{}?=", base64(chunk.as_bytes())));
            chunk.clear();
        }
        chunk.push(c);
    }
    if !chunk.is_empty() {
        words.push(format!("=?UTF-8?B?{}?=", base64(chunk.as_bytes())));
    }
    words.join("\r\n ")
}

/// Standard base64 with padding.
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                let index = usize::try_from((n >> (18 - 6 * i)) & 63).unwrap_or(0);
                out.push(char::from(ALPHABET[index]));
            } else {
                out.push('=');
            }
        }
    }
    out
}
