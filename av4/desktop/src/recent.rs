//! The last database used and the list of the last ten on the File menu.
//!
//! Ported from `Gs_Save_Last_Used` and `Gs_Get_Last_Used` in
//! `Av4_Load.bas` and `mShowLastUsed` in `Av4_Main.Frm`. The keys in
//! `AV4.INI` are the original's: `LastDBName`, and `Last1` to `Last10`.

use crate::menus::RECENT_LIMIT;
use crate::settings::{LOCATIONS, Settings};

const LAST_DATABASE: &str = "LastDBName";
const MISSING: &str = "Missing";

fn slot(number: u8) -> String {
    format!("Last{number}")
}

/// The database to open when the program starts: the one that was open
/// when it last closed. `None` when there is none.
#[must_use]
pub fn last_database(settings: &Settings) -> Option<String> {
    settings
        .get(LOCATIONS, LAST_DATABASE)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// The last databases used, newest first, at most ten.
#[must_use]
pub fn list(settings: &Settings) -> Vec<String> {
    (1..=RECENT_LIMIT)
        .filter_map(|number| settings.get(LOCATIONS, &slot(number)))
        .filter(|name| *name != MISSING)
        .map(str::to_owned)
        .collect()
}

/// Remembers `database` as the last one used and moves it to the top of
/// the list. A name already on the list, in any mix of upper and lower
/// case, moves up instead of appearing twice, and the eleventh drops off.
pub fn remember(settings: &mut Settings, database: &str) {
    settings.set(LOCATIONS, LAST_DATABASE, database);
    let mut names = vec![database.to_owned()];
    names.extend(
        list(settings)
            .into_iter()
            .filter(|name| !name.eq_ignore_ascii_case(database)),
    );
    for (number, name) in (1..=RECENT_LIMIT).zip(&names) {
        settings.set(LOCATIONS, &slot(number), name);
    }
}
