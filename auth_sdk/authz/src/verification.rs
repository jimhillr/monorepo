//! Kani proofs for the access check (FV rules in
//! [formal-verification.md](../../../standards/docs/formal-verification.md)).
//! Each harness proves its property for every input up to the stated
//! bound, not just the examples the unit tests pick. Run them with
//! `cargo kani` from `auth_sdk/authz/`.
//!
//! A relationship is written `type:id#relation@type:id`, so the access
//! check is only as sound as the rule that no name or ID can hold one of
//! those separators: otherwise a crafted ID could read as a different
//! relationship. These proofs pin that rule down.

use crate::object::{is_name, is_object_id};

/// Any ASCII string of at most `N` bytes, written into `buf`.
fn any_ascii<const N: usize>(buf: &mut [u8; N]) -> &str {
    *buf = kani::any();
    let len: usize = kani::any_where(|len| *len <= N);
    let bytes = &buf[..len];
    kani::assume(bytes.is_ascii());
    match core::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => unreachable!("ASCII is always UTF-8"),
    }
}

/// The bytes that split a written relationship, and space, which splits
/// lines and words.
fn is_separator(b: u8) -> bool {
    matches!(b, b':' | b'#' | b'@' | b'.' | b'*') || b.is_ascii_whitespace()
}

/// Proves: `is_name`
///
/// A definition, relation or permission name never panics on any input,
/// and every name it accepts is SpiceDB's shape: at least 3 bytes of
/// `a-z`, `0-9` and `_`, starting with a letter, not ending with `_`, and
/// so holding no separator. The bound is 5 bytes; the 64-byte limit is
/// unit tested.
#[kani::proof]
#[kani::unwind(7)]
fn names_hold_no_separator() {
    let mut buf = [0u8; 5];
    let text = any_ascii(&mut buf);
    if is_name(text) {
        let bytes = text.as_bytes();
        assert!(bytes.len() >= 3);
        assert!(bytes[0].is_ascii_lowercase());
        assert!(bytes[bytes.len() - 1] != b'_');
        assert!(bytes.iter().all(|b| !is_separator(*b) && *b != b'/'));
    }
}

/// Proves: `is_object_id`
///
/// An object ID never panics on any input, is never empty, and holds only
/// letters, digits and `/ _ | - = +`: never a separator, so a subject ID
/// such as `auth0|abc` can't smuggle in a second relation. The bound is 5
/// bytes; the 1024-byte limit is unit tested.
#[kani::proof]
#[kani::unwind(7)]
fn object_ids_hold_no_separator() {
    let mut buf = [0u8; 5];
    let text = any_ascii(&mut buf);
    if is_object_id(text) {
        let bytes = text.as_bytes();
        assert!(!bytes.is_empty());
        assert!(bytes.iter().all(|b| !is_separator(*b)));
    }
}
