//! Food safety from a recipe's own text: the major allergens its ingredients
//! hold, diet tags its ingredients contradict, and the safe internal
//! temperature its raw meat needs.
//!
//! The rules are in `docs/content-format.md` ("Safety checks"). The data
//! tests in `data_md` run [`problems`] over every recipe in `content/`, so CI
//! fails a recipe tagged `gluten-free` that uses flour, or a chicken recipe
//! with no `Safe Temperature:` line.

pub mod doneness;
pub mod foods;
mod labels;
mod serving;
pub mod temperature;
mod terms;

pub use doneness::undercooked_notes;
pub use foods::Food;
pub use labels::label_line;
pub use serving::{served_but_unlisted, unlisted_allergens};
pub use temperature::{RawMeat, temperatures_f};

use crate::{Recipe, RecipeStatus};

/// The allergens a recipe names, in the order they are listed: the nine a US
/// label must name (FALCPA and the FASTER Act), and mollusks, which many
/// people allergic to shellfish avoid too.
pub const ALLERGENS: [Food; 10] = [
    Food::Milk,
    Food::Eggs,
    Food::Fish,
    Food::Shellfish,
    Food::Mollusks,
    Food::TreeNuts,
    Food::Peanuts,
    Food::Wheat,
    Food::Soy,
    Food::Sesame,
];

/// A diet tag and the foods a recipe with it must not use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DietTag {
    /// The tag as written in a recipe's `Tags:` line.
    pub tag: &'static str,
    /// Foods the tag rules out.
    pub rules_out: &'static [Food],
}

const VEGETARIAN_NOT: &[Food] = &[
    Food::Meat,
    Food::Poultry,
    Food::Fish,
    Food::Shellfish,
    Food::Mollusks,
    Food::Gelatin,
];

/// Every diet tag the checks know, with the foods it rules out.
pub const DIET_TAGS: [DietTag; 7] = [
    DietTag {
        tag: "gluten-free",
        rules_out: &[Food::Wheat, Food::OtherGluten],
    },
    DietTag {
        tag: "dairy-free",
        rules_out: &[Food::Milk],
    },
    DietTag {
        tag: "egg-free",
        rules_out: &[Food::Eggs],
    },
    DietTag {
        tag: "nut-free",
        rules_out: &[Food::TreeNuts, Food::Peanuts],
    },
    DietTag {
        tag: "vegetarian",
        rules_out: VEGETARIAN_NOT,
    },
    DietTag {
        tag: "vegan",
        rules_out: &[
            Food::Meat,
            Food::Poultry,
            Food::Fish,
            Food::Shellfish,
            Food::Mollusks,
            Food::Gelatin,
            Food::Milk,
            Food::Eggs,
            Food::Honey,
        ],
    },
    DietTag {
        tag: "pescatarian",
        rules_out: &[Food::Meat, Food::Poultry, Food::Gelatin],
    },
];

impl Food {
    /// The allergen's name as a reader sees it, such as "tree nuts", or
    /// `None` for a group that isn't one of [`ALLERGENS`].
    #[must_use]
    pub fn allergen_name(self) -> Option<&'static str> {
        Some(match self {
            Food::Milk => "milk",
            Food::Eggs => "eggs",
            Food::Fish => "fish",
            Food::Shellfish => "shellfish",
            Food::Mollusks => "mollusks",
            Food::TreeNuts => "tree nuts",
            Food::Peanuts => "peanuts",
            Food::Wheat => "wheat",
            Food::Soy => "soy",
            Food::Sesame => "sesame",
            _ => return None,
        })
    }
}

/// The major allergens in `recipe`'s ingredients, in [`ALLERGENS`] order.
/// Either side of an "or" counts, so "butter or olive oil" lists milk.
#[must_use]
pub fn allergens(recipe: &Recipe) -> Vec<Food> {
    ALLERGENS
        .into_iter()
        .filter(|food| {
            recipe
                .ingredients
                .iter()
                .any(|i| food.found_in(i).is_some())
        })
        .collect()
}

/// The "Contains: milk, eggs, wheat" line for `recipe`, or `None` when its
/// ingredients hold none of the major allergens.
#[must_use]
pub fn allergen_line(recipe: &Recipe) -> Option<String> {
    let names: Vec<&str> = allergens(recipe)
        .into_iter()
        .filter_map(Food::allergen_name)
        .collect();
    (!names.is_empty()).then(|| format!("Contains: {}", names.join(", ")))
}

/// The kinds of raw meat in `recipe`'s ingredients, hottest first.
#[must_use]
pub fn raw_meat(recipe: &Recipe) -> Vec<RawMeat> {
    RawMeat::ALL
        .into_iter()
        .filter(|meat| {
            recipe
                .ingredients
                .iter()
                .any(|i| meat.found_in(i).is_some())
        })
        .collect()
}

/// The lowest internal temperature, in °F, that makes all of `recipe`'s raw
/// meat safe, or `None` when it has none.
#[must_use]
pub fn safe_minimum_f(recipe: &Recipe) -> Option<u32> {
    raw_meat(recipe).into_iter().map(RawMeat::minimum_f).max()
}

/// Everything wrong with `recipe`'s safety information, one sentence each:
/// tags and temperatures, and foods its steps name but its ingredients don't.
/// Placeholders are left out: they say not to cook from them.
#[must_use]
pub fn problems(recipe: &Recipe) -> Vec<String> {
    if recipe.status == RecipeStatus::Placeholder {
        return Vec::new();
    }
    let mut found = diet_tag_problems(recipe);
    found.extend(temperature_problem(recipe));
    found.extend(unlisted_allergens(recipe));
    found.extend(served_but_unlisted(recipe));
    found
}

/// One sentence for each diet tag that an ingredient contradicts.
fn diet_tag_problems(recipe: &Recipe) -> Vec<String> {
    let mut found = Vec::new();
    for diet in DIET_TAGS.iter().filter(|d| recipe.has_tag(d.tag)) {
        for ingredient in &recipe.ingredients {
            if let Some(word) = diet
                .rules_out
                .iter()
                .find_map(|food| food.found_in(ingredient))
            {
                found.push(format!(
                    "tagged {} but \"{ingredient}\" has {word}",
                    diet.tag
                ));
            }
        }
    }
    found
}

/// A sentence when `recipe`'s raw meat needs a safe temperature it doesn't state.
fn temperature_problem(recipe: &Recipe) -> Option<String> {
    let needed = safe_minimum_f(recipe)?;
    let stated = recipe
        .safe_temperature
        .as_deref()
        .map(temperatures_f)
        .unwrap_or_default();
    let meats: Vec<&str> = raw_meat(recipe).into_iter().map(RawMeat::label).collect();
    match stated.iter().max() {
        None => Some(format!(
            "has raw {} but no \"Safe Temperature:\" line; USDA says {needed}°F",
            meats.join(" and ")
        )),
        Some(&hottest) if hottest < needed => Some(format!(
            "has raw {} but its safe temperature tops out at {hottest}°F; USDA says {needed}°F",
            meats.join(" and ")
        )),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(tags: &[&str], ingredients: &[&str]) -> Recipe {
        let mut recipe = Recipe::new("r".to_string(), "R".to_string());
        recipe.tags = tags.iter().map(|t| (*t).to_string()).collect();
        recipe.ingredients = ingredients.iter().map(|i| (*i).to_string()).collect();
        recipe
    }

    #[test]
    fn lists_allergens_from_ingredients_counting_alternatives() {
        let r = recipe(
            &[],
            &[
                "2 tablespoons butter or olive oil",
                "1 eggplant",
                "1 cup coconut milk",
                "3 tablespoons soy sauce",
                "1 tablespoon toasted sesame seeds",
            ],
        );
        assert_eq!(
            allergens(&r),
            vec![Food::Milk, Food::Wheat, Food::Soy, Food::Sesame]
        );
        assert_eq!(
            allergen_line(&r).as_deref(),
            Some("Contains: milk, wheat, soy, sesame")
        );
        assert_eq!(allergen_line(&recipe(&[], &["1 cup rice"])), None);
    }

    #[test]
    fn flags_diet_tags_the_ingredients_contradict() {
        let r = recipe(
            &["gluten-free"],
            &["8 corn or flour tortillas", "1 lb beef"],
        );
        assert_eq!(
            problems(&r),
            vec!["tagged gluten-free but \"8 corn or flour tortillas\" has flour".to_string()]
                .into_iter()
                .chain(std::iter::once(
                    "has raw beef, lamb or veal but no \"Safe Temperature:\" line; USDA says 145°F"
                        .to_string()
                ))
                .collect::<Vec<_>>()
        );
        let ok = recipe(
            &["gluten-free"],
            &["3 tablespoons gluten-free soy sauce or tamari"],
        );
        assert!(problems(&ok).is_empty());
        let honey = recipe(&["vegan"], &["2 tablespoons honey"]);
        assert_eq!(problems(&honey).len(), 1);
    }

    #[test]
    fn flags_foods_that_hide_what_a_tag_rules_out() {
        let cases: [(&str, &str); 12] = [
            ("nut-free", "1/2 cup mixed nuts, chopped"),
            ("nut-free", "2 tablespoons satay sauce"),
            ("vegetarian", "1 cup mini marshmallows"),
            ("vegetarian", "2 oz mortadella"),
            ("egg-free", "1/2 cup hollandaise"),
            ("dairy-free", "1 cup tzatziki"),
            ("dairy-free", "1/2 cup chocolate chips"),
            ("gluten-free", "1 lb lo mein noodles or rice noodles"),
            ("gluten-free", "1 cup granola"),
            ("gluten-free", "3 tablespoons white miso"),
            ("gluten-free", "1 can red enchilada sauce"),
            ("gluten-free", "1 packet taco seasoning"),
        ];
        for (tag, line) in cases {
            assert_eq!(problems(&recipe(&[tag], &[line])).len(), 1, "{tag}: {line}");
        }
        let ok = recipe(
            &["gluten-free", "nut-free"],
            &[
                "3 tablespoons gluten-free white miso",
                "1/2 teaspoon ground nutmeg",
                "1 cup peanut-free sunflower seeds",
            ],
        );
        assert!(problems(&ok).is_empty());
    }

    #[test]
    fn lists_allergens_under_every_name_a_recipe_uses() {
        let cases: [(&str, &str); 9] = [
            ("1 lb lump crabmeat, picked over for shell", "shellfish"),
            ("1 crusty loaf, sliced, for serving", "wheat"),
            ("1 round Italian loaf, about 9 inches", "wheat"),
            ("2 round loaves", "wheat"),
            ("8 oz fideo", "wheat"),
            ("4 slices pepper jack", "milk"),
            ("1 lb sole fillets", "fish"),
            ("8 oz thin rice vermicelli noodles", ""),
            ("1 head butter or green leaf lettuce", ""),
        ];
        for (line, names) in cases {
            let expected = (!names.is_empty()).then(|| format!("Contains: {names}"));
            assert_eq!(allergen_line(&recipe(&[], &[line])), expected, "{line}");
        }
    }

    #[test]
    fn names_mollusks_beside_the_nine_major_allergens() {
        let chowder = recipe(&[], &["3 cans chopped clams", "Oyster crackers, to serve"]);
        assert_eq!(
            allergen_line(&chowder).as_deref(),
            Some("Contains: mollusks, wheat")
        );
        let mushrooms = recipe(&[], &["8 oz oyster mushrooms"]);
        assert_eq!(allergen_line(&mushrooms), None);
    }

    #[test]
    fn hidden_gluten_mixes_are_not_listed_as_wheat() {
        let r = recipe(&[], &["1 packet taco seasoning", "1 chicken bouillon cube"]);
        assert_eq!(allergen_line(&r), None);
    }

    #[test]
    fn asks_for_the_hottest_temperature_any_meat_needs() {
        let mut r = recipe(&[], &["1 lb chicken thighs", "4 pork chops"]);
        assert_eq!(safe_minimum_f(&r), Some(165));
        assert_eq!(problems(&r).len(), 1);
        r.safe_temperature = Some("145°F for the pork".to_string());
        assert!(problems(&r)[0].contains("tops out at 145°F"));
        r.safe_temperature = Some("165°F (74°C) for the chicken, 145°F for the pork".to_string());
        assert!(problems(&r).is_empty());
    }

    #[test]
    fn leaves_placeholders_alone() {
        let mut r = recipe(&["vegan"], &["1 lb chicken"]);
        r.status = RecipeStatus::Placeholder;
        assert!(problems(&r).is_empty());
    }
}
