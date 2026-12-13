//! Pairing links (sparkhill decision 0006 item 4): a guardian's pairing
//! code from the management app, as a link that opens Blue Eel on the
//! learner's device:
//!
//! `https://blue-eel.jimhillr.com/#pair=v1;K7M2QX9PWR`
//!
//! The code rides in the address's fragment, which the browser never sends
//! to any server; Blue Eel reads it here, sends it once with the device's
//! learner key, and takes it off the address. A code works for 10 minutes
//! and only once, so the link is worth nothing after it is used.

/// Where the fragment starts, after `#`.
const PREFIX: &str = "pair=";

/// The link format's version.
const VERSION: &str = "v1";

/// The letters and digits a code uses: no 0, 1, I or O to misread. The
/// same as the management Worker's (`src/guardians/check.rs`).
const ALPHABET: &str = "23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

/// How many characters a code has.
pub const CODE_LENGTH: usize = 10;

/// A code as typed or read: upper case, spaces and hyphens dropped, if it
/// can be one.
#[must_use]
pub fn code(typed: &str) -> Option<String> {
    let code: String = typed
        .chars()
        .filter(|c| !matches!(c, ' ' | '-'))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    (code.len() == CODE_LENGTH && code.chars().all(|c| ALPHABET.contains(c))).then_some(code)
}

/// A code in groups people read aloud and type easily: `K7M2-QX9P-WR`.
#[must_use]
pub fn spaced(code: &str) -> String {
    code.chars()
        .enumerate()
        .fold(String::new(), |mut out, (i, c)| {
            if i > 0 && i % 4 == 0 {
                out.push('-');
            }
            out.push(c);
            out
        })
}

/// The link that opens Blue Eel at `base` to pair with `code`.
#[must_use]
pub fn link(base: &str, code: &str) -> String {
    format!("{}/#{PREFIX}{VERSION};{code}", base.trim_end_matches('/'))
}

/// The code in an address's fragment (with or without its `#`), or
/// `None` when it isn't a pairing link this version of Blue Eel reads.
#[must_use]
pub fn parse(fragment: &str) -> Option<String> {
    let fragment = fragment.strip_prefix('#').unwrap_or(fragment);
    let rest = fragment.strip_prefix(PREFIX)?;
    let (version, typed) = rest.split_once(';')?;
    if version != VERSION || typed.len() > 2 * CODE_LENGTH {
        return None;
    }
    code(typed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_carries_the_code_after_the_hash() {
        let link = link("https://blue-eel.jimhillr.com/", "K7M2QX9PWR");
        assert_eq!(link, "https://blue-eel.jimhillr.com/#pair=v1;K7M2QX9PWR");
        let fragment = link.split_once('#').map(|(_, f)| f).unwrap_or_default();
        assert_eq!(parse(fragment).as_deref(), Some("K7M2QX9PWR"));
        assert_eq!(
            parse(&format!("#{fragment}")).as_deref(),
            Some("K7M2QX9PWR")
        );
    }

    #[test]
    fn only_a_well_formed_code_is_read() {
        assert_eq!(parse("pair=v1;k7m2-qx9p-wr").as_deref(), Some("K7M2QX9PWR"));
        for bad in [
            "",
            "setup=v1;tracing-check=points",
            "pair=v2;K7M2QX9PWR",
            "pair=v1;K7M2QX9PW",
            "pair=v1;K7M2QX9PW0",
            "pair=v1;K7M2QX9PWRR",
            "pair=v1",
            "pair=v1;K7M2QX9PWR<script>",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_code_reads_in_groups_of_four() {
        assert_eq!(spaced("K7M2QX9PWR"), "K7M2-QX9P-WR");
        assert_eq!(code(&spaced("K7M2QX9PWR")).as_deref(), Some("K7M2QX9PWR"));
    }
}
