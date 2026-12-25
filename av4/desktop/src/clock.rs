//! The date and time on the main window, written the way Windows wrote
//! its "Long Date" and "Long Time" in the United States, which is what
//! the original asked for (`Timer1_Timer` in `Av4_Main.Frm`).

use chrono::NaiveDateTime;

/// The date and time as the main window shows them:
/// `Tuesday, March 6, 2007  -  9:05:07 AM`, with two spaces each side of
/// the dash.
#[must_use]
pub fn long_date_and_time(now: NaiveDateTime) -> String {
    format!(
        "{}  -  {}",
        now.format("%A, %B %-d, %Y"),
        now.format("%-I:%M:%S %p")
    )
}

/// The moment as the fourteen digits the original put in backup names:
/// year, month, day, hour, minute, second.
#[must_use]
pub fn stamp(now: NaiveDateTime) -> String {
    now.format("%Y%m%d%H%M%S").to_string()
}
