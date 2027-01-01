use cookbook_core::{PlanReader, RecipeReader};
use cookbook_data_md::MarkdownRecipeStore;
use std::collections::BTreeMap;

/// Ratchet baseline for COOK-007 ("no two days share a recipe title").
///
/// Counts extra duplicate recipe entries beyond one per distinct normalized title
/// across all 365 files in `content/` (`total_recipes - distinct_titles`).
/// On 2026-12-03, `content/` has 79 extra duplicate entries (41 repeated titles
/// shared across 120 of 365 placeholder recipes; 286 distinct titles).
///
/// This baseline may only decrease. Lower it whenever replacing placeholder recipes
/// removes duplicate titles, until it reaches 0.
const DUPLICATE_TITLE_BASELINE: usize = 0;

struct DuplicateTitleReport {
    /// Extra recipe entries beyond one per distinct normalized title (`total - distinct`).
    extra_duplicates: usize,
    /// Total recipes whose normalized title is shared with at least one other recipe.
    recipes_sharing_title: usize,
    /// Repeated normalized titles sorted by occurrence count descending, then title ascending.
    repeated_titles: Vec<(String, usize)>,
}

/// Normalizes a recipe title for duplicate comparison: trims, collapses internal
/// whitespace runs to a single space, and lowercases.
fn normalize_title(title: &str) -> String {
    title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Counts duplicate recipe titles across an iterator of titles using normalized comparison.
fn count_duplicate_titles<'a>(titles: impl IntoIterator<Item = &'a str>) -> DuplicateTitleReport {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for title in titles {
        *counts.entry(normalize_title(title)).or_insert(0) += 1;
    }

    let mut extra_duplicates = 0;
    let mut recipes_sharing_title = 0;
    let mut repeated_titles = Vec::new();

    for (title, count) in counts {
        if count > 1 {
            extra_duplicates += count - 1;
            recipes_sharing_title += count;
            repeated_titles.push((title, count));
        }
    }

    repeated_titles.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    DuplicateTitleReport {
        extra_duplicates,
        recipes_sharing_title,
        repeated_titles,
    }
}

#[test]
fn test_load_example_recipes() {
    let content_dir = "../content";

    let store = MarkdownRecipeStore::new(content_dir).expect("Should load content directory");

    // Every recipe and plan file must load.
    assert!(
        store.load_errors().is_empty(),
        "Unexpected load errors: {:?}",
        store.load_errors()
    );

    // Test plan loading first to get UUID for day-1
    let plan_1 = store.get_by_week(1).expect("Should find plan for week 1");
    assert_eq!(plan_1.week, 1);
    assert_eq!(plan_1.recipe_uuids.len(), 7);

    // Get day-1 recipe via UUID from plan (day-1 is Monday, first item in week 1)
    let day_1_uuid = plan_1.recipe_uuids[0];
    let day_1 = RecipeReader::get_by_uuid(&store, &day_1_uuid).expect("Should find day-1 recipe");

    // After migration, IDs are UUIDs, not day-based
    assert!(
        !day_1.id.starts_with("day-"),
        "ID should be UUID, not day-based"
    );
    assert!(day_1.title.contains("Hoppin' John"));
    assert!(!day_1.ingredients.is_empty(), "Should have ingredients");
    assert!(!day_1.instructions.is_empty(), "Should have instructions");
    // Verify the recipe still has the day-1 tag
    assert!(
        day_1.tags.contains(&"day-1".to_string()),
        "Should have day-1 tag"
    );

    // Test get_all includes many recipes
    let all_recipes = RecipeReader::get_all(&store).expect("Should get all recipes");
    assert_eq!(all_recipes.len(), 365, "Should have one recipe per day");

    // Check that intro.md was not loaded as a recipe
    assert!(
        !RecipeReader::exists(&store, "intro"),
        "intro.md should not be loaded as recipe"
    );

    // Verify the UUIDs correspond to recipes for days 1-7
    for (i, uuid) in plan_1.recipe_uuids.iter().enumerate() {
        let recipe = RecipeReader::get_by_uuid(&store, uuid).expect("Recipe should exist");
        let expected_day = i + 1;
        // Find the day tag in the recipe
        let day_tag = format!("day-{}", expected_day);
        assert!(
            recipe.tags.contains(&day_tag),
            "Plan week 1 UUID at position {} should be for day {} (recipe has tags: {:?})",
            i,
            expected_day,
            recipe.tags
        );
    }

    // Test get_all plans
    let all_plans = PlanReader::get_all(&store).expect("Should get all plans");
    assert!(
        all_plans.len() >= 52,
        "Should have at least 52 plans, got {}",
        all_plans.len()
    );
}

#[test]
fn test_every_week_plan_parses_with_seven_recipes() {
    let content_dir = "../content";
    let store = MarkdownRecipeStore::new(content_dir).expect("Should load content directory");

    let mut weeks: Vec<u32> = std::fs::read_dir(content_dir)
        .expect("Should read content directory")
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.strip_prefix("week-")?
                .strip_suffix(".md")?
                .parse()
                .ok()
        })
        .collect();
    weeks.sort_unstable();

    // ISO 8601 years have 52 or 53 weeks, so every one of them needs a plan.
    assert_eq!(
        weeks,
        (1..=53).collect::<Vec<u32>>(),
        "One plan per ISO week"
    );

    for week in weeks {
        let plan = store
            .get_by_week(week)
            .unwrap_or_else(|e| panic!("week-{week}.md should parse: {e}"));
        assert_eq!(plan.week, week);
        assert_eq!(plan.recipe_uuids.len(), 7, "week-{week}.md needs 7 recipes");
        for uuid in &plan.recipe_uuids {
            RecipeReader::get_by_uuid(&store, uuid)
                .unwrap_or_else(|e| panic!("week-{week}.md lists unknown recipe {uuid}: {e}"));
        }
    }
}

/// Every recipe file states its status, so progress toward the book is counted from what the
/// files say rather than from the parser's default (`docs/content-format.md`).
#[test]
fn test_every_recipe_file_states_a_known_status() {
    let mut missing = Vec::new();
    for entry in std::fs::read_dir("../content").expect("Should read content directory") {
        let path = entry.expect("Should read entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.ends_with(".md") || name.starts_with("week-") || name == "intro.md" {
            continue;
        }
        let content = std::fs::read_to_string(&path).expect("Should read recipe");
        match content.lines().find_map(|l| l.strip_prefix("Status:")) {
            Some(value) => {
                value
                    .parse::<cookbook_core::RecipeStatus>()
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
            }
            None => missing.push(name.to_string()),
        }
    }
    assert!(
        missing.is_empty(),
        "Recipes without a Status line: {missing:?}"
    );
}

/// The fewest weeks between two plans that share a recipe. Week 53 brings back
/// dishes from other weeks, and only from a different season.
const WEEKS_BETWEEN_REPEATS: usize = 12;

/// No dish is planned again within a season, across the new year too, in years
/// of 52 and of 53 weeks (COOK-007).
#[test]
fn test_no_recipe_is_planned_again_within_a_season() {
    let store = MarkdownRecipeStore::new("../content").expect("Should load content directory");
    for weeks_in_year in [52, 53] {
        let mut last_planned = BTreeMap::new();
        // Two years in a row, so the second new year follows the first.
        for (position, week) in (1..=weeks_in_year).chain(1..=52).enumerate() {
            let plan = store
                .get_by_week(week)
                .unwrap_or_else(|e| panic!("week-{week}.md should parse: {e}"));
            for uuid in plan.recipe_uuids {
                if let Some((before, earlier_week)) = last_planned.insert(uuid, (position, week)) {
                    assert!(
                        position - before >= WEEKS_BETWEEN_REPEATS,
                        "weeks {earlier_week} and {week} both plan recipe {uuid}"
                    );
                }
            }
        }
    }
}

/// Every weekly plan file names a theme and lists its staples (COOK-008).
#[test]
fn test_every_plan_file_has_a_theme() {
    let store = MarkdownRecipeStore::new("../content").expect("Should load content directory");
    for week in 1..=53 {
        let plan = store
            .get_by_week(week)
            .unwrap_or_else(|e| panic!("week-{week}.md should parse: {e}"));
        assert!(
            plan.theme.as_deref().is_some_and(|t| !t.trim().is_empty()),
            "week-{week}.md is missing a Theme line"
        );
        assert!(
            !plan.staples.is_empty(),
            "week-{week}.md is missing a ## Staples list"
        );
    }
}

/// Duplicate recipe titles in `content/` may only shrink toward zero (COOK-007).
#[test]
fn test_duplicate_recipe_titles_do_not_increase() -> Result<(), Box<dyn std::error::Error>> {
    let store = MarkdownRecipeStore::new("../content")?;
    let recipes = RecipeReader::get_all(&store)?;
    assert_eq!(recipes.len(), 365, "Should have one recipe per day");

    let report = count_duplicate_titles(recipes.iter().map(|r| r.title.as_str()));
    let top_duplicates: Vec<String> = report
        .repeated_titles
        .iter()
        .take(10)
        .map(|(title, count)| format!("'{title}' (x{count})"))
        .collect();

    assert!(
        report.extra_duplicates == DUPLICATE_TITLE_BASELINE,
        "Duplicate recipe titles increased from {DUPLICATE_TITLE_BASELINE} to {} \
         extra duplicate entries ({} recipes sharing {} repeated titles). \
         Give the new or edited recipe a unique title (COOK-007). Top duplicates: {}",
        report.extra_duplicates,
        report.recipes_sharing_title,
        report.repeated_titles.len(),
        top_duplicates.join(", "),
    );
    Ok(())
}

#[test]
fn test_count_duplicate_titles_all_unique_is_zero() {
    let report = count_duplicate_titles([
        "Sourdough Sandwich Loaf",
        "Lemon Herb Roast Chicken",
        "Black Bean Tacos",
    ]);

    assert_eq!(report.extra_duplicates, 0);
    assert_eq!(report.recipes_sharing_title, 0);
    assert_eq!(report.repeated_titles, Vec::<(String, usize)>::new());
}

#[test]
fn test_count_duplicate_titles_counts_extra_and_shared_accurately() {
    let report = count_duplicate_titles([
        "Crispy zucchini Bites",
        "Crispy zucchini Bites",
        "Crispy zucchini Bites",
        "Pasta Carbonara",
        "Pasta Carbonara",
        "Unique Soup",
    ]);

    assert_eq!(report.extra_duplicates, 3);
    assert_eq!(report.recipes_sharing_title, 5);
    assert_eq!(
        report.repeated_titles,
        vec![
            ("crispy zucchini bites".to_string(), 3),
            ("pasta carbonara".to_string(), 2),
        ]
    );
}

#[test]
fn test_count_duplicate_titles_normalizes_case_and_whitespace() {
    let report = count_duplicate_titles([
        "Crispy Zucchini Bites",
        "  crispy   zucchini\tbites  ",
        "CRISPY ZUCCHINI BITES",
        "Tomato Soup",
        "tomato   soup",
    ]);

    assert_eq!(report.extra_duplicates, 3);
    assert_eq!(report.recipes_sharing_title, 5);
    assert_eq!(
        report.repeated_titles,
        vec![
            ("crispy zucchini bites".to_string(), 3),
            ("tomato soup".to_string(), 2),
        ]
    );
}

/// Every real recipe's safety information agrees with its ingredients: no diet
/// tag an ingredient contradicts, a USDA safe temperature for raw meat, and no
/// food that a step serves but the ingredients leave out
/// (rules in `cookbook_core::safety` and "Safety checks" in
/// `docs/content-format.md`).
#[test]
fn test_every_recipe_passes_the_safety_checks() {
    let recipes =
        MarkdownRecipeStore::new("../content").and_then(|store| RecipeReader::get_all(&store));
    let Ok(mut recipes) = recipes else {
        panic!("Should read every recipe: {recipes:?}");
    };
    recipes.sort_by(|a, b| a.id.cmp(&b.id));
    let failures: Vec<String> = recipes
        .iter()
        .flat_map(|recipe| {
            cookbook_core::safety::problems(recipe)
                .into_iter()
                .map(move |problem| format!("{} ({}): {problem}", recipe.title, recipe.uuid))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} safety problems in content/:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// A recipe with a step that waits 4 hours or more, such as an overnight
/// marinade, says when to start, so nobody finds out at step 1
/// (`cookbook_core::start_ahead`).
#[test]
fn test_every_recipe_that_waits_says_when_to_start() {
    let recipes = recipes_by_day();
    let problems: Vec<String> = recipes
        .values()
        .filter_map(|recipe| {
            let problem = cookbook_core::start_ahead::problem(recipe)?;
            Some(format!("{}: {problem}", recipe.title))
        })
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let stated: Vec<u32> = recipes
        .iter()
        .filter(|(_, recipe)| recipe.start_ahead_minutes.is_some())
        .map(|(day, _)| *day)
        .collect();
    assert_eq!(stated, [154, 170, 174, 188, 208, 273]);
}

/// Every recipe in `content/`, by its `day-<n>` tag.
fn recipes_by_day() -> BTreeMap<u32, cookbook_core::Recipe> {
    let recipes =
        MarkdownRecipeStore::new("../content").and_then(|store| RecipeReader::get_all(&store));
    let Ok(recipes) = recipes else {
        panic!("Should read every recipe: {recipes:?}");
    };
    recipes
        .into_iter()
        .filter_map(|recipe| {
            let day = recipe
                .tags
                .iter()
                .find_map(|tag| tag.strip_prefix("day-")?.parse().ok())?;
            Some((day, recipe))
        })
        .collect()
}

/// The recipes whose pages once left out an allergen (2026-12-24 risk audit).
#[test]
fn test_safety_allergens_once_missed_are_listed() {
    let recipes = recipes_by_day();
    for (day, line) in [
        (162, "Contains: milk, wheat"),
        (200, "Contains: milk, shellfish, wheat"),
        (244, "Contains: milk, eggs, fish, shellfish, wheat"),
        (264, "Contains: milk, wheat"),
        (14, "Contains: milk"),
        (329, "Contains: eggs, wheat"),
        (361, "Contains: fish, shellfish, mollusks, wheat"),
    ] {
        assert_eq!(
            cookbook_core::safety::allergen_line(&recipes[&day]).as_deref(),
            Some(line),
            "day {day}: {}",
            recipes[&day].title
        );
    }
}

/// Bought products that often hold an allergen say to check the label
/// (2026-12-24 risk audit).
#[test]
fn test_safety_bought_products_say_to_check_the_label() {
    let recipes = recipes_by_day();
    for (day, line) in [
        (66, "Check the label for: shellfish (curry paste)"),
        (143, "Check the label for: milk (naan)"),
        (162, "Check the label for: tree nuts (mortadella)"),
        (
            219,
            "Check the label for: fish (kimchi), shellfish (kimchi)",
        ),
        (358, "Check the label for: eggs (tortellini)"),
    ] {
        assert_eq!(
            cookbook_core::safety::label_line(&recipes[&day]).as_deref(),
            Some(line),
            "day {day}: {}",
            recipes[&day].title
        );
    }
}

/// No ingredient hides an allergen inside a longer word, as "crabmeat" once
/// hid "crab": each word that holds an allergen's name is either on the word
/// list or a known look-alike.
#[test]
fn test_safety_no_ingredient_hides_an_allergen_in_a_longer_word() {
    use cookbook_core::safety::Food;
    const NAMES: [(&str, Food); 18] = [
        ("milk", Food::Milk),
        ("butter", Food::Milk),
        ("cheese", Food::Milk),
        ("cream", Food::Milk),
        ("egg", Food::Eggs),
        ("fish", Food::Fish),
        ("salmon", Food::Fish),
        ("crab", Food::Shellfish),
        ("shrimp", Food::Shellfish),
        ("lobster", Food::Shellfish),
        ("nut", Food::TreeNuts),
        ("almond", Food::TreeNuts),
        ("peanut", Food::Peanuts),
        ("wheat", Food::Wheat),
        ("bread", Food::Wheat),
        ("flour", Food::Wheat),
        ("soy", Food::Soy),
        ("sesame", Food::Sesame),
    ];
    const SIMILAR_WORDS: [&str; 9] = [
        "buttery",
        "butternut",
        "coconut",
        "doughnut",
        "eggplant",
        "nutmeg",
        "peanut",
        "creamy",
        "creamed",
    ];
    let mut hidden = Vec::new();
    for (day, recipe) in recipes_by_day() {
        for line in &recipe.ingredients {
            let lower = line.to_lowercase();
            for word in lower.split(|c: char| !c.is_alphanumeric()) {
                let singular = word.strip_suffix('s').unwrap_or(word);
                for (name, food) in NAMES {
                    if singular.contains(name)
                        && singular != name
                        && !SIMILAR_WORDS.contains(&singular)
                        && food.found_in(word).is_none()
                    {
                        hidden.push(format!("day {day}: \"{word}\" in \"{line}\""));
                    }
                }
            }
        }
    }
    assert!(
        hidden.is_empty(),
        "words that may hide an allergen; add each to the lists in core/src/safety/foods.rs \
         or to SIMILAR_WORDS:\n{}",
        hidden.join("\n")
    );
}

/// The Christmas ham's page gives the USDA's reheating temperatures and its
/// steps reach them.
#[test]
fn test_safety_holiday_ham_is_reheated_to_the_usda_temperature() {
    use cookbook_core::safety::temperatures_f;
    let recipes = recipes_by_day();
    let ham = &recipes[&362];
    let stated = ham.safe_temperature.as_deref().map(temperatures_f);
    assert_eq!(stated, Some(vec![140, 165]));
    let bakes: Vec<u32> = ham
        .instructions
        .get(1)
        .map(|s| temperatures_f(s))
        .unwrap_or_default();
    assert_eq!(bakes, vec![140, 165]);
}

/// Every recipe with a step that stops before the USDA calls the food safe
/// says so. A new day here is a new undercooked step: check it's meant.
#[test]
fn test_safety_undercooked_steps_are_named() {
    let named: Vec<u32> = recipes_by_day()
        .into_iter()
        .filter(|(_, recipe)| !cookbook_core::safety::undercooked_notes(recipe).is_empty())
        .map(|(day, _)| day)
        .collect();
    assert_eq!(
        named,
        [
            16, 48, 84, 99, 103, 108, 118, 120, 138, 152, 153, 158, 181, 188, 221, 242, 288, 365
        ]
    );
}

/// Everything from the meat and seafood aisle is raw meat the temperature check
/// knows, or cooked, cured, canned or shellfish, so a new cut can't slip past
/// it as bratwurst and London broil did.
#[test]
fn test_safety_every_meat_aisle_item_is_known() {
    use cookbook_core::safety::RawMeat;
    use cookbook_core::shopping::{Aisle, aisle_of, parse_ingredient};
    const NEEDS_NO_CHECK: [&str; 21] = [
        "shrimp",
        "clams",
        "mussels",
        "crabmeat",
        "cans",
        "cooked",
        "rotisserie",
        "roast turkey",
        "roast beef",
        "smoked",
        "bacon",
        "deli",
        "ham bone",
        "diced ham",
        "salami",
        "pepperoni",
        "prosciutto",
        "chorizo",
        "hot dogs",
        "mortadella",
        "pastrami",
    ];
    let unknown: Vec<String> = recipes_by_day()
        .into_iter()
        .flat_map(|(day, recipe)| {
            recipe
                .ingredients
                .into_iter()
                .filter(|line| {
                    aisle_of(&parse_ingredient(line).item) == Aisle::MeatAndSeafood
                        && RawMeat::ALL.iter().all(|m| m.found_in(line).is_none())
                        && !NEEDS_NO_CHECK
                            .iter()
                            .any(|word| line.to_lowercase().contains(word))
                })
                .map(move |line| format!("day {day}: {line}"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        unknown.is_empty(),
        "add each to core/src/safety/temperature.rs, or to NEEDS_NO_CHECK:\n{}",
        unknown.join("\n")
    );
}

/// The slow dishes keep their hours: these two once read as "3 min" and "2 min".
#[test]
fn test_cook_times_in_hours_are_read_in_full() {
    let store = MarkdownRecipeStore::new("../content").expect("Should load content directory");
    for (uuid, title, cook) in [
        (
            "d71018c0-fe73-4894-9c27-7e3c80f51809",
            "Classic Pot Roast",
            210,
        ),
        (
            "2710f294-b51d-4e30-8f78-2ee81b5308a0",
            "Beef and Barley Stew",
            120,
        ),
    ] {
        let uuid = uuid.parse().expect("Should be a UUID");
        let recipe = RecipeReader::get_by_uuid(&store, &uuid).expect("Should find recipe");
        assert!(recipe.title.contains(title), "{}", recipe.title);
        assert_eq!(recipe.cook_time_minutes, Some(cook), "{title}");
    }
}
