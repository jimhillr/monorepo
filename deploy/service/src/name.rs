//! The small checked types a lease is made of.

use serde::{Deserialize, Serialize};

/// A commit's place in the order the gate landed them on `main`: one more
/// for each. A target only ever moves to a higher one, except by a rollback.
pub type Seq = u64;

/// A fencing token: one more for every lease a target grants, so a runner
/// whose lease ended can always be told from the one that holds it now.
pub type Token = u64;

/// Milliseconds since 1970.
pub type Millis = u64;

macro_rules! checked {
    ($name:ident, $max:literal, $more:literal, $what:literal) => {
        #[doc = concat!("Checked text: ", $what, ".")]
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl TryFrom<String> for $name {
            type Error = String;

            fn try_from(text: String) -> Result<Self, String> {
                let good = (1..=$max).contains(&text.len())
                    && text
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || $more.contains(&b));
                if good {
                    Ok(Self(text))
                } else {
                    Err(concat!("must be ", $what).into())
                }
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

checked!(
    TargetName,
    64,
    b"_-/",
    "a target: 1 to 64 letters, digits, `_`, `-` or `/`"
);
checked!(
    VersionId,
    64,
    b"-",
    "a version ID: 1 to 64 letters, digits or `-`"
);
checked!(
    Holder,
    64,
    b"_-:/",
    "a holder: 1 to 64 letters, digits, `_`, `-`, `:` or `/`"
);
