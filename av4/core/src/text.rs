//! How the old program cleaned what was typed into number boxes.
//!
//! Ported from `Gfs_Strip_Non_Numerics`, `Gfc_Strip_To_Currency` and
//! `Gfs_Strip_Non_Numerics_Signed` in `Av4_Common.bas`.

use crate::money::Money;

/// Keeps the digits and points of what was typed and drops the rest, so
/// "(555) 123-4567" becomes "5551234567" and "$1,234.50" becomes
/// "1234.50".
#[must_use]
pub fn digits_and_points(typed: &str) -> String {
    typed
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect()
}

/// Like [`digits_and_points`] but always signed: a minus anywhere in the
/// text makes the number negative, and a positive number gets a plus.
/// "12-" becomes "-12" and "12" becomes "+12".
#[must_use]
pub fn signed_digits_and_points(typed: &str) -> String {
    let sign = if typed.contains('-') { '-' } else { '+' };
    format!("{sign}{}", digits_and_points(typed))
}

/// Reads an amount of money out of what was typed: the digits, points
/// and minus signs are kept and read as a number, so "$1,234.50" is
/// 1234.50, and "-5" and "5-" are both -5. An amount with more than four
/// decimals is rounded the way the old `Currency` type rounded it.
///
/// `None` when what is left is not a number ("free", "1-2"). The old
/// program showed its error box there; the screen says so instead.
#[must_use]
pub fn typed_money(typed: &str) -> Option<Money> {
    let mut kept: String = typed
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    // Visual Basic read a minus sign after the number as one before it.
    if !kept.starts_with('-')
        && let Some(front) = kept.strip_suffix('-')
    {
        kept = format!("-{front}");
    }
    if let Some(amount) = Money::parse(&kept) {
        return Some(amount);
    }
    // More than four decimals: keep four and let the fifth decide.
    let (whole, fraction) = kept.split_once('.')?;
    if fraction.len() <= 4 || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let base = Money::parse(&format!("{whole}.{}", &fraction[..4]))?;
    let rest = fraction[4..].trim_end_matches('0');
    let last_is_odd = base.raw() % 2 != 0;
    let up = match rest.chars().next() {
        Some(first) if first > '5' => true,
        Some('5') => rest.len() > 1 || last_is_odd,
        _ => false,
    };
    let step = Money::from_raw(if kept.starts_with('-') { -1 } else { 1 });
    Some(if up { base + step } else { base })
}

/// The first `limit` characters, as the old `Left(text, limit)`.
#[must_use]
pub fn left(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}
