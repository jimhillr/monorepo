//! Allergens that bought products usually or often hold without the
//! ingredient line saying so, such as shrimp in red curry paste.
//!
//! "Contains" stays certain; these are the "Check the label for" line. When
//! it's unsure whether a product often holds an allergen, list it here.

use super::foods::Food;
use super::terms::{first_term, normalize};
use super::{ALLERGENS, allergens};
use crate::Recipe;

/// Products, and the allergens to look for on their labels.
const PRODUCTS: &[(&[&str], &[Food])] = &[
    (&["curry paste"], &[Food::Fish, Food::Shellfish]),
    (&["kimchi"], &[Food::Fish, Food::Shellfish]),
    (&["cocktail sauce"], &[Food::Fish]),
    (&["tortellini", "ravioli"], &[Food::Milk, Food::Eggs]),
    (
        &[
            "wonton wrapper",
            "dumpling wrapper",
            "gnocchi",
            "pappardelle",
            "tagliatelle",
            "fettuccine",
        ],
        &[Food::Eggs],
    ),
    (&["coleslaw"], &[Food::Milk, Food::Eggs]),
    (
        &[
            "brioche",
            "brioche bun",
            "hamburger bun",
            "brat bun",
            "hot dog bun",
            "sandwich bun",
            "hoagie roll",
            "sandwich roll",
        ],
        &[Food::Milk, Food::Eggs, Food::Sesame],
    ),
    (&["biscuit", "cornbread"], &[Food::Milk, Food::Eggs]),
    (
        &[
            "naan",
            "pie crust",
            "puff pastry",
            "pesto",
            "sandwich bread",
        ],
        &[Food::Milk],
    ),
    (&["breadcrumb", "panko"], &[Food::Milk, Food::Sesame]),
    (&["dark chocolate"], &[Food::Milk, Food::Soy]),
    (&["mortadella"], &[Food::TreeNuts]),
    (&["worcestershire", "oyster sauce"], &[Food::Soy]),
    (&["hoisin"], &[Food::Sesame]),
    (
        &["taco seasoning", "enchilada sauce", "bouillon"],
        &[Food::Wheat],
    ),
];

/// The "Check the label for: fish, shellfish (red curry paste)" line: the
/// major allergens that `recipe`'s bought products often hold and its
/// "Contains" line doesn't already name. `None` when there are none.
#[must_use]
pub fn label_line(recipe: &Recipe) -> Option<String> {
    let certain = allergens(recipe);
    let parts: Vec<String> = ALLERGENS
        .into_iter()
        .filter(|food| !certain.contains(food))
        .filter_map(|food| {
            let products = products_with(recipe, food);
            let name = food.allergen_name()?;
            (!products.is_empty()).then(|| format!("{name} ({})", products.join(", ")))
        })
        .collect();
    (!parts.is_empty()).then(|| format!("Check the label for: {}", parts.join(", ")))
}

/// The products in `recipe` whose labels to check for `food`.
fn products_with(recipe: &Recipe, food: Food) -> Vec<&'static str> {
    let mut found = Vec::new();
    for line in &recipe.ingredients {
        let text = normalize(line, &["coleslaw mix"], food.free_from());
        for (names, _) in PRODUCTS.iter().filter(|(_, foods)| foods.contains(&food)) {
            if let Some(name) = first_term(&text, names)
                && !found.contains(&shown(name))
            {
                found.push(shown(name));
            }
        }
    }
    found
}

/// A product's name as a reader sees it.
fn shown(product: &'static str) -> &'static str {
    match product {
        "worcestershire" => "Worcestershire sauce",
        _ => product,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(ingredients: &[&str]) -> Option<String> {
        let mut recipe = Recipe::new("r".to_string(), "R".to_string());
        recipe.ingredients = ingredients.iter().map(|i| (*i).to_string()).collect();
        label_line(&recipe)
    }

    #[test]
    fn names_what_a_bought_product_often_holds() {
        assert_eq!(
            line(&["3 tablespoons red curry paste"]).as_deref(),
            Some("Check the label for: fish (curry paste), shellfish (curry paste)")
        );
        assert_eq!(
            line(&["1 tablespoon Worcestershire sauce"]).as_deref(),
            Some("Check the label for: soy (Worcestershire sauce)")
        );
        assert_eq!(line(&["1 lb kale"]), None);
    }

    #[test]
    fn leaves_out_what_contains_already_names() {
        assert_eq!(
            line(&[
                "1 lb potato gnocchi",
                "2 eggs",
                "1/4 cup basil pesto",
                "1 cup milk"
            ]),
            None
        );
    }

    #[test]
    fn believes_a_product_made_without_it() {
        assert_eq!(line(&["1/2 cup dairy-free basil pesto"]), None);
        assert_eq!(line(&["1 bag coleslaw mix"]), None);
        assert!(line(&["1 lb deli coleslaw"]).is_some());
    }
}
