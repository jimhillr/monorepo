//! Which part of the shop a thing to buy is in.
//!
//! [`aisle_of`] reads an item's name (its key from
//! [`item_key`](super::item_key)) and matches words in a fixed order, so
//! "chicken broth" is pantry before it can be meat, "peanut butter" is
//! pantry before it can be dairy, and "butter lettuce" is produce. Anything
//! no rule names is pantry, where most of what is left (pasta, rice, beans,
//! flour) is shelved.

use std::fmt;

use super::name::singular;

/// A part of the shop. The order is the order a shopping list shows them,
/// roughly the walk through a grocery store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Aisle {
    /// Fruit, vegetables and fresh herbs.
    Produce,
    /// Meat, poultry and fish.
    MeatAndSeafood,
    /// Milk, butter, cheese, yogurt and eggs.
    DairyAndEggs,
    /// Bread, buns, tortillas and dough.
    Bakery,
    /// Cans, jars, pasta, rice, beans, sauces, baking and the rest of the
    /// shelves.
    Pantry,
    /// Dried herbs, ground spices and seasoning blends.
    Spices,
    /// The freezer case.
    Frozen,
}

impl Aisle {
    /// Every aisle, in the order a list shows them.
    pub const ALL: [Self; 7] = [
        Self::Produce,
        Self::MeatAndSeafood,
        Self::DairyAndEggs,
        Self::Bakery,
        Self::Pantry,
        Self::Spices,
        Self::Frozen,
    ];

    /// The heading a list shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Produce => "Produce",
            Self::MeatAndSeafood => "Meat and seafood",
            Self::DairyAndEggs => "Dairy and eggs",
            Self::Bakery => "Bread and bakery",
            Self::Pantry => "Pantry",
            Self::Spices => "Spices",
            Self::Frozen => "Frozen",
        }
    }
}

impl fmt::Display for Aisle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Herbs that are spices when the recipe says "dried" ("dried thyme"), and
/// produce otherwise.
const HERBS: &[&str] = &[
    "thyme", "rosemary", "sage", "mint", "dill", "basil", "parsley", "oregano", "marjoram",
    "italian", "chive",
];

/// The rules, checked in order; the first aisle with a matching phrase wins.
/// Phrases are singular words in a row.
const RULES: &[(Aisle, &[&str])] = &[
    (Aisle::Frozen, &["frozen"]),
    (Aisle::Bakery, &["bun"]),
    (Aisle::Pantry, &["noodle"]),
    (
        Aisle::Spices,
        &[
            "cumin",
            "coriander",
            "paprika",
            "turmeric",
            "cinnamon",
            "nutmeg",
            "allspice",
            "clove",
            "cayenne",
            "chili powder",
            "curry powder",
            "garam masala",
            "five-spice",
            "seven-spice",
            "seasoning",
            "bay leaf",
            "peppercorn",
            "pepper flake",
            "chili flake",
            "saffron",
            "sumac",
            "herbes de provence",
            "garlic powder",
            "onion powder",
            "seed",
            "caraway",
            "cardamom",
            "celery salt",
            "flaky salt",
            "dry mustard",
            "ground ginger",
            "oregano",
            "marjoram",
            "achiote",
            "sazón",
        ],
    ),
    (
        Aisle::Produce,
        &[
            "green bean",
            "snap pea",
            "lemon juice",
            "lime juice",
            "lettuce",
            "romaine",
            "bell pepper",
        ],
    ),
    (Aisle::Pantry, &["chip", "wrapper", "tostada"]),
    (Aisle::Bakery, &["tortilla"]),
    (
        Aisle::Pantry,
        &[
            "broth",
            "crushed",
            "peeled tomato",
            "stock",
            "sauce",
            "paste",
            "vinegar",
            "juice",
            "puree",
            "salsa",
            "wrapper",
            "chip",
            "cracker",
            "breadcrumb",
            "panko",
            "peanut butter",
            "coconut milk",
            "evaporated milk",
            "adobo",
            "sun-dried",
            "oil-packed",
            "cider",
            "wine",
            "sherry",
            "mirin",
            "bourbon",
            "vodka",
            "brandy",
            "cognac",
            "stout",
            "port",
            "kimchi",
            "miso",
            "tahini",
            "gochujang",
            "sriracha",
            "ketchup",
            "mayonnaise",
            "mustard",
            "relish",
            "pickle",
            "pepperoncini",
            "giardiniera",
            "olive",
            "caper",
            "honey",
            "syrup",
            "sugar",
            "flour",
            "cornstarch",
            "cornmeal",
            "baking",
            "tortellini",
            "gnocchi",
            "dried",
            "chutney",
            "jam",
            "chocolate",
            "nori",
            "anchovy",
            "water",
            "sofrito",
            "tostada",
            "pesto",
            "lentil",
        ],
    ),
    (
        Aisle::Bakery,
        &[
            "bread",
            "bun",
            "roll",
            "baguette",
            "loaf",
            "pita",
            "naan",
            "tortilla",
            "croissant",
            "brioche",
            "pizza dough",
            "pie crust",
            "puff pastry",
            "phyllo dough",
        ],
    ),
    (
        Aisle::DairyAndEggs,
        &[
            "milk",
            "butter",
            "buttermilk",
            "cream",
            "cheese",
            "cheddar",
            "parmesan",
            "mozzarella",
            "feta",
            "ricotta",
            "gruyère",
            "provolone",
            "jack",
            "cotija",
            "queso",
            "pecorino",
            "yogurt",
            "half-and-half",
            "swiss",
            "egg",
            "ghee",
        ],
    ),
    (
        Aisle::MeatAndSeafood,
        &[
            "beef",
            "chicken",
            "pork",
            "lamb",
            "turkey",
            "veal",
            "sausage",
            "bacon",
            "ham",
            "salami",
            "pepperoni",
            "prosciutto",
            "pancetta",
            "chorizo",
            "kielbasa",
            "andouille",
            "bratwurst",
            "capicola",
            "mortadella",
            "hot dog",
            "steak",
            "brisket",
            "short rib",
            "ribeye",
            "rib-eye",
            "sirloin",
            "london broil",
            "tri-tip",
            "chop",
            "tenderloin",
            "cutlet",
            "drumstick",
            "thigh",
            "wing",
            "shrimp",
            "salmon",
            "cod",
            "tilapia",
            "fish",
            "haddock",
            "halibut",
            "trout",
            "tuna",
            "clam",
            "mussel",
            "crab",
            "crabmeat",
            "catfish",
            "swordfish",
            "sole",
            "flounder",
        ],
    ),
    (
        Aisle::Produce,
        &[
            "onion",
            "scallion",
            "shallot",
            "leek",
            "garlic",
            "tomato",
            "potato",
            "carrot",
            "celery",
            "cucumber",
            "zucchini",
            "squash",
            "eggplant",
            "mushroom",
            "lemon",
            "lime",
            "orange",
            "apple",
            "avocado",
            "banana",
            "cilantro",
            "parsley",
            "basil",
            "mint",
            "dill",
            "rosemary",
            "thyme",
            "sage",
            "chive",
            "ginger",
            "broccoli",
            "cauliflower",
            "asparagus",
            "corn",
            "beet",
            "radish",
            "parsnip",
            "okra",
            "bok choy",
            "arugula",
            "spinach",
            "kale",
            "cabbage",
            "coleslaw",
            "green",
            "sprout",
            "fennel",
            "tomatillo",
            "mango",
            "pineapple",
            "strawberry",
            "grape",
            "cherry",
            "rhubarb",
            "plantain",
            "lemongrass",
            "jalapeño",
            "poblano",
            "serrano",
            "habanero",
            "scotch bonnet",
            "chile",
            "chili",
            "pepper",
            "pico de gallo",
            "pumpkin",
            "tofu",
        ],
    ),
];

/// The aisle for an item key. Items no rule names are [`Aisle::Pantry`].
///
/// ```
/// use cookbook_core::shopping::{Aisle, aisle_of};
///
/// assert_eq!(aisle_of("yellow onion"), Aisle::Produce);
/// assert_eq!(aisle_of("chicken broth"), Aisle::Pantry);
/// assert_eq!(aisle_of("ground cumin"), Aisle::Spices);
/// ```
#[must_use]
pub fn aisle_of(item: &str) -> Aisle {
    let words: Vec<String> = item
        .to_lowercase()
        .split_whitespace()
        .map(|w| singular(w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-')))
        .filter(|w| !w.is_empty())
        .collect();
    if words.first().is_some_and(|w| w == "dried")
        && words.get(1).is_some_and(|w| HERBS.contains(&w.as_str()))
    {
        return Aisle::Spices;
    }
    RULES
        .iter()
        .find(|(_, phrases)| phrases.iter().any(|phrase| has_phrase(&words, phrase)))
        .map_or(Aisle::Pantry, |(aisle, _)| *aisle)
}

/// True when `phrase`'s words appear in a row in `words`.
fn has_phrase(words: &[String], phrase: &str) -> bool {
    let wanted: Vec<&str> = phrase.split_whitespace().collect();
    words
        .windows(wanted.len())
        .any(|window| window.iter().zip(&wanted).all(|(w, p)| *w == singular(p)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aisle_of_common_items() {
        for (item, aisle) in [
            ("yellow onion", Aisle::Produce),
            ("parsley", Aisle::Produce),
            ("green bean", Aisle::Produce),
            ("butter lettuce", Aisle::Produce),
            ("red bell pepper", Aisle::Produce),
            ("boneless skinless chicken thigh", Aisle::MeatAndSeafood),
            ("ground beef", Aisle::MeatAndSeafood),
            ("shrimp", Aisle::MeatAndSeafood),
            ("cod fillet", Aisle::MeatAndSeafood),
            ("egg", Aisle::DairyAndEggs),
            ("shredded cheddar", Aisle::DairyAndEggs),
            ("heavy cream", Aisle::DairyAndEggs),
            ("butter", Aisle::DairyAndEggs),
            ("hamburger bun", Aisle::Bakery),
            ("flour tortilla", Aisle::Bakery),
            ("chicken broth", Aisle::Pantry),
            ("peanut butter", Aisle::Pantry),
            ("coconut milk", Aisle::Pantry),
            ("crushed tomato", Aisle::Pantry),
            ("tomato paste", Aisle::Pantry),
            ("fish sauce", Aisle::Pantry),
            ("spaghetti", Aisle::Pantry),
            ("long-grain white rice", Aisle::Pantry),
            ("wide egg noodle", Aisle::Pantry),
            ("dried cranberry", Aisle::Pantry),
            ("ground cumin", Aisle::Spices),
            ("dried thyme", Aisle::Spices),
            ("red pepper flake", Aisle::Spices),
            ("bay leaf", Aisle::Spices),
            ("frozen pea", Aisle::Frozen),
            ("frozen chopped spinach", Aisle::Frozen),
        ] {
            assert_eq!(aisle_of(item), aisle, "{item}");
        }
    }

    #[test]
    fn test_aisle_reads_plurals_inside_a_name() {
        assert_eq!(aisle_of("bell peppers in mixed colors"), Aisle::Produce);
        assert_eq!(aisle_of("chicken wings"), Aisle::MeatAndSeafood);
    }

    #[test]
    fn test_aisle_order_is_the_list_order() {
        let mut sorted = Aisle::ALL;
        sorted.sort();
        assert_eq!(sorted, Aisle::ALL);
    }
}
