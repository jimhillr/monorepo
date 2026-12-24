//! Build a shopping list that adds up.
//!
//! Recipe ingredients are free text such as `"2 tablespoons olive oil"`,
//! `"1 1/2 cups flour"` or `"Salt and pepper to taste"`. [`parse_ingredient`]
//! splits one into a quantity, a unit and an item, and [`build_shopping_list`]
//! sums the quantities of the same item per unit across a week's recipes, so
//! seven recipes that each need 2 tablespoons of olive oil give one line,
//! "14 tablespoons olive oil", instead of one line that hides six of them.
//!
//! The same thing in different words is one line: "2 yellow onions" and "1
//! large yellow onion" sum to "3 yellow onions" ([`item_key`]). Each line
//! has an [`Aisle`] (produce, meat and seafood, dairy and eggs, ...), so a
//! list can be shown in the order of a walk through the shop
//! ([`ShoppingList::by_aisle`]).
//!
//! Staples that most kitchens already have (oils, salt, pepper, garlic) are
//! listed separately from the things to buy. Tap water and the
//! week's own leftovers are not listed at all (`at_home`).

mod aisle;
mod at_home;
mod name;

pub use aisle::{Aisle, aisle_of};
pub(crate) use at_home::lines_to_buy;
pub use name::item_key;

use std::collections::BTreeMap;
use std::fmt;

use name::NameForms;

/// A non-negative fraction, kept exact so `1/3 + 2/3` sums to `1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity {
    numerator: u64,
    denominator: u64,
}

impl Quantity {
    /// A fraction, reduced to lowest terms. Returns `None` for a zero
    /// denominator.
    pub fn new(numerator: u64, denominator: u64) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let divisor = gcd(numerator, denominator).max(1);
        Some(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    /// A whole number.
    pub fn whole(n: u64) -> Self {
        Self {
            numerator: n,
            denominator: 1,
        }
    }

    /// True when the quantity is more than one, so its unit is plural.
    pub fn is_plural(self) -> bool {
        self.numerator > self.denominator
    }

    fn add(self, other: Self) -> Self {
        let denominator =
            self.denominator / gcd(self.denominator, other.denominator).max(1) * other.denominator;
        let numerator = self.numerator * (denominator / self.denominator)
            + other.numerator * (denominator / other.denominator);
        Self::new(numerator, denominator).unwrap_or(self)
    }
}

impl fmt::Display for Quantity {
    /// Whole numbers print as `2`, fractions as `1/2` and mixed numbers as
    /// `1 3/4`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let whole = self.numerator / self.denominator;
        let rest = self.numerator % self.denominator;
        match (whole, rest) {
            (w, 0) => write!(f, "{w}"),
            (0, r) => write!(f, "{r}/{}", self.denominator),
            (w, r) => write!(f, "{w} {r}/{}", self.denominator),
        }
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// One ingredient line split into its parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    /// How much, if the line says (`"Salt and pepper to taste"` doesn't). A
    /// range such as `"2 to 4"` counts as its top, so the list never buys
    /// too little.
    pub quantity: Option<Quantity>,
    /// The unit's singular name, such as `"cup"`, if the line has one.
    pub unit: Option<&'static str>,
    /// The package size in brackets after the unit, such as `"15 oz"` for
    /// `"2 cans (15 oz each) chickpeas"`.
    pub size: Option<String>,
    /// The item, lower case, without its preparation note (`"garlic"` for
    /// `"2 cloves garlic, minced"`).
    pub item: String,
}

/// Units the recipes use: (singular, plural, other spellings).
const UNITS: &[(&str, &str, &[&str])] = &[
    ("cup", "cups", &[]),
    ("tablespoon", "tablespoons", &["tbsp", "tbsp."]),
    ("teaspoon", "teaspoons", &["tsp", "tsp."]),
    ("lb", "lb", &["lbs", "pound", "pounds"]),
    ("oz", "oz", &["ounce", "ounces"]),
    ("clove", "cloves", &[]),
    ("slice", "slices", &[]),
    ("pinch", "pinches", &[]),
    ("can", "cans", &[]),
    ("jar", "jars", &[]),
    ("bottle", "bottles", &[]),
    ("package", "packages", &[]),
    ("bag", "bags", &[]),
    ("bunch", "bunches", &[]),
    ("head", "heads", &[]),
    ("stalk", "stalks", &["rib", "ribs"]),
    ("sprig", "sprigs", &[]),
    ("ear", "ears", &[]),
    ("pint", "pints", &[]),
    ("quart", "quarts", &[]),
    ("heart", "hearts", &[]),
    ("piece", "pieces", &[]),
    ("leaf", "leaves", &[]),
];

/// Units for food bought in a can or jar, which is shelved in the pantry
/// whatever is inside.
const SHELF_UNITS: &[&str] = &["can", "jar", "bottle"];

/// Words before a unit that say how big one is (`"1 small clove garlic"`).
const SIZES: &[&str] = &["small", "medium", "large", "thin", "thick"];

fn unit_named(word: &str) -> Option<&'static str> {
    let word = word.to_lowercase();
    UNITS
        .iter()
        .find(|(singular, plural, others)| {
            *singular == word || *plural == word || others.contains(&word.as_str())
        })
        .map(|(singular, _, _)| *singular)
}

fn plural_of(unit: &'static str) -> &'static str {
    UNITS
        .iter()
        .find(|(singular, _, _)| *singular == unit)
        .map_or(unit, |(_, plural, _)| *plural)
}

/// Parse a number such as `2`, `1/2` or `0.5` (decimals to two places).
fn parse_number(word: &str) -> Option<Quantity> {
    if let Some((n, d)) = word.split_once('/') {
        return Quantity::new(n.parse().ok()?, d.parse().ok()?);
    }
    if let Some((whole, frac)) = word.split_once('.') {
        if frac.is_empty() || frac.len() > 2 {
            return None;
        }
        let scale = 10u64.pow(frac.len() as u32);
        let whole: u64 = if whole.is_empty() {
            0
        } else {
            whole.parse().ok()?
        };
        return Quantity::new(whole * scale + frac.parse::<u64>().ok()?, scale);
    }
    word.parse().ok().map(Quantity::whole)
}

/// Read the numbers at `words[*at..]`, such as `1 1/2`; a range such as
/// `2 to 4` gives its top.
fn read_quantity(words: &[&str], at: &mut usize) -> Option<Quantity> {
    let mut quantity: Option<Quantity> = None;
    while let Some(n) = words.get(*at).and_then(|w| parse_number(w)) {
        quantity = Some(quantity.map_or(n, |q| q.add(n)));
        *at += 1;
        let range = quantity.is_some()
            && words.get(*at).is_some_and(|w| w.eq_ignore_ascii_case("to"))
            && words.get(*at + 1).and_then(|w| parse_number(w)).is_some();
        if range {
            quantity = None;
            *at += 1;
        }
    }
    quantity
}

/// Read a unit at `words[*at..]`, after an optional size word, and the
/// bracketed package size after it.
fn read_unit(words: &[&str], at: &mut usize) -> (Option<&'static str>, Option<String>) {
    let mut next = *at;
    if words
        .get(next)
        .is_some_and(|w| SIZES.contains(&w.to_lowercase().as_str()))
        && words.get(next + 1).and_then(|w| unit_named(w)).is_some()
    {
        next += 1;
    }
    let unit = words.get(next).and_then(|w| unit_named(w));
    if unit.is_some() {
        *at = next + 1;
        if words.get(*at).is_some_and(|w| w.eq_ignore_ascii_case("of")) {
            *at += 1;
        }
    }
    let size = read_size(words, at);
    (unit, size)
}

/// Read a bracketed size such as `(15 oz each)` at `words[*at..]`, as
/// `"15 oz"`.
fn read_size(words: &[&str], at: &mut usize) -> Option<String> {
    if !words.get(*at)?.starts_with('(') {
        return None;
    }
    let end = (*at..words.len()).find(|&i| words[i].ends_with(')'))?;
    let inside = words[*at..=end].join(" ");
    let inside = inside.trim_start_matches('(').trim_end_matches(')');
    let inside = inside.strip_suffix(" each").unwrap_or(inside).trim();
    *at = end + 1;
    Some(inside.to_lowercase())
}

/// Split an ingredient line into quantity, unit and item.
///
/// ```
/// use cookbook_core::shopping::{parse_ingredient, Quantity};
///
/// let garlic = parse_ingredient("2 cloves garlic, minced");
/// assert_eq!(garlic.quantity, Some(Quantity::whole(2)));
/// assert_eq!(garlic.unit, Some("clove"));
/// assert_eq!(garlic.item, "garlic");
/// ```
pub fn parse_ingredient(line: &str) -> Ingredient {
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut at = 0;
    let quantity = read_quantity(&words, &mut at);
    let (unit, size) = read_unit(&words, &mut at);

    let rest = words[at..].join(" ").to_lowercase();
    let item = before_note(&rest);
    let item = item.as_str();
    let item = item.strip_suffix(" to taste").unwrap_or(item).trim();
    let item = if item.is_empty() {
        // A line that is only a unit ("1 pinch") or only numbers.
        line.trim().to_lowercase()
    } else {
        item.to_string()
    };

    Ingredient {
        quantity,
        unit,
        size,
        item,
    }
}

/// Words that describe the thing and may come before a comma that is not
/// the start of a preparation note: "4 bone-in, skin-on chicken thighs".
const LEADING_ADJECTIVES: &[&str] = &[
    "bone-in", "boneless", "skinless", "skin-on", "cooked", "peeled", "deveined", "large", "small",
    "medium", "lean",
];

/// The part of an item before its preparation note: "garlic" for "garlic,
/// minced", but all of "boneless, skinless chicken breasts".
fn before_note(rest: &str) -> String {
    let mut parts: Vec<String> = vec![String::new()];
    let mut depth = 0usize;
    for c in rest.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(part) = parts.last_mut() {
            part.push(c);
        }
    }
    let mut kept: Vec<&str> = Vec::new();
    for part in &parts {
        kept.push(part.trim());
        let all_adjectives = part
            .split_whitespace()
            .all(|w| LEADING_ADJECTIVES.contains(&w));
        if part.trim().is_empty() || !all_adjectives {
            break;
        }
    }
    let joined = kept.join(" ");
    if depth > 0 {
        // An open bracket the note never closes: drop it.
        return joined.split(" (").next().unwrap_or("").trim().to_string();
    }
    joined.trim().to_string()
}

/// Split a line that gives two amounts of one thing into two lines:
/// `"1/3 cup plus 1 tablespoon olive oil"` and `"2 tablespoons olive oil,
/// plus 1/3 cup for brushing"` each become a cup line and a tablespoon line.
/// Other lines come back as they are.
fn split_plus(line: &str) -> Vec<String> {
    let Some((before, after)) = line.split_once(" plus ") else {
        return vec![line.to_string()];
    };
    let after = after.trim();
    if !after.starts_with(|c: char| c.is_ascii_digit()) {
        return vec![line.to_string()];
    }
    let before = before.trim().trim_end_matches(',');
    let first = parse_ingredient(before);
    let second = parse_ingredient(after);
    let first_is_bare = first.quantity.is_some() && first.item == before.to_lowercase();
    if first_is_bare && second.unit.is_some() {
        // "1/3 cup plus 1 tablespoon olive oil"
        return vec![format!("{before} {}", second.item), after.to_string()];
    }
    let second_is_extra =
        second.unit.is_some() && (second.item.starts_with("for ") || second.item == "divided");
    if first.quantity.is_some() && second_is_extra {
        // "2 tablespoons olive oil, plus 1/3 cup for brushing"
        let words: Vec<&str> = after.split_whitespace().collect();
        let mut at = 0;
        let _ = read_quantity(&words, &mut at);
        let _ = read_unit(&words, &mut at);
        let amount = words[..at].join(" ");
        return vec![before.to_string(), format!("{amount} {}", first.item)];
    }
    vec![line.to_string()]
}

/// True for things most kitchens already have: oils, salt (kosher and sea
/// salt too), pepper and garlic.
pub fn is_staple(item: &str) -> bool {
    matches!(
        item,
        "salt"
            | "kosher salt"
            | "sea salt"
            | "pepper"
            | "salt and pepper"
            | "black pepper"
            | "garlic"
            | "garlic clove"
            | "garlic cloves"
            | "head garlic"
            | "ground black pepper"
    ) || item == "oil"
        || item.ends_with(" oil")
}

/// How much of one thing: a quantity of a unit, and the package size for a
/// can or jar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amount {
    /// The unit's singular name, or `None` for a count (`4 eggs`).
    pub unit: Option<&'static str>,
    /// The package size, such as `"15 oz"`.
    pub size: Option<String>,
    /// The summed quantity.
    pub quantity: Quantity,
}

impl fmt::Display for Amount {
    /// `"2 cans (15 oz)"`, `"1 cup"` or `"4"`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.quantity)?;
        match self.unit {
            Some(unit) if self.quantity.is_plural() => write!(f, " {}", plural_of(unit))?,
            Some(unit) => write!(f, " {unit}")?,
            None => {}
        }
        if let Some(size) = &self.size {
            write!(f, " ({size})")?;
        }
        Ok(())
    }
}

/// One line of the shopping list: an item and how much of it, summed per
/// unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShoppingItem {
    /// The item, lower case, such as `"olive oil"` or `"yellow onions"`.
    pub item: String,
    /// The summed quantity per unit and package size, in the order they
    /// first appear.
    pub amounts: Vec<Amount>,
    /// True when at least one recipe gives no quantity (`"to taste"`).
    pub unmeasured: bool,
    /// Where in the shop it is.
    pub aisle: Aisle,
}

impl fmt::Display for ShoppingItem {
    /// `"14 tablespoons olive oil"`, `"1 cup + 2 tablespoons butter"`, or
    /// just `"Salt and pepper"` when no recipe gives a quantity.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.amounts.is_empty() {
            let mut chars = self.item.chars();
            return match chars.next() {
                Some(first) => write!(f, "{}{}", first.to_uppercase(), chars.as_str()),
                None => Ok(()),
            };
        }
        let amounts: Vec<String> = self.amounts.iter().map(ToString::to_string).collect();
        write!(f, "{} {}", amounts.join(" + "), self.item)?;
        if self.unmeasured {
            write!(f, " (and more to taste)")?;
        }
        Ok(())
    }
}

/// A week's shopping list: what to buy, and the staples it assumes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShoppingList {
    /// Items to buy, sorted by name.
    pub items: Vec<ShoppingItem>,
    /// Staples (oils, salt and pepper, garlic), sorted by name.
    pub staples: Vec<ShoppingItem>,
}

impl ShoppingList {
    /// True when there is nothing to buy and no staples.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.staples.is_empty()
    }

    /// The items to buy grouped by aisle, in [`Aisle::ALL`] order, each
    /// group sorted by name. Aisles with nothing to buy are left out.
    ///
    /// ```
    /// use cookbook_core::shopping::{Aisle, build_shopping_list};
    ///
    /// let list = build_shopping_list(["1 lb chicken", "2 carrots", "1 cup milk", "1 carrot"]);
    /// let groups: Vec<(Aisle, Vec<String>)> = list
    ///     .by_aisle()
    ///     .into_iter()
    ///     .map(|(aisle, items)| (aisle, items.iter().map(ToString::to_string).collect()))
    ///     .collect();
    /// assert_eq!(groups, [
    ///     (Aisle::Produce, vec!["3 carrots".to_string()]),
    ///     (Aisle::MeatAndSeafood, vec!["1 lb chicken".to_string()]),
    ///     (Aisle::DairyAndEggs, vec!["1 cup milk".to_string()]),
    /// ]);
    /// ```
    #[must_use]
    pub fn by_aisle(&self) -> Vec<(Aisle, Vec<&ShoppingItem>)> {
        Aisle::ALL
            .iter()
            .map(|&aisle| {
                let items: Vec<&ShoppingItem> = self
                    .items
                    .iter()
                    .filter(|line| line.aisle == aisle)
                    .collect();
                (aisle, items)
            })
            .filter(|(_, items)| !items.is_empty())
            .collect()
    }
}

/// A week's kitchen staples as one list, for a page that shows them once:
/// the staple lines the recipes use, with their summed amounts, then any
/// staple the plan names that none of those lines covers.
///
/// A plan staple is covered when its last word is a word of a used item, so
/// "Kosher salt" is covered by "salt and pepper" and "Olive oil" by "olive
/// oil".
///
/// ```
/// use cookbook_core::shopping::{build_shopping_list, staples_on_hand};
///
/// let list = build_shopping_list(["2 tablespoons olive oil", "2 tablespoons olive oil"]);
/// let plan = ["Olive oil".to_string(), "Kosher salt".to_string()];
/// assert_eq!(staples_on_hand(&plan, &list.staples), ["4 tablespoons olive oil", "Kosher salt"]);
/// ```
#[must_use]
pub fn staples_on_hand(plan_staples: &[String], used: &[ShoppingItem]) -> Vec<String> {
    let covered = |staple: &str| {
        staple
            .split_whitespace()
            .last()
            .map(str::to_lowercase)
            .is_some_and(|word| {
                used.iter()
                    .any(|line| line.item.split_whitespace().any(|w| w == word))
            })
    };
    used.iter()
        .map(ToString::to_string)
        .chain(
            plan_staples
                .iter()
                .map(|staple| staple.trim())
                .filter(|staple| !staple.is_empty() && !covered(staple))
                .map(str::to_string),
        )
        .collect()
}

/// Fresh herbs bought by the bunch whose leaves recipes count or measure.
const LEAFY_HERBS: &[&str] = &["sage", "basil", "mint", "parsley", "cilantro", "thyme"];

/// "16 sage leaves" is 16 leaves of sage, and "1 tablespoon thyme leaves" is
/// thyme, so both sum with the other lines for that herb.
fn herb_leaves(unit: Option<&'static str>, item: String) -> (Option<&'static str>, String) {
    let herb = item
        .strip_suffix(" leaves")
        .or_else(|| item.strip_suffix(" leaf"));
    match herb {
        Some(herb) if LEAFY_HERBS.contains(&item_key(herb).as_str()) => {
            (unit.or(Some("leaf")), herb.to_string())
        }
        _ => (unit, item),
    }
}

/// One item while the list is being summed.
struct Tally {
    forms: NameForms,
    amounts: Vec<Amount>,
    unmeasured: bool,
}

impl Tally {
    fn into_item(self) -> ShoppingItem {
        let many = self
            .amounts
            .iter()
            .any(|a| a.unit.is_none() && a.quantity.is_plural());
        let by_unit = self.amounts.iter().any(|a| a.unit.is_some()) || self.amounts.is_empty();
        let item = self.forms.display(many, by_unit);
        let shelved = self
            .amounts
            .iter()
            .any(|a| a.unit.is_some_and(|u| SHELF_UNITS.contains(&u)));
        let aisle = match aisle_of(&self.forms.key) {
            Aisle::Frozen => Aisle::Frozen,
            _ if shelved => Aisle::Pantry,
            aisle => aisle,
        };
        ShoppingItem {
            item,
            amounts: self.amounts,
            unmeasured: self.unmeasured,
            aisle,
        }
    }
}

/// Sum ingredient lines into a shopping list: one line per item, with its
/// quantities summed per unit, and staples listed separately. Lines that
/// name the same thing in different words ("2 yellow onions", "1 large
/// yellow onion") are one item. Water from the tap is left off.
///
/// ```
/// use cookbook_core::shopping::build_shopping_list;
///
/// let list = build_shopping_list(["1 lb chicken", "2 tablespoons olive oil",
///     "1 lb chicken", "2 tablespoons olive oil"]);
/// assert_eq!(list.items[0].to_string(), "2 lb chicken");
/// assert_eq!(list.staples[0].to_string(), "4 tablespoons olive oil");
/// ```
pub fn build_shopping_list<I, S>(lines: I) -> ShoppingList
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut by_key: BTreeMap<String, Tally> = BTreeMap::new();
    for line in lines.into_iter().flat_map(|line| split_plus(line.as_ref())) {
        let Ingredient {
            quantity,
            unit,
            size,
            item,
        } = parse_ingredient(&line);
        if at_home::is_tap_water(&item) {
            continue;
        }
        let item = at_home::without_mixing_water(&item).to_string();
        let (unit, item) = herb_leaves(unit, item);
        let forms = NameForms::new(&item);
        let entry = by_key.entry(forms.key.clone()).or_insert_with(|| Tally {
            forms,
            amounts: Vec::new(),
            unmeasured: false,
        });
        entry.forms.saw(&item);
        match quantity {
            Some(q) => match entry
                .amounts
                .iter_mut()
                .find(|a| a.unit == unit && a.size == size)
            {
                Some(amount) => amount.quantity = amount.quantity.add(q),
                None => entry.amounts.push(Amount {
                    unit,
                    size,
                    quantity: q,
                }),
            },
            None => entry.unmeasured = true,
        }
    }

    let (staples, items): (Vec<_>, Vec<_>) =
        by_key.into_iter().partition(|(key, _)| is_staple(key));
    let finish = |tallies: Vec<(String, Tally)>| {
        let mut lines: Vec<ShoppingItem> =
            tallies.into_iter().map(|(_, t)| t.into_item()).collect();
        lines.sort_by(|a, b| a.item.cmp(&b.item));
        lines
    };
    ShoppingList {
        items: finish(items),
        staples: finish(staples),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(n: u64, d: u64) -> Quantity {
        Quantity::new(n, d).unwrap_or(Quantity::whole(0))
    }

    #[test]
    fn test_quantity_sums_and_reduces_fractions() {
        assert_eq!(q(1, 3).add(q(2, 3)), Quantity::whole(1));
        assert_eq!(q(1, 2).add(q(1, 4)), q(3, 4));
        assert_eq!(q(2, 4), q(1, 2));
        assert_eq!(Quantity::new(1, 0), None);
    }

    #[test]
    fn test_quantity_display() {
        assert_eq!(Quantity::whole(14).to_string(), "14");
        assert_eq!(q(1, 2).to_string(), "1/2");
        assert_eq!(q(7, 4).to_string(), "1 3/4");
    }

    #[test]
    fn test_parse_ingredient_with_unit() {
        let oil = parse_ingredient("2 tablespoons olive oil");
        assert_eq!(oil.quantity, Some(Quantity::whole(2)));
        assert_eq!(oil.unit, Some("tablespoon"));
        assert_eq!(oil.item, "olive oil");
    }

    #[test]
    fn test_parse_ingredient_mixed_number_and_singular_unit() {
        let flour = parse_ingredient("1 3/4 cup all-purpose flour");
        assert_eq!(flour.quantity, Some(q(7, 4)));
        assert_eq!(flour.unit, Some("cup"));
        assert_eq!(flour.item, "all-purpose flour");
    }

    #[test]
    fn test_parse_ingredient_drops_preparation_note() {
        let onion = parse_ingredient("1 onion, diced");
        assert_eq!(onion.quantity, Some(Quantity::whole(1)));
        assert_eq!(onion.unit, None);
        assert_eq!(onion.item, "onion");
    }

    #[test]
    fn test_parse_ingredient_without_quantity() {
        let seasoning = parse_ingredient("Salt and pepper to taste");
        assert_eq!(seasoning.quantity, None);
        assert_eq!(seasoning.unit, None);
        assert_eq!(seasoning.item, "salt and pepper");
    }

    #[test]
    fn test_parse_ingredient_unit_of() {
        let salt = parse_ingredient("Pinch of salt");
        assert_eq!(salt.unit, Some("pinch"));
        assert_eq!(salt.item, "salt");
    }

    #[test]
    fn test_parse_ingredient_decimal_and_abbreviation() {
        let butter = parse_ingredient("0.5 tbsp butter");
        assert_eq!(butter.quantity, Some(q(1, 2)));
        assert_eq!(butter.unit, Some("tablespoon"));
        assert_eq!(butter.item, "butter");
    }

    #[test]
    fn test_parse_ingredient_only_a_number_keeps_the_line() {
        assert_eq!(parse_ingredient("2").item, "2");
        assert_eq!(parse_ingredient("").item, "");
    }

    #[test]
    fn test_staples() {
        for staple in [
            "olive oil",
            "vegetable oil",
            "salt and pepper",
            "salt",
            "kosher salt",
            "garlic",
        ] {
            assert!(is_staple(staple), "{staple}");
        }
        for item in ["chicken", "garlic bread", "boiled eggs"] {
            assert!(!is_staple(item), "{item}");
        }
    }

    #[test]
    fn test_shopping_list_sums_repeated_ingredients() {
        // Seven recipes that each use the same three staples: the old list
        // showed each once, hiding six of the seven.
        let mut lines = Vec::new();
        for _ in 0..7 {
            lines.extend([
                "2 tablespoons olive oil",
                "Salt and pepper to taste",
                "2 cloves garlic, minced",
            ]);
        }
        lines.extend(["1 lb chicken", "1 lb chicken", "2 cups broccoli"]);
        let list = build_shopping_list(lines);

        let items: Vec<String> = list.items.iter().map(ToString::to_string).collect();
        assert_eq!(items, ["2 cups broccoli", "2 lb chicken"]);
        let staples: Vec<String> = list.staples.iter().map(ToString::to_string).collect();
        assert_eq!(
            staples,
            [
                "14 cloves garlic",
                "14 tablespoons olive oil",
                "Salt and pepper"
            ]
        );
    }

    #[test]
    fn test_shopping_list_keeps_units_apart() {
        let list = build_shopping_list(["1 cup butter", "2 tablespoons butter", "1/2 cup butter"]);
        assert_eq!(list.items.len(), 1);
        assert_eq!(
            list.items[0].to_string(),
            "1 1/2 cups + 2 tablespoons butter"
        );
    }

    #[test]
    fn test_shopping_list_counts_and_unmeasured() {
        let list = build_shopping_list(["4 eggs", "2 eggs", "Olive oil", "1 tablespoon olive oil"]);
        assert_eq!(list.items[0].to_string(), "6 eggs");
        assert_eq!(
            list.staples[0].to_string(),
            "1 tablespoon olive oil (and more to taste)"
        );
    }

    #[test]
    fn test_shopping_list_empty() {
        let list = build_shopping_list(Vec::<String>::new());
        assert!(list.is_empty());
    }

    #[test]
    fn test_staples_on_hand_lists_each_staple_once() {
        // The plan names its staples in words; the recipes give amounts. A
        // reader sees one list: the amounts, then anything the recipes miss.
        let list = build_shopping_list([
            "2 tablespoons olive oil",
            "2 tablespoons olive oil",
            "Salt and pepper to taste",
            "2 cloves garlic, minced",
            "1 lb chicken",
        ]);
        let plan: Vec<String> = [
            "Olive oil",
            "Kosher salt",
            "Black pepper",
            "Garlic",
            "Butter",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(
            staples_on_hand(&plan, &list.staples),
            [
                "2 cloves garlic",
                "4 tablespoons olive oil",
                "Salt and pepper",
                "Butter"
            ]
        );
    }

    fn lines_of(list: &ShoppingList) -> Vec<String> {
        list.items.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn test_shopping_list_merges_the_same_thing_in_other_words() {
        // Week 51 listed "2 yellow onion" and "2 yellow onions" apart.
        let list = build_shopping_list([
            "2 yellow onions, diced",
            "1 large yellow onion",
            "1 lemon",
            "1 lemon, juiced",
            "1/3 cup chopped fresh parsley",
            "1/4 cup parsley",
            "1 cup shredded cheddar cheese",
            "1/2 cup cheddar",
            "2 large eggs",
            "1 egg",
        ]);
        assert_eq!(
            lines_of(&list),
            [
                "1 1/2 cups cheddar",
                "3 eggs",
                "2 lemons",
                "7/12 cup parsley",
                "3 yellow onions"
            ]
        );
    }

    #[test]
    fn test_shopping_list_counts_herb_leaves_with_the_herb() {
        let list = build_shopping_list([
            "1 tablespoon chopped fresh sage",
            "16 fresh sage leaves",
            "2 bay leaves",
        ]);
        assert_eq!(
            lines_of(&list),
            ["2 bay leaves", "1 tablespoon + 16 leaves sage"]
        );
    }

    #[test]
    fn test_shopping_list_one_lemon_stays_singular() {
        let list = build_shopping_list(["1 lemon"]);
        assert_eq!(lines_of(&list), ["1 lemon"]);
    }

    #[test]
    fn test_shopping_list_sums_cans_by_size() {
        let list = build_shopping_list([
            "1 can (15 oz) chickpeas, drained",
            "2 cans (15 oz each) chickpeas, drained and rinsed",
            "1 can (28 oz) crushed tomatoes",
            "1 can (14.5 oz) crushed tomatoes",
        ]);
        assert_eq!(
            lines_of(&list),
            [
                "3 cans (15 oz) chickpeas",
                "1 can (28 oz) + 1 can (14.5 oz) crushed tomatoes"
            ]
        );
        assert!(list.items.iter().all(|line| line.aisle == Aisle::Pantry));
    }

    #[test]
    fn test_shopping_list_splits_plus_into_two_amounts() {
        let list = build_shopping_list([
            "1/3 cup plus 1 tablespoon olive oil, divided",
            "2 tablespoons olive oil, plus 1/3 cup for brushing",
            "1 tablespoon soy sauce, plus more to taste",
        ]);
        let staples: Vec<String> = list.staples.iter().map(ToString::to_string).collect();
        assert_eq!(staples, ["2/3 cup + 3 tablespoons olive oil"]);
        assert_eq!(lines_of(&list), ["1 tablespoon soy sauce"]);
    }

    #[test]
    fn test_parse_ingredient_range_counts_its_top() {
        let chiles = parse_ingredient("2 to 4 red Thai or serrano chiles, thinly sliced");
        assert_eq!(chiles.quantity, Some(Quantity::whole(4)));
        assert_eq!(chiles.item, "red thai or serrano chiles");
        let cayenne = parse_ingredient("1/4 to 1/2 teaspoon cayenne pepper");
        assert_eq!(cayenne.quantity, Some(q(1, 2)));
        assert_eq!(cayenne.unit, Some("teaspoon"));
    }

    #[test]
    fn test_parse_ingredient_keeps_words_before_a_describing_comma() {
        let thighs = parse_ingredient("8 bone-in, skin-on chicken thighs, trimmed");
        assert_eq!(thighs.item, "bone-in skin-on chicken thighs");
        let steaks = parse_ingredient("2 strip steaks (about 8 oz each, 1 inch thick)");
        assert_eq!(steaks.item, "strip steaks (about 8 oz each, 1 inch thick)");
    }

    #[test]
    fn test_parse_ingredient_size_before_unit() {
        let garlic = parse_ingredient("1 small clove garlic, grated");
        assert_eq!(garlic.unit, Some("clove"));
        assert_eq!(garlic.item, "garlic");
        let bread = parse_ingredient("4 thick slices crusty bread");
        assert_eq!(bread.unit, Some("slice"));
        assert_eq!(bread.item, "crusty bread");
    }

    #[test]
    fn test_shopping_list_by_aisle_groups_in_shop_order() {
        let list = build_shopping_list([
            "1 cup frozen peas",
            "1 teaspoon ground cumin",
            "1 lb spaghetti",
            "4 hamburger buns",
            "1 cup milk",
            "1 lb ground beef",
            "2 carrots",
            "2 tablespoons olive oil",
        ]);
        let aisles: Vec<Aisle> = list.by_aisle().iter().map(|(aisle, _)| *aisle).collect();
        assert_eq!(aisles, Aisle::ALL);
        let total: usize = list.by_aisle().iter().map(|(_, items)| items.len()).sum();
        assert_eq!(total, list.items.len(), "every item is in one aisle");
    }

    #[test]
    fn test_staples_on_hand_without_recipes_is_the_plan_list() {
        let plan: Vec<String> = ["Olive oil", " ", "Garlic"].map(String::from).to_vec();
        assert_eq!(staples_on_hand(&plan, &[]), ["Olive oil", "Garlic"]);
    }
}
