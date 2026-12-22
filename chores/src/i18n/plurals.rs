//! Which CLDR plural categories a locale's language needs, from the rules
//! `intl_pluralrules` carries (the ones `fluent-bundle` uses at runtime).

use std::collections::BTreeSet;

use intl_pluralrules::{PluralCategory, PluralRuleType, PluralRules};
use unic_langid::LanguageIdentifier;

/// Locales `chores i18n pseudo` writes. They are never shipped or reviewed.
pub const PSEUDO: [&str; 2] = ["en-XA", "ar-XB"];

/// The source locale, the only one written by hand.
pub const SOURCE: &str = "en-US";

/// The plural rules for `locale`, trying the whole tag, then the language
/// alone (`es-MX` uses `es`). `None` when the tag isn't BCP 47 or CLDR has
/// no rules for its language.
fn rules(locale: &str) -> Option<PluralRules> {
    let langid: LanguageIdentifier = locale.parse().ok()?;
    if let Ok(rules) = PluralRules::create(langid.clone(), PluralRuleType::CARDINAL) {
        return Some(rules);
    }
    let language: LanguageIdentifier = langid.language.as_str().parse().ok()?;
    PluralRules::create(language, PluralRuleType::CARDINAL).ok()
}

/// Whether `tag` names a language CLDR has plural rules for: what a
/// `locales/<tag>/` or `docs/user/<tag>/` folder must be named.
pub fn is_locale(tag: &str) -> bool {
    let well_formed = tag.split('-').next().is_some_and(|language| {
        (2..=3).contains(&language.len()) && language.bytes().all(|b| b.is_ascii_lowercase())
    });
    well_formed && rules(tag).is_some()
}

/// The categories a select on a number needs in `locale`, found by asking
/// the rules about integers and decimals that reach every category CLDR
/// defines. `None` for an unknown locale.
pub fn needed(locale: &str) -> Option<BTreeSet<&'static str>> {
    let rules = rules(locale)?;
    let mut found = BTreeSet::new();
    let integers = (0..=1_000_u64).chain([10_000, 100_000, 1_000_000, 10_000_000]);
    for n in integers {
        if let Ok(category) = rules.select(n) {
            found.insert(name(&category));
        }
    }
    for decimal in [
        "0.0", "0.1", "0.5", "1.0", "1.5", "2.0", "2.5", "5.5", "10.0", "10.5",
    ] {
        if let Ok(category) = rules.select(decimal) {
            found.insert(name(&category));
        }
    }
    Some(found)
}

fn name(category: &PluralCategory) -> &'static str {
    match category {
        PluralCategory::ZERO => "zero",
        PluralCategory::ONE => "one",
        PluralCategory::TWO => "two",
        PluralCategory::FEW => "few",
        PluralCategory::MANY => "many",
        PluralCategory::OTHER => "other",
    }
}
