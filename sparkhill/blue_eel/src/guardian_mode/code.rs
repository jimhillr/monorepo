//! Invite codes as people read and type them. The Worker makes them from
//! 32 letters and digits with no 0, 1, I or O to misread
//! (`../../blue_eel_manage_worker/src/guardians/check.rs`).

/// The letters and digits a code uses.
const ALPHABET: &str = "23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

/// How many characters a code has.
const LENGTH: usize = 10;

/// A code as typed: upper case, spaces and hyphens dropped, if it can be
/// one.
#[must_use]
pub fn typed(text: &str) -> Option<String> {
    let code: String = text
        .chars()
        .filter(|c| !matches!(c, ' ' | '-'))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    (code.len() == LENGTH && code.chars().all(|c| ALPHABET.contains(c))).then_some(code)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_reads_in_groups_and_types_back() {
        assert_eq!(spaced("K7M2QX9PWR"), "K7M2-QX9P-WR");
        assert_eq!(typed("k7m2-qx9p-wr").as_deref(), Some("K7M2QX9PWR"));
        for bad in ["", "K7M2QX9PW", "K7M2QX9PW0", "K7M2QX9PWRR", "K7M2QX9PW<"] {
            assert_eq!(typed(bad), None, "{bad}");
        }
    }
}
