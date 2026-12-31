//! Which column names say they hold a way to reach a person
//! ([account-ids.md](../../standards/docs/account-ids.md) PID-102): an
//! email, a mail address or a phone number. Only an open request or
//! invitation may keep one, in its declared column ([`crate::requests`]).
//!
//! It reads names, not contents: an email inside a note isn't caught.

use crate::schema::{Column, Kind};

/// Columns older than the rule, by table and column. Never add one: the
/// list only shrinks, and it is empty once Blue Eel keeps no emails
/// ([standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md),
/// "Moving Blue Eel").
const EXCEPTIONS: [(&str, &str); 5] = [
    // Until sparkhill/issues/blue-eel-emails-1-add.md declares it as a
    // request.
    ("blue_eel_grant_requests", "email"),
    // The roles library's own requests, which `product_db` only copies.
    ("blue_eel_access_requests", "email"),
    // Until sparkhill/issues/blue-eel-emails-3-remove.md removes them.
    ("blue_eel_access_grants", "email"),
    ("blue_eel_adult_seen", "email"),
    ("blue_eel_appointments", "email"),
];

/// Whether `table` may not have `column`, because its name says it holds
/// an email, a mail address or a phone number.
pub(crate) fn refused(table: &str, column: &Column) -> bool {
    names_contact(column.name, column.kind) && !EXCEPTIONS.contains(&(table, column.name))
}

/// Text named like an email or mail address (`email`, `work_email`,
/// `mail_to`, `from_addr`), or a phone number, which a number can hold
/// too (`phone`, `mobile`). A time or a count about one, such as
/// `email_sent_at`, holds no address.
fn names_contact(name: &str, kind: Kind) -> bool {
    let words: Vec<&str> = name
        .split('_')
        .map(|word| word.trim_end_matches(|c: char| c.is_ascii_digit()))
        .collect();
    let last = words.last().copied().unwrap_or_default();
    let phone = |word: &str| {
        matches!(
            word,
            "phone"
                | "phones"
                | "phonenumber"
                | "telephone"
                | "tel"
                | "cell"
                | "cellphone"
                | "mobile"
        )
    };
    if kind != Kind::Text {
        return phone(last) || (matches!(last, "number" | "no") && words.iter().any(|w| phone(w)));
    }
    let address =
        |word: &str| word.contains("email") || matches!(word, "addr" | "address" | "addresses");
    let mail_to = words
        .windows(2)
        .any(|pair| matches!(pair[0], "mail" | "envelope") && matches!(pair[1], "to" | "from"));
    words.iter().any(|word| address(word) || phone(word)) || last == "mail" || mail_to
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_names_that_say_email_mail_or_phone_are_found() {
        for name in [
            "email",
            "email2",
            "emails",
            "work_email",
            "email_hash",
            "useremail",
            "e_mail",
            "mail",
            "mail_to",
            "mail_address",
            "from_addr",
            "envelope_from",
            "address",
            "phone",
            "phone_number",
            "telephone",
            "mobile",
        ] {
            assert!(names_contact(name, Kind::Text), "{name}");
        }
        for name in ["phone", "mobile", "phone_number", "guardian_phone"] {
            assert!(names_contact(name, Kind::Integer), "{name}");
        }
    }

    #[test]
    fn test_other_names_are_left_alone() {
        for name in [
            "sub",
            "name",
            "label",
            "mail_id",
            "about",
            "phonetic",
            "microphone",
            "hotel",
            "code",
        ] {
            assert!(!names_contact(name, Kind::Text), "{name}");
        }
        for name in ["email_sent_at", "emails_today", "phone_checked_at"] {
            assert!(!names_contact(name, Kind::Integer), "{name}");
        }
    }
}
