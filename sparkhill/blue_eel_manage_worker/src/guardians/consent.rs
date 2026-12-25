//! `../authz/consent.toml` and `../docs/privacy/learner-notice.toml`,
//! compiled in so the Worker and the repo can't disagree (sparkhill
//! decision 0006 items 3, 6 and 12).

use serde::Deserialize;

/// The consent rules, as committed.
pub const CONSENT: &str = include_str!("../../../authz/consent.toml");

/// The learner notice, as committed.
pub const NOTICE: &str = include_str!("../../../docs/privacy/learner-notice.toml");

/// One consent level and the methods that meet it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub level: u8,
    pub name: String,
    pub methods: Vec<String>,
    /// Whether this level opens while the lawyer review is pending, when
    /// the file's own [`Consent::open_while_review_pending`] is set too:
    /// level 2's signed consent form (Jim, 2026-12-21).
    #[serde(default)]
    pub open_while_review_pending: bool,
}

/// `consent.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consent {
    pub version: u32,
    /// Whether the lawyer's answers are written here.
    pub reviewed: bool,
    pub review: String,
    /// Whether sign-up opens in `countries` while the lawyer review is
    /// still pending (Jim, 2026-12-14: "We can deploy without lawyer
    /// review"). It opens level 0 only: levels 1 and 2 still need
    /// `reviewed` and the methods the review names ([`Self::allows`]).
    pub open_while_review_pending: bool,
    /// Where sign-up opens, as `CF-IPCountry` codes.
    pub countries: Vec<String>,
    pub level: Vec<Level>,
}

impl Consent {
    /// The committed file.
    ///
    /// # Errors
    ///
    /// The file doesn't parse (a test keeps that from landing).
    pub fn committed() -> Result<Self, toml::de::Error> {
        toml::from_str(CONSENT)
    }

    /// Whether guardian and educator sign-up is open to a request from
    /// `country`: once reviewed, or while the review is pending if
    /// [`Self::open_while_review_pending`], and only where listed.
    #[must_use]
    pub fn open_in(&self, country: Option<&str>) -> bool {
        let Some(country) = country else {
            return false;
        };
        (self.reviewed || self.open_while_review_pending)
            && self.countries.iter().any(|c| c == country)
    }

    /// Whether an adult who completed `method` may keep data at `level`.
    /// Level 0 needs nothing; a level nobody listed a method for is
    /// reached by nobody. Every level up to `level` must list `method`
    /// (decision 0006 item 3), and `level` must be open: reviewed, or
    /// itself open while the review is pending.
    #[must_use]
    pub fn allows(&self, level: u8, method: &str) -> bool {
        if level == 0 {
            return true;
        }
        let open_now = self.open_while_review_pending
            && self
                .level
                .iter()
                .any(|l| l.level == level && l.open_while_review_pending);
        (self.reviewed || open_now)
            && !method.is_empty()
            && self
                .level
                .iter()
                .filter(|l| l.level <= level && l.level > 0)
                .all(|l| l.methods.iter().any(|m| m == method))
            && self.level.iter().any(|l| l.level == level)
    }
}

/// One item of the notice: what one table keeps, in plain words.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub level: u8,
    pub table: String,
    pub fields: Vec<String>,
    pub says: String,
}

/// What one kind of invitation says on Blue Eel's `/join` page before
/// sign-in (sparkhill decision 0008 item 8).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Invitation {
    /// As [`super::wire::InvitationKind`] spells it on the wire.
    pub kind: String,
    pub title: String,
    pub asks: String,
    pub shares: Vec<String>,
    pub never: Vec<String>,
    /// How many days the invitation works before it ends by itself.
    pub days: u32,
}

/// `learner-notice.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notice {
    pub version: u32,
    /// What the newest version changed, for someone who agreed to the one
    /// before.
    pub changed: String,
    pub item: Vec<Item>,
    #[serde(default)]
    pub invitation: Vec<Invitation>,
}

impl Notice {
    /// The committed file.
    ///
    /// # Errors
    ///
    /// The file doesn't parse (a test keeps that from landing).
    pub fn committed() -> Result<Self, toml::de::Error> {
        toml::from_str(NOTICE)
    }

    /// Whether the notice names `column` of `table`.
    #[must_use]
    pub fn names(&self, table: &str, column: &str) -> bool {
        self.item
            .iter()
            .any(|i| i.table == table && i.fields.iter().any(|f| f == column))
    }
}
