//! What the library page shows, worked out from the content: every recipe
//! with its status, every weekly plan with how far its week is toward the
//! book, and the counts toward the book. No Dioxus here, so `cargo test`
//! checks it natively.

use std::collections::HashMap;

use cookbook_core::{Plan, Recipe, RecipeStatus};
use uuid::Uuid;

/// The book has one recipe for each day of the year.
pub const BOOK_RECIPES: usize = 365;

/// One recipe as the library lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeRow {
    pub uuid: Uuid,
    /// The day of the year the recipe holds (its `day-<n>` tag), if any.
    pub day: Option<u32>,
    pub title: String,
    pub status: RecipeStatus,
    /// Who or where it came from, when the curators have said.
    pub source: Option<String>,
}

impl RecipeRow {
    fn of(recipe: &Recipe) -> Self {
        RecipeRow {
            uuid: recipe.uuid,
            day: day_of(recipe),
            title: recipe.title.clone(),
            status: recipe.status,
            source: recipe.source.clone(),
        }
    }
}

/// The day a recipe holds, from its `day-<n>` tag.
fn day_of(recipe: &Recipe) -> Option<u32> {
    recipe
        .tags
        .iter()
        .find_map(|tag| tag.strip_prefix("day-")?.parse().ok())
}

/// One weekly plan as the library lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekRow {
    pub week: u32,
    /// Monday to Sunday: each day's recipe title and status, or `None` when
    /// the plan points at a recipe that isn't in the content.
    pub days: Vec<Option<(String, RecipeStatus)>>,
}

impl WeekRow {
    /// How many of the week's recipes are book-ready.
    #[must_use]
    pub fn book_ready(&self) -> usize {
        self.days
            .iter()
            .flatten()
            .filter(|(_, status)| *status == RecipeStatus::BookReady)
            .count()
    }

    /// Every day of the week has a book-ready recipe.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.days.len() == 7 && self.book_ready() == 7
    }

    /// Days whose recipe the content doesn't have.
    #[must_use]
    pub fn missing(&self) -> usize {
        self.days.iter().filter(|day| day.is_none()).count()
    }
}

/// How many recipes have each status, and so how far the book has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BookProgress {
    counts: [usize; 4],
}

impl BookProgress {
    /// Counts `recipes` by status.
    #[must_use]
    pub fn of<'a>(statuses: impl IntoIterator<Item = &'a RecipeStatus>) -> Self {
        let mut progress = BookProgress::default();
        for status in statuses {
            progress.counts[index(*status)] += 1;
        }
        progress
    }

    /// How many recipes have `status`.
    #[must_use]
    pub fn count(&self, status: RecipeStatus) -> usize {
        self.counts[index(status)]
    }

    /// Every recipe counted.
    #[must_use]
    pub fn total(&self) -> usize {
        self.counts.iter().sum()
    }

    /// Book-ready recipes as a whole percentage of the book's 365, rounded
    /// down so the book never looks more done than it is.
    #[must_use]
    pub fn percent_book_ready(&self) -> usize {
        self.count(RecipeStatus::BookReady) * 100 / BOOK_RECIPES
    }
}

fn index(status: RecipeStatus) -> usize {
    match status {
        RecipeStatus::Placeholder => 0,
        RecipeStatus::Draft => 1,
        RecipeStatus::Tested => 2,
        RecipeStatus::BookReady => 3,
    }
}

/// The library: recipes in day order and plans in week order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Library {
    pub recipes: Vec<RecipeRow>,
    pub weeks: Vec<WeekRow>,
}

impl Library {
    /// Builds the library from the content's recipes and plans.
    #[must_use]
    pub fn new(recipes: &[Recipe], plans: &[Plan]) -> Self {
        let mut rows: Vec<RecipeRow> = recipes.iter().map(RecipeRow::of).collect();
        // Recipes without a day go last, then by title, so the order is stable.
        rows.sort_by(|a, b| {
            (a.day.is_none(), a.day, &a.title).cmp(&(b.day.is_none(), b.day, &b.title))
        });
        let by_uuid: HashMap<Uuid, &Recipe> = recipes.iter().map(|r| (r.uuid, r)).collect();
        let mut weeks: Vec<WeekRow> = plans
            .iter()
            .map(|plan| WeekRow {
                week: plan.week,
                days: plan
                    .recipe_uuids
                    .iter()
                    .map(|uuid| by_uuid.get(uuid).map(|r| (r.title.clone(), r.status)))
                    .collect(),
            })
            .collect();
        weeks.sort_by_key(|week| week.week);
        Library {
            recipes: rows,
            weeks,
        }
    }

    /// The counts toward the book.
    #[must_use]
    pub fn progress(&self) -> BookProgress {
        BookProgress::of(self.recipes.iter().map(|r| &r.status))
    }

    /// The recipes with `status`, or all of them for `None`.
    pub fn recipes_with(&self, status: Option<RecipeStatus>) -> impl Iterator<Item = &RecipeRow> {
        self.recipes
            .iter()
            .filter(move |row| status.is_none_or(|s| row.status == s))
    }

    /// Weeks whose seven recipes are all book-ready.
    #[must_use]
    pub fn complete_weeks(&self) -> usize {
        self.weeks.iter().filter(|w| w.is_complete()).count()
    }
}

/// How a status reads to a curator.
#[must_use]
pub fn status_label(status: RecipeStatus) -> &'static str {
    match status {
        RecipeStatus::Placeholder => "Placeholder",
        RecipeStatus::Draft => "Draft",
        RecipeStatus::Tested => "Tested",
        RecipeStatus::BookReady => "Book-ready",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(day: u32, title: &str, status: RecipeStatus) -> Recipe {
        let mut recipe = Recipe::new(format!("day-{day}"), title.to_string());
        recipe.tags = vec!["dinner".into(), format!("day-{day}")];
        recipe.status = status;
        recipe
    }

    fn week(number: u32, recipes: &[Recipe]) -> Plan {
        let uuids = (0..7)
            .map(|i| recipes.get(i).map_or_else(Uuid::new_v4, |r| r.uuid))
            .collect();
        Plan::new(number, uuids).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn recipes_are_listed_in_day_order_with_dayless_ones_last() {
        let mut dayless = Recipe::new("x".into(), "Aioli".into());
        dayless.tags.clear();
        let recipes = vec![
            recipe(3, "Chili", RecipeStatus::Draft),
            dayless,
            recipe(1, "Bread", RecipeStatus::Tested),
        ];
        let library = Library::new(&recipes, &[]);
        let titles: Vec<_> = library.recipes.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles, ["Bread", "Chili", "Aioli"]);
        assert_eq!(library.recipes[0].day, Some(1));
        assert_eq!(library.recipes[2].day, None);
    }

    #[test]
    fn progress_counts_each_status_and_rounds_the_percentage_down() {
        let progress = BookProgress::of(&[
            RecipeStatus::Placeholder,
            RecipeStatus::Placeholder,
            RecipeStatus::Tested,
            RecipeStatus::BookReady,
        ]);
        assert_eq!(progress.count(RecipeStatus::Placeholder), 2);
        assert_eq!(progress.count(RecipeStatus::Draft), 0);
        assert_eq!(progress.count(RecipeStatus::Tested), 1);
        assert_eq!(progress.count(RecipeStatus::BookReady), 1);
        assert_eq!(progress.total(), 4);
        // 1 of 365 is 0.27%: not yet 1%.
        assert_eq!(progress.percent_book_ready(), 0);
        let all = vec![RecipeStatus::BookReady; BOOK_RECIPES];
        assert_eq!(BookProgress::of(&all).percent_book_ready(), 100);
    }

    #[test]
    fn a_week_is_complete_only_when_all_seven_are_book_ready() {
        let ready: Vec<_> = (1..=7)
            .map(|d| recipe(d, "Ready", RecipeStatus::BookReady))
            .collect();
        let mut almost: Vec<_> = (8..=14)
            .map(|d| recipe(d, "Almost", RecipeStatus::BookReady))
            .collect();
        almost[6].status = RecipeStatus::Tested;
        let mut recipes = ready.clone();
        recipes.extend(almost.iter().cloned());
        let library = Library::new(&recipes, &[week(2, &almost), week(1, &ready)]);
        assert_eq!(library.weeks[0].week, 1, "weeks are in order");
        assert!(library.weeks[0].is_complete());
        assert!(!library.weeks[1].is_complete());
        assert_eq!(library.weeks[1].book_ready(), 6);
        assert_eq!(library.complete_weeks(), 1);
    }

    #[test]
    fn a_plan_pointing_at_a_missing_recipe_shows_the_gap() {
        let recipes = vec![recipe(1, "Bread", RecipeStatus::Draft)];
        let library = Library::new(&recipes, &[week(1, &recipes)]);
        let row = &library.weeks[0];
        assert_eq!(row.days[0], Some(("Bread".into(), RecipeStatus::Draft)));
        assert_eq!(row.missing(), 6);
        assert!(!row.is_complete());
    }

    #[test]
    fn filtering_by_status_keeps_only_that_status() {
        let recipes = vec![
            recipe(1, "Bread", RecipeStatus::Tested),
            recipe(2, "Soup", RecipeStatus::Placeholder),
        ];
        let library = Library::new(&recipes, &[]);
        let tested: Vec<_> = library
            .recipes_with(Some(RecipeStatus::Tested))
            .map(|r| r.title.as_str())
            .collect();
        assert_eq!(tested, ["Bread"]);
        assert_eq!(library.recipes_with(None).count(), 2);
    }

    #[test]
    fn the_real_content_loads_365_recipes_and_their_plans() {
        use cookbook_core::{PlanReader, RecipeReader};
        use cookbook_data_md::embedded::{EmbeddedPlanStore, EmbeddedRecipeStore};
        let recipes = EmbeddedRecipeStore::global()
            .get_all()
            .unwrap_or_else(|e| panic!("{e}"));
        let plans = EmbeddedPlanStore::global()
            .get_all()
            .unwrap_or_else(|e| panic!("{e}"));
        let library = Library::new(&recipes, &plans);
        assert_eq!(library.progress().total(), BOOK_RECIPES);
        assert!(!library.weeks.is_empty());
        assert!(
            library.weeks.iter().all(|w| w.missing() == 0),
            "every plan points at recipes the content has"
        );
    }
}
