//! Campaigns: the selling periods every order, payment and total belongs
//! to. A year has campaigns 1 to 30.
//!
//! Ported from `CampaignIncrement` and `CampaignDecrement` in
//! `cOption.cls` and `Gfs_Title` in `Av4_Common.bas`.

/// The first campaign of a year.
pub const FIRST: u16 = 1;

/// The highest campaign number the program has room for in a year.
pub const LAST: u16 = 30;

/// One campaign of one year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Campaign {
    /// The calendar year, such as 2007.
    pub year: u16,
    /// The campaign in that year, 1 to 30.
    pub number: u16,
}

impl Campaign {
    /// The campaign after this one in the same year. `None` at campaign
    /// 30: the old program beeped and stayed where it was, and the year
    /// only changes in Options.
    #[must_use]
    pub fn next(self) -> Option<Campaign> {
        (self.number < LAST).then(|| Campaign {
            number: self.number + 1,
            ..self
        })
    }

    /// The campaign before this one in the same year. `None` at
    /// campaign 1.
    #[must_use]
    pub fn previous(self) -> Option<Campaign> {
        (self.number > FIRST).then(|| Campaign {
            number: self.number - 1,
            ..self
        })
    }
}

/// The words in the main window's title bar:
/// `AV4  (Campaign 5 For 2007) - Version 5.8.30 Registered`.
///
/// A registered copy's title ends in " Registered", an unregistered one's
/// in " Evaluation".
#[must_use]
pub fn window_title(current: Campaign, version: &str, registered: bool) -> String {
    let standing = if registered {
        "Registered"
    } else {
        "Evaluation"
    };
    format!(
        "AV4  (Campaign {} For {}) - Version {version} {standing}",
        current.number, current.year
    )
}
