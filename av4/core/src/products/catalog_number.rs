//! Catalog numbers, with and without their dash.
//!
//! A brochure prints a six-digit number as "123-456". Some
//! representatives type the dash and some do not, so the old program
//! tried a number three ways when it looked one up.
//!
//! Ported from `Mfs_Add_Dash` and the catalog cell of
//! `Grd_Orders_BeforeColUpdate` in `Av4_Order.frm`, and `mInsertDash` and
//! `mRemoveDash` in `Av4_Utilities.frm`.

use crate::text;

/// Puts a dash in the middle of a six-character number that has none:
/// "123456" becomes "123-456". Anything else comes back as it was.
#[must_use]
pub fn add_dash(number: &str) -> String {
    if number.chars().count() == 6 && !number.contains('-') {
        split_in_half(number)
    } else {
        number.to_owned()
    }
}

/// What the catalog cell of an order line holds once it is typed. With
/// the "order entry dash" option on, six characters that Visual Basic
/// took for a number and that hold no dash get one in the middle. The
/// original asked `IsNumeric`, which says yes to more than digits, so
/// "12.345" becomes "12.-345" and "$12345" becomes "$12-345".
#[must_use]
pub fn as_typed(typed: &str, order_entry_dash: bool) -> String {
    let six = typed.chars().count() == 6;
    if order_entry_dash && six && text::is_numeric(typed) && !typed.contains('-') {
        split_in_half(typed)
    } else {
        typed.to_owned()
    }
}

/// The three ways a number is looked for: as typed, with every dash
/// taken out, and with the dash put back in the middle of six.
#[must_use]
pub fn spellings(number: &str) -> [String; 3] {
    let bare = number.replace('-', "");
    let dashed = add_dash(&bare);
    [number.to_owned(), bare, dashed]
}

/// The number as the product list keeps it when dashes are wanted:
/// spaces at the ends, quote marks and dashes go, and six characters get
/// one dash in the middle.
#[must_use]
pub fn with_dash(number: &str) -> String {
    let bare = without_dash(number);
    if bare.chars().count() == 6 {
        split_in_half(&bare)
    } else {
        bare
    }
}

/// The number as the product list keeps it when dashes are not wanted:
/// spaces at the ends, quote marks and dashes go.
#[must_use]
pub fn without_dash(number: &str) -> String {
    number
        .trim_matches(' ')
        .chars()
        .filter(|c| !matches!(c, '\'' | '"' | '-'))
        .collect()
}

/// "123456" as "123-456". Only called with six characters.
fn split_in_half(six: &str) -> String {
    let front: String = six.chars().take(3).collect();
    let back: String = six.chars().skip(3).collect();
    format!("{front}-{back}")
}
