use serde::{Deserialize, Serialize};

/// A currency we take. Only US dollars for now; a new one is a new variant,
/// so every `match` has to say how it is handled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Currency {
    Usd,
}

impl Currency {
    /// The ISO 4217 code in lower case, as payment APIs spell it.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Usd => "usd",
        }
    }

    /// Parses a lower- or upper-case ISO 4217 code we take.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        code.eq_ignore_ascii_case("usd").then_some(Self::Usd)
    }
}

/// An amount in the currency's smallest unit (cents), never a float. Signed,
/// because a refund or a fee is booked as a negative amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Money {
    pub cents: i64,
    pub currency: Currency,
}

impl Money {
    #[must_use]
    pub fn usd(cents: i64) -> Self {
        Self {
            cents,
            currency: Currency::Usd,
        }
    }

    /// Whole dollars and cents for people, such as `$12.50` or `-$0.59`.
    #[must_use]
    pub fn display(self) -> String {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.unsigned_abs();
        match self.currency {
            Currency::Usd => format!("{sign}${}.{:02}", abs / 100, abs % 100),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_dollars_and_cents() {
        assert_eq!(Money::usd(1250).display(), "$12.50");
        assert_eq!(Money::usd(5).display(), "$0.05");
        assert_eq!(Money::usd(-59).display(), "-$0.59");
    }

    #[test]
    fn parses_currency_codes() {
        assert_eq!(Currency::from_code("USD"), Some(Currency::Usd));
        assert_eq!(Currency::from_code("eur"), None);
        assert_eq!(Currency::Usd.code(), "usd");
    }
}
