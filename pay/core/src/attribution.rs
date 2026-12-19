use std::fmt;

use serde::{Deserialize, Serialize};

/// An app's id in the portal: its path, `sponsor.jimhillr.com/<app>`. Lower
/// case letters, digits and single hyphens, 1 to 40 characters, so it is
/// safe in a URL, in payment metadata and in a ledger line as it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AppId(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AppIdError {
    #[error("app id is empty")]
    Empty,
    #[error("app id is longer than 40 characters")]
    TooLong,
    #[error("app id may hold only a-z, 0-9 and single hyphens inside it: {0:?}")]
    BadCharacters(String),
}

impl AppId {
    /// # Errors
    /// When `id` is empty, over 40 characters, or not a lower-case slug.
    pub fn new(id: &str) -> Result<Self, AppIdError> {
        if id.is_empty() {
            return Err(AppIdError::Empty);
        }
        if id.len() > 40 {
            return Err(AppIdError::TooLong);
        }
        let bytes = id.as_bytes();
        let allowed = bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-');
        // Byte checks rather than `str::contains`, whose SIMD search Kani
        // can't verify in reasonable time (formal-verification.md).
        let hyphen_edge = bytes.first() == Some(&b'-') || bytes.last() == Some(&b'-');
        let double_hyphen = bytes.windows(2).any(|pair| pair == b"--");
        if !allowed || hyphen_edge || double_hyphen {
            return Err(AppIdError::BadCharacters(id.to_owned()));
        }
        Ok(Self(id.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for AppId {
    type Error = AppIdError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(&value)
    }
}

impl From<AppId> for String {
    fn from(value: AppId) -> Self {
        value.0
    }
}

impl fmt::Display for AppId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where the link that brought someone to the portal sat: the `from=` tag.
/// A closed list, so reports can't fill with typos; anything unknown is
/// [`Placement::Other`] and no tag at all is [`Placement::Direct`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Placement {
    Footer,
    Banner,
    MoneyPage,
    Cli,
    #[serde(rename = "api-402")]
    Api402,
    Email,
    Cart,
    Direct,
    Other,
}

impl Placement {
    /// Every placement, in report order.
    pub const ALL: [Self; 9] = [
        Self::Footer,
        Self::Banner,
        Self::MoneyPage,
        Self::Cli,
        Self::Api402,
        Self::Email,
        Self::Cart,
        Self::Direct,
        Self::Other,
    ];

    /// The tag as it appears in `?from=` and in payment metadata.
    #[must_use]
    pub fn tag(self) -> &'static str {
        match self {
            Self::Footer => "footer",
            Self::Banner => "banner",
            Self::MoneyPage => "money-page",
            Self::Cli => "cli",
            Self::Api402 => "api-402",
            Self::Email => "email",
            Self::Cart => "cart",
            Self::Direct => "direct",
            Self::Other => "other",
        }
    }

    /// Reads a `from=` value: missing or empty is `Direct`, unknown is
    /// `Other`. Never fails, because a bad tag must not stop a payment.
    #[must_use]
    pub fn from_tag(tag: Option<&str>) -> Self {
        match tag.map(str::trim) {
            None | Some("") => Self::Direct,
            Some(t) => Self::ALL
                .into_iter()
                .find(|p| p.tag() == t)
                .unwrap_or(Self::Other),
        }
    }
}

impl fmt::Display for Placement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.tag())
    }
}

/// Which app a payment is for and which link brought it: the whole
/// attribution record, written on the payment itself. It holds nothing
/// about the person.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Attribution {
    pub app: AppId,
    pub placement: Placement,
}

impl Attribution {
    /// `<app>.<placement>`, for a vendor's single reference field (Stripe's
    /// `client_reference_id`).
    #[must_use]
    pub fn reference(&self) -> String {
        format!("{}.{}", self.app, self.placement)
    }

    /// Reads back [`Attribution::reference`]. `None` when the app part is
    /// not a valid id; an unknown placement reads as `Other`.
    #[must_use]
    pub fn from_reference(reference: &str) -> Option<Self> {
        let (app, placement) = reference.split_once('.')?;
        Some(Self {
            app: AppId::new(app).ok()?,
            placement: Placement::from_tag(Some(placement)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_ids_are_slugs() {
        assert!(AppId::new("bear-down").is_ok());
        assert!(AppId::new("cookbook2").is_ok());
        assert_eq!(AppId::new(""), Err(AppIdError::Empty));
        assert_eq!(AppId::new(&"a".repeat(41)), Err(AppIdError::TooLong));
        for bad in [
            "Bear",
            "bear_down",
            "-bear",
            "bear-",
            "bear--down",
            "a.b",
            "a b",
        ] {
            assert!(
                matches!(AppId::new(bad), Err(AppIdError::BadCharacters(_))),
                "{bad}"
            );
        }
    }

    #[test]
    fn placement_tags_round_trip() {
        for p in Placement::ALL {
            assert_eq!(Placement::from_tag(Some(p.tag())), p);
        }
        assert_eq!(Placement::from_tag(None), Placement::Direct);
        assert_eq!(Placement::from_tag(Some(" ")), Placement::Direct);
        assert_eq!(Placement::from_tag(Some("twitter")), Placement::Other);
        assert_eq!(Placement::from_tag(Some("Footer")), Placement::Other);
    }

    #[test]
    fn placement_serde_matches_tags() -> Result<(), serde_json::Error> {
        for p in Placement::ALL {
            assert_eq!(serde_json::to_string(&p)?, format!("\"{}\"", p.tag()));
        }
        Ok(())
    }

    #[test]
    fn reference_round_trips() -> Result<(), AppIdError> {
        let a = Attribution {
            app: AppId::new("bear-down")?,
            placement: Placement::Api402,
        };
        assert_eq!(a.reference(), "bear-down.api-402");
        assert_eq!(Attribution::from_reference(&a.reference()), Some(a));
        assert_eq!(Attribution::from_reference("nodot"), None);
        assert_eq!(Attribution::from_reference("Bad.footer"), None);
        Ok(())
    }
}
