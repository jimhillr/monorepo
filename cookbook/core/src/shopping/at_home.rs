//! What a week's list never sends anyone to the shop for: water from the
//! tap, and the week's own leftovers.

use super::{Aisle, aisle_of, item_key, parse_ingredient};
use crate::Recipe;

/// The tag of a recipe cooked from what an earlier dinner left.
const LEFTOVERS_TAG: &str = "leftovers";

/// Words before "water" that still mean the tap. Coconut water and sparkling
/// water are bought.
const TAP_WORDS: &[&str] = &["warm", "hot", "cold", "cool", "boiling", "lukewarm", "ice"];

/// True for an item that is only water: "water", "warm water". "Red wine or
/// water" is not: the wine may be bought.
pub(super) fn is_tap_water(item: &str) -> bool {
    match item.strip_suffix("water") {
        Some(before) => before.split_whitespace().all(|w| TAP_WORDS.contains(&w)),
        None => false,
    }
}

/// "Cornstarch mixed with 2 tablespoons water" is cornstarch to a shopper.
/// Other items come back as they are.
pub(super) fn without_mixing_water(item: &str) -> &str {
    match item.split_once(" mixed with ") {
        Some((dry, wet)) if is_tap_water(&parse_ingredient(wet).item) => dry,
        _ => item,
    }
}

/// A week's ingredient lines, in the plan's order, without the ones an
/// earlier dinner that week leaves over.
///
/// A line is left off when its recipe is tagged `leftovers`, it says
/// "leftover" or "cooked", and an earlier recipe that isn't tagged so buys
/// that meat or fish. Without such a dinner the line stays, because the
/// cook then has to buy it.
pub(crate) fn lines_to_buy(recipes: &[Recipe]) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut cooked_earlier: Vec<String> = Vec::new();
    for recipe in recipes {
        let uses_leftovers = recipe.has_tag(LEFTOVERS_TAG);
        lines.extend(
            recipe
                .ingredients
                .iter()
                .map(String::as_str)
                .filter(|line| !(uses_leftovers && is_left_from(line, &cooked_earlier))),
        );
        if !uses_leftovers {
            cooked_earlier.extend(recipe.ingredients.iter().filter_map(|line| meat_key(line)));
        }
    }
    lines
}

/// The key of a line that is meat or fish.
fn meat_key(line: &str) -> Option<String> {
    let key = item_key(&parse_ingredient(line).item);
    (aisle_of(&key) == Aisle::MeatAndSeafood).then_some(key)
}

/// True when `line` is a cooked or leftover meat that is one of the
/// `earlier` meats: "2 cups diced cooked ham" after a "bone-in spiral ham".
fn is_left_from(line: &str, earlier: &[String]) -> bool {
    let Some(key) = meat_key(line) else {
        return false;
    };
    let is_cooked = |word: &&str| matches!(*word, "cooked" | "leftover");
    // The meat's own name is the word that puts it in the meat aisle.
    key.split_whitespace().any(|word| is_cooked(&word))
        && key
            .split_whitespace()
            .filter(|word| aisle_of(word) == Aisle::MeatAndSeafood)
            .any(|meat| {
                earlier
                    .iter()
                    .any(|had| had.split_whitespace().any(|w| w == meat))
            })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(tags: &[&str], ingredients: &[&str]) -> Recipe {
        let mut recipe = Recipe::new("day-1".to_string(), "Dinner".to_string());
        recipe.tags = tags.iter().map(ToString::to_string).collect();
        recipe.ingredients = ingredients.iter().map(ToString::to_string).collect();
        recipe
    }

    #[test]
    fn test_only_plain_water_is_tap_water() {
        for item in ["water", "warm water", "ice water", "ice cold water"] {
            assert!(is_tap_water(item), "{item}");
        }
        for item in [
            "coconut water",
            "sparkling water",
            "red wine or water",
            "water chestnuts",
            "rosewater",
            "milk",
        ] {
            assert!(!is_tap_water(item), "{item}");
        }
    }

    #[test]
    fn test_mixing_water_is_dropped_from_the_name() {
        assert_eq!(
            without_mixing_water("cornstarch mixed with 1/3 cup water"),
            "cornstarch"
        );
        for item in ["flour mixed with 1 cup milk", "mixed greens", "water"] {
            assert_eq!(without_mixing_water(item), item);
        }
    }

    #[test]
    fn test_leftovers_of_an_earlier_dinner_are_not_bought() {
        let week = [
            recipe(&[], &["1 fully cooked bone-in spiral ham (8 to 10 lb)"]),
            recipe(
                &["leftovers"],
                &[
                    "1 leftover ham bone (optional)",
                    "2 cups diced cooked ham",
                    "2 carrots, diced",
                ],
            ),
        ];
        assert_eq!(
            lines_to_buy(&week),
            [
                "1 fully cooked bone-in spiral ham (8 to 10 lb)",
                "2 carrots, diced"
            ]
        );
    }

    #[test]
    fn test_cooked_meat_nobody_cooked_earlier_is_bought() {
        let turkey_soup = recipe(
            &["leftovers"],
            &["3 cups chopped cooked turkey", "7 cups turkey broth"],
        );
        let roast = recipe(&[], &["1 bone-in turkey breast (6 to 7 lb), thawed"]);
        let chicken = recipe(&[], &["2 lb chicken thighs", "1 cup turkey broth"]);

        // No turkey that week, only its broth.
        let week = [chicken.clone(), turkey_soup.clone()];
        assert!(lines_to_buy(&week).contains(&"3 cups chopped cooked turkey"));
        // The roast comes after the soup.
        let week = [turkey_soup, roast];
        assert!(lines_to_buy(&week).contains(&"3 cups chopped cooked turkey"));
        // Not a leftovers recipe: a rotisserie chicken, say.
        let pie = recipe(&[], &["3 cups shredded cooked chicken"]);
        assert!(lines_to_buy(&[chicken, pie]).contains(&"3 cups shredded cooked chicken"));
    }

    #[test]
    fn test_one_leftovers_dinner_does_not_supply_the_next() {
        let soup = recipe(&["leftovers"], &["3 cups chopped cooked turkey"]);
        assert_eq!(lines_to_buy(&[soup.clone(), soup]).len(), 2);
    }
}
