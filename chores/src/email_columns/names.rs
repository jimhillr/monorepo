//! Which column names say they hold a way to reach a person. The same words
//! as `product_db`'s own refusal (`product_db/src/contact.rs`), which only
//! covers tables made through it: change both together.

/// Text named like an email or mail address (`email`, `mail_to`,
/// `from_addr`, `envelope_from`), or a phone number, which a number can hold
/// too. A time or a count about one, such as `email_sent_at INTEGER`, holds
/// no address. `kind` is the declared type, in any case.
pub fn names_contact(name: &str, kind: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let words: Vec<&str> = name
        .split('_')
        .map(|w| w.trim_end_matches(|c: char| c.is_ascii_digit()))
        // `phone_1`: a number on its own says nothing.
        .filter(|w| !w.is_empty())
        .collect();
    let last = words.last().copied().unwrap_or_default();
    if is_number(kind) {
        return phone(last) || (matches!(last, "number" | "no") && words.iter().any(|w| phone(w)));
    }
    let mail_to = words
        .windows(2)
        .any(|p| matches!(p[0], "mail" | "envelope") && matches!(p[1], "to" | "from"));
    words.iter().any(|w| address(w) || phone(w)) || last == "mail" || mail_to
}

fn address(word: &str) -> bool {
    word.contains("email") || matches!(word, "addr" | "address" | "addresses")
}

fn phone(word: &str) -> bool {
    matches!(
        word,
        "phone" | "phones" | "phonenumber" | "telephone" | "tel" | "cell" | "cellphone" | "mobile"
    )
}

/// SQLite's rule for a number's column: the type names one of these.
fn is_number(kind: &str) -> bool {
    let kind = kind.to_ascii_uppercase();
    ["INT", "REAL", "FLOAT", "DOUBLE", "NUMERIC", "BOOL", "DATE"]
        .iter()
        .any(|n| kind.contains(n))
}

#[cfg(test)]
mod tests {
    use super::names_contact;

    #[test]
    fn names_that_say_email_mail_or_phone_are_found() {
        for name in [
            "email",
            "Email",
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
            "phone_1",
            "phone_number",
            "telephone",
            "mobile",
        ] {
            assert!(names_contact(name, "TEXT"), "{name}");
            assert!(names_contact(name, ""), "{name} with no type");
        }
        for name in ["phone", "mobile", "phone_number", "guardian_phone"] {
            assert!(names_contact(name, "INTEGER"), "{name}");
        }
    }

    #[test]
    fn other_names_are_left_alone() {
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
            assert!(!names_contact(name, "TEXT"), "{name}");
        }
        for name in ["email_sent_at", "emails_today", "phone_checked_at"] {
            assert!(!names_contact(name, "INTEGER"), "{name}");
        }
    }
}
