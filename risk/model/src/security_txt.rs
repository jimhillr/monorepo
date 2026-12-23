//! `security.txt` (RFC 9116): the one source file every site serves at
//! `/.well-known/security.txt`, and the rules both the repo check and the
//! weekly live check hold it to (THR-014).
//!
//! Every site's deploy copies [`SOURCE`] into its static output
//! (`standards/tasks/cloudflare-pages.toml`,
//! `cloudflare-worker-assets.toml`, `bevy-game.toml`), so the text can't
//! drift between sites.

use crate::Date;

/// The source file, repo-relative.
pub const SOURCE: &str = "risk/docs/security.txt";

/// Where every origin serves it.
pub const WELL_KNOWN: &str = "/.well-known/security.txt";

/// The live check warns this many days before `Expires`, so there is time
/// to bump it and redeploy every site.
pub const RENEW_DAYS: i64 = 30;

/// RFC 9116 section 2.5.5 recommends an `Expires` less than a year out.
pub const MAX_DAYS: i64 = 366;

/// The domains a `Contact` or `Policy` may point at: our own, never a
/// personal inbox or a git host (the repository goes private).
pub const OWN_DOMAINS: [&str; 1] = ["jimhillr.com"];

/// The fields that matter, as written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SecurityTxt {
    pub contacts: Vec<String>,
    pub expires: Vec<String>,
    pub policies: Vec<String>,
}

/// Reads the fields, ignoring comments, blank lines and fields we don't
/// check. Field names are case-insensitive (RFC 9116 section 2.4).
#[must_use]
pub fn parse(text: &str) -> SecurityTxt {
    let mut out = SecurityTxt::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().to_string();
        match name.trim().to_ascii_lowercase().as_str() {
            "contact" => out.contacts.push(value),
            "expires" => out.expires.push(value),
            "policy" => out.policies.push(value),
            _ => {}
        }
    }
    out
}

/// The date part of an RFC 3339 `Expires` value (`2027-11-30T00:00:00Z`).
fn expires_date(value: &str) -> Option<Date> {
    if !value.contains('T') {
        return None;
    }
    value.get(..10)?.parse().ok()
}

/// The host of an `https://` URI, lowercase.
fn https_host(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("https://")?;
    let host = rest.split(['/', ':', '?', '#']).next()?;
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

fn own(host: &str) -> bool {
    OWN_DOMAINS
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

/// Whether a `Contact` is on our own domain: a `mailto:` address or an
/// `https://` page.
fn own_contact(contact: &str) -> bool {
    if let Some(address) = contact.strip_prefix("mailto:") {
        return address
            .rsplit_once('@')
            .is_some_and(|(_, d)| own(&d.to_ascii_lowercase()));
    }
    https_host(contact).is_some_and(|h| own(&h))
}

/// Every way `text` breaks the rules on `today`, one sentence each: no
/// `Contact`, or one off our own domains; not exactly one `Expires`, or
/// one that is past or more than a year out; no `Policy`, or one that
/// isn't an `https://` page on our own domains.
#[must_use]
pub fn problems(text: &str, today: Date) -> Vec<String> {
    let txt = parse(text);
    let mut out = Vec::new();
    if txt.contacts.is_empty() {
        out.push("has no Contact".to_string());
    }
    for c in txt.contacts.iter().filter(|c| !own_contact(c)) {
        out.push(format!(
            "Contact `{c}` isn't a mailto: or https:// address on {}",
            OWN_DOMAINS.join(", ")
        ));
    }
    match txt.expires.as_slice() {
        [one] => match expires_date(one) {
            None => out.push(format!("Expires `{one}` isn't an RFC 3339 date and time")),
            Some(date) => {
                let left = date.days() - today.days();
                if left < 0 {
                    out.push(format!("expired on {date}"));
                } else if left > MAX_DAYS {
                    out.push(format!(
                        "Expires {date} is more than a year out (RFC 9116 2.5.5)"
                    ));
                }
            }
        },
        [] => out.push("has no Expires".to_string()),
        _ => out.push("has more than one Expires".to_string()),
    }
    if txt.policies.is_empty() {
        out.push("has no Policy".to_string());
    }
    for p in txt
        .policies
        .iter()
        .filter(|p| !https_host(p).is_some_and(|h| own(&h)))
    {
        out.push(format!(
            "Policy `{p}` isn't an https:// page on {}",
            OWN_DOMAINS.join(", ")
        ));
    }
    out
}

/// Days until `Expires`, when it parses.
#[must_use]
pub fn days_left(text: &str, today: Date) -> Option<i64> {
    let txt = parse(text);
    let [one] = txt.expires.as_slice() else {
        return None;
    };
    expires_date(one).map(|d| d.days() - today.days())
}

/// [`problems`], plus a reminder within [`RENEW_DAYS`] of `Expires`: what
/// the weekly live check reports for one origin.
#[must_use]
pub fn live_problems(text: &str, today: Date) -> Vec<String> {
    let mut out = problems(text, today);
    if let Some(left) = days_left(text, today).filter(|l| (0..RENEW_DAYS).contains(l)) {
        out.push(format!(
            "expires in {left} days: bump Expires in {SOURCE} and redeploy every site"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "# comment\nContact: mailto:security@jimhillr.com\nExpires: 2027-11-30T00:00:00Z\nPreferred-Languages: en\nPolicy: https://www.jimhillr.com/security\n";

    fn day(s: &str) -> Date {
        s.parse().expect("date")
    }

    #[test]
    fn test_the_source_file_passes_today() {
        let text = include_str!("../../docs/security.txt");
        assert_eq!(problems(text, day("2026-12-23")), Vec::<String>::new());
    }

    #[test]
    fn test_a_good_file_has_no_problems() {
        assert!(problems(GOOD, day("2026-12-23")).is_empty());
        assert!(live_problems(GOOD, day("2026-12-23")).is_empty());
    }

    #[test]
    fn test_personal_and_git_host_contacts_fail() {
        let bad = GOOD
            .replace("security@jimhillr.com", "someone@gmail.com")
            .replace(
                "https://www.jimhillr.com/security",
                "https://github.com/jimhillr/monorepo/security/policy",
            );
        let found = problems(&bad, day("2026-12-23"));
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].starts_with("Contact `mailto:someone@gmail.com`"));
        assert!(found[1].starts_with("Policy `https://github.com"));
    }

    #[test]
    fn test_an_https_contact_on_our_domain_passes() {
        let page = GOOD.replace(
            "mailto:security@jimhillr.com",
            "https://www.jimhillr.com/security",
        );
        assert!(problems(&page, day("2026-12-23")).is_empty());
    }

    #[test]
    fn test_expires_must_be_one_date_within_a_year() {
        assert_eq!(problems(GOOD, day("2027-12-01")), ["expired on 2027-11-30"]);
        assert_eq!(
            problems(GOOD, day("2026-11-01")),
            ["Expires 2027-11-30 is more than a year out (RFC 9116 2.5.5)"]
        );
        let none = GOOD.replace("Expires: 2027-11-30T00:00:00Z\n", "");
        assert_eq!(problems(&none, day("2026-12-23")), ["has no Expires"]);
        let date_only = GOOD.replace("2027-11-30T00:00:00Z", "2027-11-30");
        assert_eq!(
            problems(&date_only, day("2026-12-23")),
            ["Expires `2027-11-30` isn't an RFC 3339 date and time"]
        );
    }

    #[test]
    fn test_the_live_check_reminds_thirty_days_ahead() {
        assert!(live_problems(GOOD, day("2027-10-31")).is_empty());
        assert_eq!(
            live_problems(GOOD, day("2027-11-01")),
            ["expires in 29 days: bump Expires in risk/docs/security.txt and redeploy every site"]
        );
    }

    #[test]
    fn test_missing_fields_are_named() {
        assert_eq!(
            problems("Expires: 2027-11-30T00:00:00Z\n", day("2026-12-23")),
            ["has no Contact", "has no Policy"]
        );
    }
}
