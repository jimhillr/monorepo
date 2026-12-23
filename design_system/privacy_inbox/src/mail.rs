//! Reading one incoming message: what a person in pane needs to see, and
//! whether it may get an automatic answer at all.
//!
//! An automatic answer goes only to a person who wrote: never to a bounce,
//! another automatic answer, a mailing list or bulk mail (RFC 3834 section
//! 2), and never to a sender whose SPF or DMARC check failed, so a forged
//! sender can't turn `privacy@` into a way to mail strangers
//! (backscatter). Cloudflare's `reply()` also refuses a message without a
//! passing DMARC result; this is the first, cheaper check.

use mail_parser::MessageParser;

/// The most characters of the message's text kept beside the raw
/// message. The raw message keeps the rest.
pub const TEXT_CHARS: usize = 20_000;

/// The most characters of a subject kept or quoted.
pub const SUBJECT_CHARS: usize = 200;

/// What pane shows of one message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    /// The `From` header's address, lowercased, or empty.
    pub from: String,
    /// The `From` header's display name, or empty.
    pub from_name: String,
    /// The subject, one line, at most [`SUBJECT_CHARS`].
    pub subject: String,
    /// The `Message-ID`, without angle brackets, or empty.
    pub message_id: String,
    /// The plain text body, at most [`TEXT_CHARS`].
    pub text: String,
    /// Why this message gets no automatic answer, read from its headers.
    pub no_reply: Option<NoReply>,
}

/// Why a message gets no automatic answer. Kept beside it, so pane says
/// why the person heard nothing yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoReply {
    /// An empty envelope sender: a bounce or delivery report.
    Bounce,
    /// A sender address that is a program (`mailer-daemon@`, `no-reply@`).
    Program,
    /// `Auto-Submitted` other than `no`, or an Outlook out-of-office.
    Automatic,
    /// `Precedence: bulk`, `junk` or `list`, or a `List-Id`.
    Bulk,
    /// A delivery or read report (`multipart/report`).
    Report,
    /// SPF or DMARC failed.
    Unauthenticated,
    /// The sender already had an automatic answer in the last day.
    AlreadyAnswered,
    /// The daily cap on automatic answers is reached.
    DailyCap,
    /// Cloudflare refused to send it.
    SendFailed,
}

impl NoReply {
    pub const ALL: [Self; 9] = [
        Self::Bounce,
        Self::Program,
        Self::Automatic,
        Self::Bulk,
        Self::Report,
        Self::Unauthenticated,
        Self::AlreadyAnswered,
        Self::DailyCap,
        Self::SendFailed,
    ];

    /// The name kept in the `reply` column.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Bounce => "bounce",
            Self::Program => "program",
            Self::Automatic => "automatic",
            Self::Bulk => "bulk",
            Self::Report => "report",
            Self::Unauthenticated => "unauthenticated",
            Self::AlreadyAnswered => "already_answered",
            Self::DailyCap => "daily_cap",
            Self::SendFailed => "send_failed",
        }
    }

    /// What pane says.
    #[must_use]
    pub fn says(self) -> &'static str {
        match self {
            Self::Bounce => "a bounce, not answered",
            Self::Program => "from a program address, not answered",
            Self::Automatic => "an automatic message, not answered",
            Self::Bulk => "bulk or list mail, not answered",
            Self::Report => "a delivery report, not answered",
            Self::Unauthenticated => "sender failed SPF or DMARC, not answered",
            Self::AlreadyAnswered => "sender was answered in the last day",
            Self::DailyCap => "daily cap on answers reached, not answered",
            Self::SendFailed => "the automatic answer failed to send",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|n| n.name() == name)
    }
}

/// Local parts that are programs, not people (RFC 3834 section 2 and
/// common practice).
const PROGRAM_LOCAL_PARTS: [&str; 8] = [
    "mailer-daemon",
    "postmaster",
    "no-reply",
    "noreply",
    "do-not-reply",
    "donotreply",
    "bounce",
    "bounces",
];

/// Whether an envelope sender is a usable address to answer: one `@`,
/// no spaces or line breaks, short enough for SMTP.
#[must_use]
pub fn answerable_address(address: &str) -> bool {
    let a = address.trim();
    a.len() <= 254
        && a.matches('@').count() == 1
        && !a.starts_with('@')
        && !a.ends_with('@')
        && !a.chars().any(|c| {
            c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | ',' | ';' | '"')
        })
}

/// Why the envelope sender alone rules out an answer.
#[must_use]
pub fn sender_rules_out(envelope_from: &str) -> Option<NoReply> {
    let a = envelope_from
        .trim()
        .trim_matches(['<', '>'])
        .to_ascii_lowercase();
    if a.is_empty() {
        return Some(NoReply::Bounce);
    }
    if !answerable_address(&a) {
        return Some(NoReply::Program);
    }
    let local = a.split('@').next().unwrap_or_default();
    let program = PROGRAM_LOCAL_PARTS.contains(&local)
        || local.starts_with("owner-")
        || local.ends_with("-request")
        || local.starts_with("bounce+")
        || local.starts_with("bounces+");
    program.then_some(NoReply::Program)
}

/// One-line text: line breaks and controls become spaces, runs of spaces
/// one, at most `max` characters.
#[must_use]
pub fn one_line(text: &str, max: usize) -> String {
    let mut out = String::new();
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() || c.is_control() {
            space = !out.is_empty();
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        out.push(c);
    }
    out.chars().take(max).collect()
}

/// The verdict a header such as `Authentication-Results` gives for a
/// method (`spf`, `dmarc`): the word after `method=`, lowercased.
fn verdicts<'a>(value: &'a str, method: &'a str) -> impl Iterator<Item = String> + 'a {
    let needle = format!("{method}=");
    value
        .split([';', ' ', '\t', '\r', '\n'])
        .filter_map(move |part| {
            part.trim()
                .to_ascii_lowercase()
                .strip_prefix(&needle)
                .map(|v| v.trim_matches(['(', ')']).to_string())
        })
        .collect::<Vec<_>>()
        .into_iter()
}

/// Whether the headers say SPF or DMARC failed. `None` verdict (no such
/// header) is not a failure: Cloudflare's `reply()` checks DMARC again.
fn auth_failed(results: &[String]) -> bool {
    results.iter().any(|value| {
        verdicts(value, "dmarc").any(|v| v == "fail") || verdicts(value, "spf").any(|v| v == "fail")
    })
}

fn header_text(message: &mail_parser::Message<'_>, name: &str) -> Vec<String> {
    message
        .headers()
        .iter()
        .filter(|h| h.raw_name().eq_ignore_ascii_case(name))
        .map(|h| String::from_utf8_lossy(h.raw_value()).trim().to_string())
        .collect()
}

/// Why the headers rule out an answer.
fn headers_rule_out(message: &mail_parser::Message<'_>) -> Option<NoReply> {
    let first = |name: &str| {
        header_text(message, name)
            .into_iter()
            .next()
            .map(|v| v.to_ascii_lowercase())
    };
    if first("Auto-Submitted").is_some_and(|v| !v.starts_with("no")) {
        return Some(NoReply::Automatic);
    }
    if first("X-Auto-Response-Suppress")
        .is_some_and(|v| v.contains("all") || v.contains("autoreply") || v.contains("oof"))
    {
        return Some(NoReply::Automatic);
    }
    if first("Precedence").is_some_and(|v| matches!(v.as_str(), "bulk" | "junk" | "list")) {
        return Some(NoReply::Bulk);
    }
    if !header_text(message, "List-Id").is_empty()
        || !header_text(message, "List-Unsubscribe").is_empty()
    {
        return Some(NoReply::Bulk);
    }
    if first("Content-Type").is_some_and(|v| v.starts_with("multipart/report")) {
        return Some(NoReply::Report);
    }
    let mut results = header_text(message, "Authentication-Results");
    results.extend(header_text(message, "ARC-Authentication-Results"));
    results.extend(header_text(message, "Received-SPF").into_iter().map(|v| {
        // `Received-SPF: fail (...)` names its verdict first.
        let word = v.split_whitespace().next().unwrap_or_default().to_string();
        format!("spf={word}")
    }));
    auth_failed(&results).then_some(NoReply::Unauthenticated)
}

/// Reads a raw message. A message that doesn't parse still keeps its raw
/// bytes, and pane shows it with an empty subject.
#[must_use]
pub fn parse(raw: &[u8], envelope_from: &str) -> Parsed {
    let sender = sender_rules_out(envelope_from);
    let Some(message) = MessageParser::default().parse(raw) else {
        return Parsed {
            no_reply: sender,
            ..Parsed::default()
        };
    };
    let (from, from_name) = message
        .from()
        .and_then(|list| list.first())
        .map(|m| {
            (
                m.address().unwrap_or_default().to_ascii_lowercase(),
                one_line(m.name().unwrap_or_default(), SUBJECT_CHARS),
            )
        })
        .unwrap_or_default();
    let text = message
        .body_text(0)
        .map(|t| t.chars().take(TEXT_CHARS).collect())
        .unwrap_or_default();
    Parsed {
        from: one_line(&from, 254),
        from_name,
        subject: one_line(message.subject().unwrap_or_default(), SUBJECT_CHARS),
        message_id: one_line(
            message
                .message_id()
                .unwrap_or_default()
                .trim_matches(['<', '>']),
            250,
        ),
        text,
        no_reply: sender.or_else(|| headers_rule_out(&message)),
    }
}
