//! Foods a recipe serves or cooks with but leaves out of its ingredients.
//!
//! The allergens and the shopping list both come from the ingredient lines,
//! so bread named only in "serve with crusty bread" was on neither.

use super::terms::{first_term, has_term, normalize};
use super::{ALLERGENS, allergens};
use crate::Recipe;

/// Cooking words that only look like an allergen in a step.
const COOKING_WORDS: &[&str] = &[
    "color of milk chocolate",
    "pasta water",
    "roll up",
    "roll it",
    "roll into",
];

/// A food served with a dish, the words that mean it in a step, and the words
/// an ingredient line may use for it.
struct Served {
    said: &'static [&'static str],
    listed: &'static [&'static str],
    /// Phrases that hold a `listed` word but aren't the food.
    not: &'static [&'static str],
}

const SERVED: &[Served] = &[
    Served {
        said: &["bread", "baguette", "toast", "loaf"],
        listed: &["bread", "loaf", "baguette", "ciabatta", "roll"],
        not: &["spring roll", "egg roll"],
    },
    same(&["naan"]),
    same(&["pita"]),
    same(&["biscuit"]),
    same(&["cornbread"]),
    same(&["couscous"]),
    same(&["quinoa"]),
    same(&["polenta"]),
    same(&["orzo"]),
    same(&["cracker"]),
    same(&["tortilla"]),
    Served {
        said: &["chip"],
        listed: &["chip"],
        not: &["chocolate chip"],
    },
    Served {
        said: &["rice"],
        listed: &["rice"],
        not: &["rice vinegar", "rice wine", "rice noodle", "rice paper"],
    },
    Served {
        said: &["pasta", "noodle"],
        listed: &[
            "pasta",
            "noodle",
            "spaghetti",
            "linguine",
            "penne",
            "fettuccine",
            "rigatoni",
            "orzo",
            "ramen",
            "udon",
            "macaroni",
            "vermicelli",
            "pappardelle",
            "tagliatelle",
            "farfalle",
            "rotini",
            "fusilli",
            "bucatini",
            "angel hair",
            "tortellini",
            "ziti",
        ],
        not: &["pasta sauce"],
    },
    Served {
        said: &["potato chip"],
        listed: &["potato chip"],
        not: &[],
    },
    Served {
        said: &["potato", "fries"],
        listed: &["potato", "fries"],
        not: &["potato chip"],
    },
    same(&["sour cream"]),
    same(&["yogurt"]),
    same(&["cheddar"]),
    same(&["monterey jack"]),
    same(&["parmesan"]),
    same(&["feta"]),
    same(&["avocado"]),
    same(&["coleslaw"]),
    same(&["pickle"]),
    same(&["broccoli"]),
    same(&["green bean"]),
    same(&["cilantro"]),
    same(&["parsley"]),
    same(&["hot sauce"]),
    Served {
        said: &["salsa"],
        listed: &["salsa", "tomato", "mango", "pineapple", "corn"],
        not: &[],
    },
    Served {
        said: &["green onion", "scallion"],
        listed: &["green onion", "scallion"],
        not: &[],
    },
    Served {
        said: &["salad", "greens"],
        listed: &[
            "greens", "lettuce", "romaine", "arugula", "spinach", "cucumber", "cabbage", "tomato",
            "kale", "bean", "corn", "fennel",
        ],
        not: &[],
    },
];

const fn same(words: &'static [&'static str]) -> Served {
    Served {
        said: words,
        listed: words,
        not: &[],
    }
}

/// One sentence for each step of `recipe` that names an allergen its
/// ingredients, and so its "Contains" line, leave out.
#[must_use]
pub fn unlisted_allergens(recipe: &Recipe) -> Vec<String> {
    let listed = allergens(recipe);
    let mut found = Vec::new();
    for step in &recipe.instructions {
        let text = normalize(step, COOKING_WORDS, &[]);
        for food in ALLERGENS.into_iter().filter(|food| !listed.contains(food)) {
            if let (Some(word), Some(name)) = (food.found_in(&text), food.allergen_name())
                && !names_an_ingredient(word, recipe)
            {
                found.push(format!(
                    "a step has {word} ({name}) but no ingredient does: \"{step}\""
                ));
            }
        }
    }
    found
}

/// True when an ingredient line has `word`: "warm the tortillas" is about the
/// corn tortillas in the list, which hold no wheat.
fn names_an_ingredient(word: &str, recipe: &Recipe) -> bool {
    recipe
        .ingredients
        .iter()
        .any(|line| has_term(&normalize(line, &[], &[]), word))
}

/// One sentence for each food that `recipe` says to serve, in a step or its
/// headnote, and no ingredient line has, so the shopping list lacks it.
#[must_use]
pub fn served_but_unlisted(recipe: &Recipe) -> Vec<String> {
    let headnote = recipe.description.as_deref().unwrap_or_default();
    recipe
        .instructions
        .iter()
        .map(String::as_str)
        .chain([headnote])
        .flat_map(|text| text.split(['.', ';']))
        .filter(|sentence| says_to_serve(sentence))
        .flat_map(|sentence| {
            SERVED
                .iter()
                .filter(|served| !is_listed(served, recipe))
                .filter_map(|served| {
                    let said = normalize(sentence, served.not, &[]);
                    first_term(&said, served.said)
                })
                .map(|word| {
                    format!(
                        "serves {word} that no ingredient has: \"{}\"",
                        sentence.trim()
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// True for a sentence that tells the cook to serve something.
fn says_to_serve(sentence: &str) -> bool {
    first_term(&normalize(sentence, &[], &[]), &["serve", "serving"]).is_some()
}

fn is_listed(served: &Served, recipe: &Recipe) -> bool {
    recipe
        .ingredients
        .iter()
        .any(|line| first_term(&normalize(line, served.not, &[]), served.listed).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(ingredients: &[&str], step: &str) -> Recipe {
        let mut recipe = Recipe::new("r".to_string(), "R".to_string());
        recipe.ingredients = ingredients.iter().map(|i| (*i).to_string()).collect();
        recipe.instructions = vec![step.to_string()];
        recipe
    }

    #[test]
    fn finds_an_allergen_only_a_step_names() {
        let soup = recipe(&["1 lb kale"], "Serve with crusty bread.");
        assert_eq!(
            unlisted_allergens(&soup),
            ["a step has bread (wheat) but no ingredient does: \"Serve with crusty bread.\""]
        );
        for (line, step) in [
            ("1 crusty loaf, to serve", "Serve with crusty bread."),
            ("8 corn tortillas", "Warm the tortillas."),
            ("1 lb kale", "Roll into a log."),
            ("1 lb kale", "Stir until the color of milk chocolate."),
        ] {
            assert!(
                unlisted_allergens(&recipe(&[line], step)).is_empty(),
                "{step}"
            );
        }
    }

    #[test]
    fn finds_a_served_food_the_list_lacks() {
        let curry = recipe(&["1 tablespoon rice vinegar"], "Simmer. Serve over rice.");
        assert_eq!(
            served_but_unlisted(&curry),
            ["serves rice that no ingredient has: \"Serve over rice\""]
        );
        let listed = recipe(&["1 cup long-grain white rice"], "Serve over rice.");
        assert!(served_but_unlisted(&listed).is_empty());
        let not_served = recipe(&["1 lb kale"], "Set aside the rice for tomorrow.");
        assert!(served_but_unlisted(&not_served).is_empty());
    }

    #[test]
    fn reads_the_headnote_too() {
        let mut okra = recipe(&["1 lb okra"], "Fry the okra.");
        okra.description = Some("Spiced okra. Serve with warm naan.".to_string());
        assert_eq!(served_but_unlisted(&okra).len(), 1);
    }
}
