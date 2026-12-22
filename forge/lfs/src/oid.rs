//! Git LFS object IDs: the SHA-256 of a file's bytes, as 64 lowercase hex
//! characters, and the key each object is stored under.

use sha2::{Digest, Sha256};

/// A Git LFS object ID: 64 lowercase hex characters naming a SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Oid(String);

impl Oid {
    /// Parses an object ID, refusing anything but 64 lowercase hex
    /// characters, so a client can never name a key outside the layout.
    pub fn parse(text: &str) -> Option<Self> {
        let ok = text.len() == 64
            && text
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        ok.then(|| Self(text.to_owned()))
    }

    /// The SHA-256 of `bytes` as an object ID.
    pub fn of(bytes: &[u8]) -> Self {
        Self(hex(&Sha256::digest(bytes)))
    }

    /// The 64 hex characters.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The 32 bytes of the SHA-256, for stores that check a binary digest.
    pub fn digest(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for (i, pair) in self.0.as_bytes().chunks(2).enumerate() {
            if let (Some(slot), [hi, lo]) = (out.get_mut(i), pair) {
                *slot = (nibble(*hi) << 4) | nibble(*lo);
            }
        }
        out
    }

    /// The storage key, `ab/cd/abcd…`, the layout Git LFS's own servers and
    /// Forgejo use (forge decision 0021 point 2).
    pub fn key(&self) -> String {
        let s = &self.0;
        format!("{}/{}/{}", &s[0..2], &s[2..4], s)
    }
}

impl std::fmt::Display for Oid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Lowercase hex of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(char::from(DIGITS[usize::from(b >> 4)]));
        out.push(char::from(DIGITS[usize::from(b & 0x0f)]));
    }
    out
}

fn nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    #[test]
    fn hashes_and_keys() {
        let oid = Oid::of(b"hello");
        assert_eq!(oid.as_str(), HELLO);
        assert_eq!(oid.key(), format!("2c/f2/{HELLO}"));
        assert_eq!(hex(&oid.digest()), HELLO);
    }

    #[test]
    fn refuses_anything_but_lowercase_sha256_hex() {
        assert!(Oid::parse(HELLO).is_some());
        assert!(Oid::parse(&HELLO.to_uppercase()).is_none());
        assert!(Oid::parse(&HELLO[1..]).is_none());
        assert!(Oid::parse(&format!("../{}", &HELLO[3..])).is_none());
        assert!(Oid::parse("").is_none());
    }
}
