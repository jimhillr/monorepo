//! One name per thing to buy.
//!
//! Recipes name the same thing in different words: "2 yellow onions",
//! "1 large yellow onion", "1/3 cup chopped fresh parsley" and "1/4 cup
//! parsley". [`key`] folds those words to one name, so the shopping list sums
//! them on one line, and [`NameForms`] remembers how the recipes spelled it,
//! so the line reads "3 yellow onions" and not "3 yellow onion".

/// Words that say how big one is or how it is cut, not what to buy. They
/// are dropped from the front of a name ("large eggs" and "eggs" are one
/// line).
const DESCRIPTORS: &[&str] = &[
    "large", "medium", "small", "chopped", "finely", "coarsely", "roughly", "diced", "minced",
    "packed", "fresh", "grated", "shredded", "crumbled", "thinly", "sliced",
];

/// "Fresh" stays in front of these: fresh mozzarella and fresh pork chorizo
/// are different things to buy from mozzarella and chorizo, and "fresh or
/// frozen" is a choice.
const KEEPS_FRESH: &[&str] = &["mozzarella", "pork", "or"];

/// Cheeses whose name is the same with or without "cheese" after it.
const NAMED_CHEESES: &[&str] = &[
    "cheddar",
    "parmesan",
    "mozzarella",
    "feta",
    "ricotta",
    "provolone",
    "gruyère",
    "swiss",
    "jack",
    "cotija",
    "romano",
];

/// Words that end in "s" but are not plurals.
const NOT_PLURAL: &[&str] = &[
    "molasses",
    "brussels",
    "swiss",
    "hummus",
    "couscous",
    "asparagus",
];

/// Plurals the rules in [`singular`] get wrong: (plural, singular).
const IRREGULAR: &[(&str, &str)] = &[
    ("leaves", "leaf"),
    ("loaves", "loaf"),
    ("halves", "half"),
    ("chilies", "chili"),
    ("cookies", "cookie"),
];

/// The singular of one word: "onions" to "onion", "tomatoes" to "tomato",
/// "cherries" to "cherry", "radishes" to "radish". Other words come back
/// as they are.
pub(crate) fn singular(word: &str) -> String {
    if let Some((_, one)) = IRREGULAR.iter().find(|(many, _)| *many == word) {
        return (*one).to_string();
    }
    if NOT_PLURAL.contains(&word) || word.chars().count() <= 3 || !word.ends_with('s') {
        return word.to_string();
    }
    if word.ends_with("ss") || word.ends_with("us") || word.ends_with("is") {
        return word.to_string();
    }
    if let Some(stem) = word.strip_suffix("ies") {
        return format!("{stem}y");
    }
    if let Some(stem) = word.strip_suffix("oes") {
        return format!("{stem}o");
    }
    for ending in ["ches", "shes", "xes"] {
        if word.ends_with(ending) {
            return word[..word.len() - 2].to_string();
        }
    }
    word[..word.len() - 1].to_string()
}

/// The plural of one word, for a count of more than one when every recipe
/// spelled the thing in the singular ("1 lemon" twice is "2 lemons").
pub(crate) fn plural(word: &str) -> String {
    if let Some((many, _)) = IRREGULAR.iter().find(|(_, one)| *one == word) {
        return (*many).to_string();
    }
    if matches!(word, "tomato" | "potato" | "mango") {
        return format!("{word}es");
    }
    let before_y = word
        .strip_suffix('y')
        .and_then(|stem| stem.chars().last())
        .is_some_and(|c| !"aeiou".contains(c));
    if before_y {
        return format!("{}ies", &word[..word.len() - 1]);
    }
    if ["ch", "sh", "s", "x", "z"]
        .iter()
        .any(|e| word.ends_with(e))
    {
        return format!("{word}es");
    }
    format!("{word}s")
}

/// The name a shopping list sums under: lower case, without a leading size
/// or cut ("large", "chopped", "fresh"), without "(optional)", without
/// "cheese" after a named cheese, and with its last word singular.
///
/// ```
/// use cookbook_core::shopping::item_key;
///
/// assert_eq!(item_key("large yellow onions"), "yellow onion");
/// assert_eq!(item_key("chopped fresh parsley"), "parsley");
/// assert_eq!(item_key("shredded cheddar cheese"), "cheddar");
/// ```
#[must_use]
pub fn item_key(item: &str) -> String {
    let item = item.trim().to_lowercase();
    let item = item.strip_suffix("(optional)").unwrap_or(&item).trim();
    let mut words: Vec<&str> = item.split_whitespace().collect();

    while words.len() > 1 && DESCRIPTORS.contains(&words[0]) {
        if words[0] == "fresh" && KEEPS_FRESH.contains(&words[1]) {
            break;
        }
        words.remove(0);
    }
    if let [.., named, "cheese"] = words.as_slice()
        && NAMED_CHEESES.contains(named)
    {
        words.pop();
    }
    let mut key: Vec<String> = words.iter().map(|w| (*w).to_string()).collect();
    if let Some(last) = key.last_mut()
        && last.chars().all(|c| c.is_alphabetic() || c == '-')
    {
        *last = singular(last);
    }
    key.join(" ")
}

/// Words whose plural is the same word ("2 zucchini").
const SAME_PLURAL: &[&str] = &[
    "zucchini",
    "squash",
    "okra",
    "kale",
    "broccoli",
    "asparagus",
    "shrimp",
    "salmon",
    "cod",
    "fish",
    "tuna",
    "spinach",
    "lettuce",
    "celery",
    "romaine",
    "naan",
    "bok choy",
];

/// True when a name can be made plural by its last word: not a choice
/// ("cod or tilapia"), not "peppers in adobo" and not one that ends in
/// brackets.
fn can_pluralize(key: &str) -> bool {
    key.ends_with(|c: char| c.is_alphabetic())
        && !key.contains(" or ")
        && !key.contains(" in ")
        && !key.contains('(')
        && !SAME_PLURAL.iter().any(|w| key.ends_with(w))
}

/// How the recipes spelled one thing: its key and, if any recipe wrote it in
/// the plural, that plural.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NameForms {
    /// The key, from [`item_key`].
    pub key: String,
    /// The plural a recipe used, such as "yellow onions".
    pub plural: Option<String>,
}

impl NameForms {
    /// The forms of a fresh line's item.
    pub fn new(item: &str) -> Self {
        let mut forms = Self {
            key: item_key(item),
            plural: None,
        };
        forms.saw(item);
        forms
    }

    /// Remember the plural if `item` is one.
    pub fn saw(&mut self, item: &str) {
        if self.plural.is_some() {
            return;
        }
        let words: Vec<&str> = self.key.split_whitespace().collect();
        let Some(last) = item.split_whitespace().last().map(str::to_lowercase) else {
            return;
        };
        if words.last().is_some_and(|key_last| *key_last != last) && singular(&last) != last {
            let mut plural: Vec<String> = words.iter().map(|w| (*w).to_string()).collect();
            if let Some(end) = plural.last_mut() {
                *end = last;
            }
            self.plural = Some(plural.join(" "));
        }
    }

    /// The name to print: the plural when there is more than one or a
    /// recipe wrote it that way, else the key.
    pub fn display(&self, many: bool, measured_by_unit: bool) -> String {
        match &self.plural {
            Some(plural) if many || measured_by_unit => plural.clone(),
            Some(_) => self.key.clone(),
            None if many && can_pluralize(&self.key) => {
                let mut words: Vec<String> =
                    self.key.split_whitespace().map(str::to_string).collect();
                if let Some(last) = words.last_mut() {
                    *last = plural(last);
                }
                words.join(" ")
            }
            None => self.key.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_singular() {
        for (many, one) in [
            ("onions", "onion"),
            ("tomatoes", "tomato"),
            ("potatoes", "potato"),
            ("cherries", "cherry"),
            ("radishes", "radish"),
            ("leaves", "leaf"),
            ("chilies", "chili"),
            ("jalapeños", "jalapeño"),
            ("asparagus", "asparagus"),
            ("molasses", "molasses"),
            ("peas", "pea"),
            ("onion", "onion"),
        ] {
            assert_eq!(singular(many), one, "{many}");
        }
    }

    #[test]
    fn test_plural() {
        for (one, many) in [
            ("lemon", "lemons"),
            ("tomato", "tomatoes"),
            ("cherry", "cherries"),
            ("radish", "radishes"),
            ("leaf", "leaves"),
            ("avocado", "avocados"),
        ] {
            assert_eq!(plural(one), many, "{one}");
        }
    }

    #[test]
    fn test_item_key_folds_sizes_cuts_and_plurals() {
        for (item, key) in [
            ("yellow onions", "yellow onion"),
            ("large yellow onion", "yellow onion"),
            ("chopped fresh parsley", "parsley"),
            ("fresh parsley", "parsley"),
            ("packed fresh parsley", "parsley"),
            ("fresh mozzarella", "fresh mozzarella"),
            ("fresh or frozen sliced okra", "fresh or frozen sliced okra"),
            ("parmesan cheese", "parmesan"),
            ("cream cheese", "cream cheese"),
            ("goat cheese", "goat cheese"),
            ("anchovy fillets (optional)", "anchovy fillet"),
            ("large eggs", "egg"),
            ("bay leaves", "bay leaf"),
            (
                "tilapia fillets (5 to 6 oz each)",
                "tilapia fillets (5 to 6 oz each)",
            ),
        ] {
            assert_eq!(item_key(item), key, "{item}");
        }
    }

    #[test]
    fn test_display_prints_the_plural_the_recipes_used() {
        let mut onion = NameForms::new("yellow onion");
        assert_eq!(onion.display(false, false), "yellow onion");
        assert_eq!(onion.display(true, false), "yellow onions");
        onion.saw("yellow onions");
        assert_eq!(onion.display(true, false), "yellow onions");

        let beans = NameForms::new("green beans");
        assert_eq!(beans.display(false, true), "green beans");
        assert_eq!(beans.display(false, false), "green bean");

        let broccoli = NameForms::new("broccoli");
        assert_eq!(broccoli.display(false, true), "broccoli");
    }
}
