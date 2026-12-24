//! Locales: their fallback chain and their direction.

use std::fmt;
use std::str::FromStr;

use unic_langid::LanguageIdentifier;

/// A locale, named by its BCP 47 tag (`es`, `pt-BR`, `zh-Hant`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Locale(LanguageIdentifier);

/// A tag that isn't a BCP 47 language identifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownLocale(String);

impl fmt::Display for UnknownLocale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is not a BCP 47 language tag", self.0)
    }
}

impl std::error::Error for UnknownLocale {}

/// Which way a locale's text runs, as HTML's `dir` attribute has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Left to right.
    Ltr,
    /// Right to left.
    Rtl,
}

impl Direction {
    /// The `dir` attribute's value.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::Ltr => "ltr",
            Direction::Rtl => "rtl",
        }
    }
}

/// Languages and scripts written right to left.
const RTL_LANGUAGES: [&str; 10] = ["ar", "ckb", "dv", "fa", "he", "ps", "sd", "ug", "ur", "yi"];
const RTL_SCRIPTS: [&str; 5] = ["Adlm", "Arab", "Hebr", "Syrc", "Thaa"];

impl Locale {
    /// The source locale, the end of every chain.
    #[must_use]
    pub fn en_us() -> Self {
        Locale("en-US".parse().unwrap_or_default())
    }

    /// The locales to look a message up in, best first: this one, then
    /// without its region, then `en-US`. A script is never dropped, since a
    /// reader of `zh-Hant` may not read `zh`.
    #[must_use]
    pub fn chain(&self) -> Vec<Locale> {
        let mut chain = vec![self.clone()];
        let mut shorter = self.0.clone();
        shorter.clear_variants();
        chain.push(Locale(shorter.clone()));
        shorter.region = None;
        chain.push(Locale(shorter));
        chain.push(Locale::en_us());
        // `en-US` ends the chain wherever it comes up.
        let end = chain.iter().position(|l| *l == Locale::en_us());
        chain.truncate(end.map_or(chain.len(), |at| at + 1));
        chain.dedup();
        chain
    }

    /// Which way its text runs.
    #[must_use]
    pub fn direction(&self) -> Direction {
        let rtl = match self.0.script {
            Some(script) => RTL_SCRIPTS.contains(&script.as_str()),
            None => RTL_LANGUAGES.contains(&self.0.language.as_str()),
        };
        if rtl { Direction::Rtl } else { Direction::Ltr }
    }

    pub(crate) fn id(&self) -> &LanguageIdentifier {
        &self.0
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Locale {
    type Err = UnknownLocale;

    /// Reads a tag in any case, so `pt-br` from a URL is `pt-BR`.
    fn from_str(tag: &str) -> Result<Self, UnknownLocale> {
        tag.parse()
            .map(Locale)
            .map_err(|_| UnknownLocale(tag.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locale(tag: &str) -> Locale {
        tag.parse().unwrap()
    }

    fn chain(tag: &str) -> Vec<String> {
        locale(tag)
            .chain()
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn a_region_falls_back_to_its_language_then_en_us() {
        assert_eq!(chain("es-MX"), ["es-MX", "es", "en-US"]);
        assert_eq!(chain("es"), ["es", "en-US"]);
        assert_eq!(
            chain("ca-ES-valencia"),
            ["ca-ES-valencia", "ca-ES", "ca", "en-US"]
        );
    }

    #[test]
    fn a_script_is_kept() {
        assert_eq!(chain("zh-Hant-TW"), ["zh-Hant-TW", "zh-Hant", "en-US"]);
    }

    #[test]
    fn en_us_has_nothing_to_fall_back_to() {
        assert_eq!(chain("en-US"), ["en-US"]);
        assert_eq!(chain("en-GB"), ["en-GB", "en", "en-US"]);
    }

    #[test]
    fn a_tag_reads_in_any_case_and_a_bad_one_is_named() {
        assert_eq!(locale("pt-br").to_string(), "pt-BR");
        let error = "not a tag".parse::<Locale>().unwrap_err();
        assert_eq!(
            error.to_string(),
            r#""not a tag" is not a BCP 47 language tag"#
        );
    }

    #[test]
    fn direction_follows_the_script_then_the_language() {
        for (tag, dir) in [
            ("en-US", "ltr"),
            ("ar", "rtl"),
            ("ar-XB", "rtl"),
            ("he-IL", "rtl"),
            ("pa-Arab", "rtl"),
            ("ar-Latn", "ltr"),
        ] {
            assert_eq!(locale(tag).direction().as_str(), dir, "{tag}");
        }
    }
}
