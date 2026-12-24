//! Steps that stop cooking raw meat, fish or eggs before the USDA calls them
//! safe, and the sentences that say so beside the safe temperature.
//!
//! A medium-rare steak or a runny yolk is a choice a cook can make, so the
//! note says it is one. Poultry, pork and ground meat have no such choice, so the note
//! says to keep cooking.

use super::{Food, RawMeat, raw_meat, safe_minimum_f, temperatures_f};
use crate::Recipe;

/// Water for yeast and warm milk are cooler than this, and the rarest meat a
/// recipe serves is hotter, so a step's lower temperatures aren't a doneness.
const COOLEST_DONENESS_F: u32 = 115;

/// A step that stops cooking below the USDA's safe temperature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BelowUsda {
    /// The step's number as the page shows it, from 1.
    pub step: usize,
    /// The temperature the step stops at in °F, or `None` when it only says
    /// "medium-rare" or "rare".
    pub stops_at_f: Option<u32>,
    /// The USDA's safe minimum for the recipe's meat or fish, in °F.
    pub usda_f: u32,
    /// The doneness the step names, "medium-rare" or "rare", if it does.
    pub doneness: Option<&'static str>,
    /// Whether every raw meat in the recipe is a whole cut of beef, lamb or
    /// veal, or fish, which people choose to eat less cooked.
    pub is_choice: bool,
}

/// The first step of `recipe` that stops below the USDA's safe temperature,
/// unless the recipe says that resting brings the meat up to it.
#[must_use]
pub fn below_usda(recipe: &Recipe) -> Option<BelowUsda> {
    let usda_f = safe_minimum_f(recipe)?;
    let meats = raw_meat(recipe);
    if recipe
        .instructions
        .iter()
        .any(|step| rests_up_to(step, usda_f))
    {
        return None;
    }
    let is_choice = meats
        .iter()
        .all(|meat| matches!(meat, RawMeat::WholeCuts | RawMeat::Fish));
    recipe
        .instructions
        .iter()
        .enumerate()
        .find_map(|(i, step)| {
            let temperatures = temperatures_f(step);
            // In a recipe with chicken and pork, 145°F is the pork's own minimum.
            let stops_at_f = temperatures
                .iter()
                .copied()
                .filter(|t| (COOLEST_DONENESS_F + 1..usda_f).contains(t))
                .filter(|t| meats.iter().all(|meat| meat.minimum_f() != *t))
                .min();
            let doneness = named_doneness(step);
            (stops_at_f.is_some() || (doneness.is_some() && temperatures.is_empty())).then_some(
                BelowUsda {
                    step: i + 1,
                    stops_at_f,
                    usda_f,
                    doneness,
                    is_choice,
                },
            )
        })
}

/// The first step of `recipe` that leaves its eggs soft, from 1.
#[must_use]
pub fn soft_eggs(recipe: &Recipe) -> Option<usize> {
    let has_eggs = |line: &String| Food::Eggs.found_in(line).is_some();
    if !recipe.ingredients.iter().any(has_eggs) {
        return None;
    }
    recipe
        .instructions
        .iter()
        .position(|step| {
            let step = step.to_lowercase();
            (step.contains("yolk") || step.contains("egg"))
                && ["runny", "still soft"].iter().any(|w| step.contains(w))
        })
        .map(|i| i + 1)
}

/// What the page and the book tell a reader about steps that stop before the
/// USDA calls the food safe: [`below_usda`], then [`soft_eggs`]. Empty when
/// every step gets there.
#[must_use]
pub fn undercooked_notes(recipe: &Recipe) -> Vec<String> {
    below_usda_note(recipe)
        .into_iter()
        .chain(soft_eggs(recipe).map(|step| {
            format!(
                "Step {step} leaves the eggs soft. That is a choice: the USDA says to cook eggs \
                 until the yolks and whites are firm. Do that, or use pasteurized eggs, for \
                 {AT_HIGHER_RISK}."
            )
        }))
        .collect()
}

/// Whom undercooked food can make seriously ill.
const AT_HIGHER_RISK: &str = "anyone who is pregnant, under 5, 65 or older, or has a weakened \
                              immune system";

/// What a reader is told about [`below_usda`].
fn below_usda_note(recipe: &Recipe) -> Option<String> {
    let BelowUsda {
        step,
        stops_at_f,
        usda_f,
        doneness,
        is_choice,
    } = below_usda(recipe)?;
    let stops = match (stops_at_f, doneness) {
        (Some(f), Some(doneness)) => format!("Step {step} stops at {f}°F, for {doneness}"),
        (Some(f), None) => format!("Step {step} stops at {f}°F"),
        (None, doneness) => format!("Step {step} cooks to {}", doneness.unwrap_or("rare")),
    };
    Some(if is_choice {
        format!(
            "{stops}. That is a choice, below the USDA safe temperature. Cook to {usda_f}°F to be \
             safe, above all for {AT_HIGHER_RISK}."
        )
    } else {
        format!("{stops}, below the USDA safe temperature. Keep cooking until it reads {usda_f}°F.")
    })
}

/// Whether `step` says resting takes the meat to `usda_f`, such as "it will
/// climb to 165°F".
fn rests_up_to(step: &str, usda_f: u32) -> bool {
    let step_lower = step.to_lowercase();
    ["rise to", "climb to"]
        .iter()
        .any(|words| step_lower.contains(words))
        && temperatures_f(step).iter().any(|t| *t >= usda_f)
}

/// The doneness `step` cooks to, when it is one below the USDA's.
fn named_doneness(step: &str) -> Option<&'static str> {
    let step = step.to_lowercase();
    [
        ("medium-rare", "medium-rare"),
        ("medium rare", "medium-rare"),
        ("for rare", "rare"),
    ]
    .into_iter()
    .find_map(|(words, name)| step.contains(words).then_some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(ingredient: &str, steps: &[&str]) -> Recipe {
        let mut recipe = Recipe::new("r".to_string(), "R".to_string());
        recipe.ingredients = vec![ingredient.to_string()];
        recipe.instructions = steps.iter().map(|s| (*s).to_string()).collect();
        recipe
    }

    #[test]
    fn says_medium_rare_is_a_choice_below_the_usda_temperature() {
        let steak = recipe(
            "2 ribeye steaks",
            &["Season.", "Sear until they read 125°F for medium-rare."],
        );
        assert_eq!(
            below_usda_note(&steak).as_deref(),
            Some(
                "Step 2 stops at 125°F, for medium-rare. That is a choice, below the USDA safe \
                 temperature. Cook to 145°F to be safe, above all for anyone who is pregnant, \
                 under 5, 65 or older, or has a weakened immune system."
            )
        );
        let salmon = recipe("4 salmon fillets", &["Roast to 135°F to 145°F."]);
        assert!(
            below_usda_note(&salmon)
                .is_some_and(|n| n.starts_with("Step 1 stops at 135°F. That is a choice"))
        );
        let no_number = recipe(
            "1 lb flank steak",
            &["Sear 4 minutes a side for medium-rare."],
        );
        assert!(
            below_usda_note(&no_number)
                .is_some_and(|n| n.starts_with("Step 1 cooks to medium-rare. That is a choice"))
        );
    }

    #[test]
    fn says_rare_tuna_and_soft_eggs_are_choices() {
        let tuna = recipe(
            "4 tuna steaks",
            &["Grill 2 minutes a side for rare, or 3 for medium."],
        );
        assert!(
            below_usda_note(&tuna)
                .is_some_and(|n| n.starts_with("Step 1 cooks to rare. That is a choice"))
        );
        let eggs = recipe(
            "6 large eggs",
            &["Simmer.", "Cook until the yolks are still runny."],
        );
        assert_eq!(
            undercooked_notes(&eggs),
            vec![
                "Step 2 leaves the eggs soft. That is a choice: the USDA says to cook eggs until \
                 the yolks and whites are firm. Do that, or use pasteurized eggs, for anyone who \
                 is pregnant, under 5, 65 or older, or has a weakened immune system."
            ]
        );
        let noodles = recipe("8 oz egg noodles", &["Boil until tender."]);
        assert!(undercooked_notes(&noodles).is_empty());
    }

    #[test]
    fn never_calls_undercooked_poultry_a_choice() {
        let burgers = recipe("1 lb ground turkey", &["Grill until they read 160°F."]);
        assert_eq!(
            below_usda_note(&burgers).as_deref(),
            Some(
                "Step 1 stops at 160°F, below the USDA safe temperature. Keep cooking until it \
                 reads 165°F."
            )
        );
    }

    #[test]
    fn says_nothing_when_the_meat_gets_there() {
        for (ingredient, steps) in [
            ("2 lb chicken thighs", vec!["Bake at 400°F to 165°F."]),
            (
                "1 turkey breast",
                vec!["Roast to 160°F.", "Rest (it will climb to 165°F)."],
            ),
            (
                "4 pork chops",
                vec!["Grill to 140°F; they will rise to 145°F."],
            ),
            ("1 lb beef chuck", vec!["Proof the yeast in 110°F water."]),
            ("1 cup rice", vec!["Warm to 120°F."]),
        ] {
            assert_eq!(
                below_usda(&recipe(ingredient, &steps)),
                None,
                "{ingredient}"
            );
        }
        let mut both = recipe("1 lb chicken thighs", &["Cook the pork to 145°F."]);
        both.ingredients.push("4 pork chops".to_string());
        assert_eq!(below_usda(&both), None);
    }
}
