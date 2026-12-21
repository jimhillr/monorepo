//! Resource IDs, `jhr-<type>-<lifecycle>-<id>` (NAM-202, NAM-209 in
//! standards/docs/name-mutability.md).

use std::fmt;

use anyhow::{Result, bail};

/// The two-letter resource types ("Resource types" in the standard). Add
/// one there and here in the same PR.
pub const TYPES: &[&str] = &["db", "os", "kv", "qu", "sv", "ca", "lg", "sc", "cp"];

/// Lowercase Crockford base32: `0-9` and `a-z` without `i`, `l`, `o`, `u`.
pub const ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

/// How many random characters end a resource ID.
pub const ID_LEN: usize = 8;

/// A parsed resource ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceId {
    pub kind: String,
    pub lifecycle: String,
    pub random: String,
}

impl fmt::Display for ResourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "jhr-{}-{}-{}", self.kind, self.lifecycle, self.random)
    }
}

/// Why a name is not a resource ID, with the rule it breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdError {
    pub rule: &'static str,
    pub why: String,
}

/// Whether `code` is a lifecycle code: `p`, `s`, `d` or `l` and a rank
/// from 1 (NAM-209).
pub fn is_lifecycle(code: &str) -> bool {
    let mut chars = code.chars();
    let letter_ok = matches!(chars.next(), Some('p' | 's' | 'd' | 'l'));
    let rank = chars.as_str();
    letter_ok
        && !rank.is_empty()
        && !rank.starts_with('0')
        && rank.chars().all(|c| c.is_ascii_digit())
}

/// Whether `kind` is one of the listed resource types.
pub fn is_type(kind: &str) -> bool {
    TYPES.contains(&kind)
}

/// Parse a resource ID.
pub fn parse(name: &str) -> Result<ResourceId, IdError> {
    let bad = |rule, why: String| Err(IdError { rule, why });
    let parts: Vec<&str> = name.split('-').collect();
    let [prefix, kind, lifecycle, random] = parts.as_slice() else {
        return bad(
            "NAM-202",
            "a resource ID has four parts, jhr-<type>-<lifecycle>-<id>".into(),
        );
    };
    if *prefix != "jhr" {
        return bad("NAM-202", "a resource ID starts with `jhr-`".into());
    }
    if !is_type(kind) {
        return bad(
            "NAM-202",
            format!("`{kind}` is not a resource type ({})", TYPES.join(", ")),
        );
    }
    if !is_lifecycle(lifecycle) {
        return bad(
            "NAM-209",
            format!("`{lifecycle}` is not a lifecycle code (p, s, d or l and a rank, such as p1)"),
        );
    }
    if random.len() != ID_LEN || !random.bytes().all(|b| ALPHABET.contains(&b)) {
        return bad(
            "NAM-202",
            format!(
                "`{random}` is not {ID_LEN} lowercase Crockford base32 characters \
                 (0-9, a-z without i, l, o, u)"
            ),
        );
    }
    Ok(ResourceId {
        kind: (*kind).to_string(),
        lifecycle: (*lifecycle).to_string(),
        random: (*random).to_string(),
    })
}

/// Turn random bytes into a resource ID's random part.
pub fn encode(bytes: [u8; ID_LEN]) -> String {
    bytes
        .iter()
        .map(|b| char::from(ALPHABET[usize::from(b & 31)]))
        .collect()
}

/// A fresh resource ID of this type and lifecycle that `taken` doesn't
/// hold. `random` fills the bytes (the OS generator outside tests).
pub fn fresh(
    kind: &str,
    lifecycle: &str,
    taken: &dyn Fn(&str) -> bool,
    random: &mut dyn FnMut(&mut [u8; ID_LEN]) -> Result<()>,
) -> Result<ResourceId> {
    if !is_type(kind) {
        bail!("`{kind}` is not a resource type ({})", TYPES.join(", "));
    }
    if !is_lifecycle(lifecycle) {
        bail!("`{lifecycle}` is not a lifecycle code (p, s, d or l and a rank, such as p1)");
    }
    for _ in 0..16 {
        let mut bytes = [0u8; ID_LEN];
        random(&mut bytes)?;
        let id = ResourceId {
            kind: kind.to_string(),
            lifecycle: lifecycle.to_string(),
            random: encode(bytes),
        };
        if !taken(&id.to_string()) {
            return Ok(id);
        }
    }
    bail!("no unused resource ID after 16 tries")
}
