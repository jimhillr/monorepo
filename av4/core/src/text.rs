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

/// Whether Visual Basic's `IsNumeric` said yes to a text, as the old
/// program asked before it treated a cell as a number.
///
/// It says yes to much more than digits: spaces at the ends, one sign in
/// front or behind, a dollar sign in front or behind, brackets for a
/// negative, thousands commas among the whole digits, one point, a power
/// of ten after `e` or `d`, and `&H` and `&O` numbers. So "$1,234.50",
/// "(5)", "5-", "12.345" and "1e3" are numbers; "", ".", "1 2", "5%" and
/// "12A456" are not, and neither is a number too large to hold.
///
/// Worked out from the Visual Basic documentation. The corners (a space
/// between a sign and the digits, a comma in an odd place) are still to
/// be checked against the original on Windows.
#[must_use]
pub fn is_numeric(typed: &str) -> bool {
    let text = typed.trim_matches([' ', '\t', '\r', '\n']);
    if let Some(after) = text.strip_prefix('&') {
        return based_number(after).is_some_and(|(_, rest)| rest.is_empty() || rest == "&");
    }
    let mut rest = text;
    let mut signed = false;
    let mut dollar = false;
    let mut bracket = false;
    // What may stand before the digits, each once and in any order.
    loop {
        if let Some(after) = rest
            .strip_prefix(['+', '-'])
            .filter(|_| !signed && !bracket)
        {
            signed = true;
            rest = after;
        } else if let Some(after) = rest.strip_prefix('$').filter(|_| !dollar) {
            dollar = true;
            rest = after;
        } else if let Some(after) = rest.strip_prefix('(').filter(|_| !bracket && !signed) {
            bracket = true;
            rest = after;
        } else {
            break;
        }
    }
    let Some((number, mut rest)) = decimal_number(rest, true) else {
        return false;
    };
    // And what may stand after them.
    loop {
        if let Some(after) = rest
            .strip_prefix(['+', '-'])
            .filter(|_| !signed && !bracket)
        {
            signed = true;
            rest = after;
        } else if let Some(after) = rest.strip_prefix('$').filter(|_| !dollar) {
            dollar = true;
            rest = after;
        } else if let Some(after) = rest.strip_prefix(')').filter(|_| bracket) {
            bracket = false;
            rest = after;
        } else {
            break;
        }
    }
    rest.is_empty() && !bracket && number.is_finite()
}

/// The number Visual Basic's `Val` read from a text: the number it
/// starts with, and 0 when it starts with none.
///
/// `Val` drops spaces, tabs and line feeds wherever they are, takes one
/// sign, then digits with one point and a power of ten after `e` or `d`,
/// and stops at the first character that fits none of these. It knows
/// nothing of commas or dollar signs, so "1,234" is 1 and "$5" is 0;
/// "1 2" is 12, "1e2" is 100 and "-.5x" is -0.5. `&H` and `&O` numbers
/// are read too, and wrap the way Visual Basic's whole numbers did, so
/// "&HFFFF" is -1 and "&HFFFF&" is 65535.
///
/// Where the original stopped with an overflow error (a power of ten
/// past what a number holds, or more than eight `&H` digits), this gives
/// infinity or the plain value. Worked out from the Visual Basic
/// documentation; a sign before `&H` is still to be checked on Windows.
#[must_use]
pub fn val(typed: &str) -> f64 {
    let text: String = typed
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '\n'))
        .collect();
    let (negative, rest) = match text.strip_prefix('-') {
        Some(after) => (true, after),
        None => (false, text.strip_prefix('+').unwrap_or(&text)),
    };
    let number = match rest.strip_prefix('&') {
        Some(after) => based_number(after).map_or(0.0, |(number, _)| number),
        None => decimal_number(rest, false).map_or(0.0, |(number, _)| number),
    };
    if negative { -number } else { number }
}

/// Reads the digits of a number in tens from the front of `text`: whole
/// digits (with thousands commas when `commas` is set), one point and
/// its digits, and a power of ten. Returns the number and what follows
/// it, or `None` when there is no digit.
fn decimal_number(text: &str, commas: bool) -> Option<(f64, &str)> {
    let mut digits = String::new();
    let mut rest = text;
    let mut any = false;
    while let Some(c) = rest.chars().next() {
        if c.is_ascii_digit() {
            digits.push(c);
            any = true;
        } else if !(commas && c == ',' && any) {
            break;
        }
        rest = &rest[1..];
    }
    if let Some(after_point) = rest.strip_prefix('.') {
        let len = after_point.chars().take_while(char::is_ascii_digit).count();
        any = any || len > 0;
        digits.push('.');
        digits.push_str(&after_point[..len]);
        rest = &after_point[len..];
    }
    if !any {
        return None;
    }
    // A power of ten counts only when digits follow the letter.
    if let Some(after_letter) = rest.strip_prefix(['e', 'E', 'd', 'D']) {
        let (sign, after_sign) = match after_letter.strip_prefix('-') {
            Some(after) => ("-", after),
            None => ("", after_letter.strip_prefix('+').unwrap_or(after_letter)),
        };
        let len = after_sign.chars().take_while(char::is_ascii_digit).count();
        if len > 0 {
            digits.push('e');
            digits.push_str(sign);
            digits.push_str(&after_sign[..len]);
            rest = &after_sign[len..];
        }
    }
    let digits = if digits.starts_with('.') {
        format!("0{digits}")
    } else {
        digits
    };
    Some((digits.parse().ok()?, rest))
}

/// Reads what follows the `&` of an `&H` (sixteens) or `&O` (eights)
/// number; `&` with digits straight after is in eights too. Up to four
/// `&H` digits make a 16-bit whole number and up to eight a 32-bit one,
/// both signed, unless an `&` follows: then it is 32-bit. Returns the
/// number and what follows its digits.
fn based_number(text: &str) -> Option<(f64, &str)> {
    let (radix, body) = if let Some(body) = text.strip_prefix(['h', 'H']) {
        (16, body)
    } else {
        (8, text.strip_prefix(['o', 'O']).unwrap_or(text))
    };
    let len = body.chars().take_while(|c| c.is_digit(radix)).count();
    if len == 0 {
        return None;
    }
    let rest = &body[len..];
    let value = u64::from_str_radix(&body[..len], radix).unwrap_or(u64::MAX);
    let number = match (u16::try_from(value), u32::try_from(value)) {
        (Ok(small), _) if !rest.starts_with('&') => f64::from(small.cast_signed()),
        (_, Ok(long)) => f64::from(long.cast_signed()),
        // More than Visual Basic held; it stopped with an error here.
        _ => f64::from(u32::MAX),
    };
    Some((number, rest))
}
