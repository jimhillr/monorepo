//! The shape every closed set in the model shares, and the macro that
//! writes it.

use std::fmt;

/// A closed set of values: one enum variant per value, each with a stable
/// lower-case id (what TOML and JSON hold) and a one-line meaning.
pub trait Concept: Copy + Eq + 'static {
    /// The concept's name as people write it, such as "Plane".
    const NAME: &'static str;
    /// One line on what the concept is.
    const MEANS: &'static str;

    /// Every value, in the order the docs list them.
    fn all() -> &'static [Self];
    /// The stable id stored in files, such as `dev`.
    fn id(self) -> &'static str;
    /// One line on what the value means.
    fn summary(self) -> &'static str;

    /// Parses an id, or says which ids are valid.
    ///
    /// # Errors
    ///
    /// [`UnknownValue`] when `id` names no value.
    fn parse(id: &str) -> Result<Self, UnknownValue> {
        Self::all()
            .iter()
            .copied()
            .find(|v| v.id() == id)
            .ok_or_else(|| UnknownValue {
                concept: Self::NAME,
                given: id.to_owned(),
                valid: Self::all().iter().map(|v| v.id()).collect(),
            })
    }
}

/// An id that names no value of a concept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownValue {
    /// The concept, such as "Plane".
    pub concept: &'static str,
    /// What was given.
    pub given: String,
    /// The ids that would have parsed.
    pub valid: Vec<&'static str>,
}

impl fmt::Display for UnknownValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unknown {} `{}`; expected one of: {}",
            self.concept.to_lowercase(),
            self.given,
            self.valid.join(", ")
        )
    }
}

impl std::error::Error for UnknownValue {}

/// Defines a [`Concept`] enum with `Display`, `FromStr` and serde as its
/// id string.
macro_rules! concept {
    (
        $(#[$meta:meta])*
        $name:ident, $means:literal {
            $( $(#[$vmeta:meta])* $variant:ident = $id:literal : $summary:literal ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name {
            $( $(#[$vmeta])* #[doc = $summary] $variant ),+
        }

        impl $crate::Concept for $name {
            const NAME: &'static str = stringify!($name);
            const MEANS: &'static str = $means;

            fn all() -> &'static [Self] {
                &[$( Self::$variant ),+]
            }

            fn id(self) -> &'static str {
                match self { $( Self::$variant => $id ),+ }
            }

            fn summary(self) -> &'static str {
                match self { $( Self::$variant => $summary ),+ }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str($crate::Concept::id(*self))
            }
        }

        impl std::str::FromStr for $name {
            type Err = $crate::UnknownValue;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                <Self as $crate::Concept>::parse(s)
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str($crate::Concept::id(*self))
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let id = <std::borrow::Cow<'de, str> as serde::Deserialize>::deserialize(d)?;
                <Self as $crate::Concept>::parse(&id).map_err(serde::de::Error::custom)
            }
        }
    };
}

pub(crate) use concept;
