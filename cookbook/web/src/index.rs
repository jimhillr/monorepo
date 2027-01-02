//! What the app knows before it fetches anything: every recipe's day and
//! title, and every week's seven days and theme. `build.rs` writes it from
//! the content, so the calendar, the menus and the page titles need no
//! download while the recipes themselves stay out of the app.

use std::sync::OnceLock;

use cookbook_core::{
    Plan, PlanError, PlanReader, PlanResult, Recipe, RecipeError, RecipeReader, RecipeResult,
    RecipeStatus,
};
use uuid::Uuid;

/// The recipes and plans by name. A [`Recipe`] from here has its ID, title,
/// status and start-ahead time, and nothing to cook from.
pub struct Index {
    recipes: Vec<Recipe>,
    plans: Vec<Plan>,
}

/// The ID that ties a plan to recipe `day` inside the index. The content's
/// own UUIDs would be 13 KB that don't compress.
fn uuid(day: u32) -> Uuid {
    Uuid::from_u128(day.into())
}

fn recipe(line: &str) -> Option<Recipe> {
    let mut parts = line.splitn(4, '\t');
    let day: u32 = parts.next()?.parse().ok()?;
    let written = parts.next()? == "1";
    let ahead: u32 = parts.next()?.parse().ok()?;
    let title = parts.next()?.to_string();
    let mut recipe = Recipe::new_with_uuid(format!("day-{day}"), uuid(day), title);
    recipe.start_ahead_minutes = (ahead > 0).then_some(ahead);
    if !written {
        recipe.status = RecipeStatus::Placeholder;
    }
    Some(recipe)
}

fn plan(line: &str) -> Option<Plan> {
    let mut parts = line.split('\t');
    let week = parts.next()?.parse().ok()?;
    let theme = parts.next()?;
    let days = parts.filter_map(|day| day.parse().ok()).map(uuid).collect();
    let mut plan = Plan::new(week, days).ok()?;
    plan.theme = (!theme.is_empty()).then(|| theme.to_string());
    Some(plan)
}

impl Index {
    /// The index, read once.
    pub fn global() -> &'static Self {
        static INDEX: OnceLock<Index> = OnceLock::new();
        INDEX.get_or_init(|| Self {
            recipes: include_str!(concat!(env!("OUT_DIR"), "/recipes.tsv"))
                .lines()
                .filter_map(recipe)
                .collect(),
            plans: include_str!(concat!(env!("OUT_DIR"), "/weeks.tsv"))
                .lines()
                .filter_map(plan)
                .collect(),
        })
    }

    /// What the index has of recipe `day`, or `None` when it isn't one of
    /// the days.
    pub fn recipe(&self, day: u32) -> Option<&Recipe> {
        let id = format!("day-{day}");
        self.recipes.iter().find(|recipe| recipe.id == id)
    }

    fn find(&self, is_it: impl Fn(&Recipe) -> bool) -> RecipeResult<Recipe> {
        let recipe = self.recipes.iter().find(|recipe| is_it(recipe));
        recipe
            .cloned()
            .ok_or_else(|| RecipeError::NotFound("no such recipe".to_string()))
    }
}

impl RecipeReader for Index {
    fn get_by_id(&self, id: &str) -> RecipeResult<Recipe> {
        self.find(|recipe| recipe.id == id)
    }

    fn get_by_uuid(&self, uuid: &Uuid) -> RecipeResult<Recipe> {
        self.find(|recipe| recipe.uuid == *uuid)
    }

    fn get_all(&self) -> RecipeResult<Vec<Recipe>> {
        Ok(self.recipes.clone())
    }

    fn exists(&self, id: &str) -> bool {
        self.recipes.iter().any(|recipe| recipe.id == id)
    }
}

impl PlanReader for Index {
    fn get_by_week(&self, week: u32) -> PlanResult<Plan> {
        let plan = self.plans.iter().find(|plan| plan.week == week);
        plan.cloned()
            .ok_or_else(|| PlanError::NotFound(format!("week {week}")))
    }

    fn get_all(&self) -> PlanResult<Vec<Plan>> {
        Ok(self.plans.clone())
    }

    fn exists(&self, week: u32) -> bool {
        self.plans.iter().any(|plan| plan.week == week)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cookbook_core::calendar::week_plan_days;
    use cookbook_data_md::embedded::{EmbeddedPlanStore, EmbeddedRecipeStore};

    /// Everything the calendar, the menus and the titles take from the index.
    #[test]
    fn the_index_says_what_the_content_says() {
        let index = Index::global();
        let (recipes, plans) = (EmbeddedRecipeStore::global(), EmbeddedPlanStore::global());
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        for week in 1..=53 {
            assert_eq!(
                week_plan_days(index, index, week, today),
                week_plan_days(plans, recipes, week, today),
                "week {week}"
            );
            let theme = |plan: PlanResult<Plan>| {
                let plan = plan.unwrap();
                plan.curated_theme().map(str::to_string)
            };
            assert_eq!(
                theme(index.get_by_week(week)),
                theme(plans.get_by_week(week))
            );
        }
        for day in 1..=365 {
            let recipe = recipes.get_by_id(&format!("day-{day}")).unwrap();
            let indexed = index.recipe(day).unwrap();
            assert_eq!(indexed.title, recipe.title);
            let placeholder = |recipe: &Recipe| recipe.status == RecipeStatus::Placeholder;
            assert_eq!(placeholder(indexed), placeholder(&recipe), "day {day}");
        }
        assert_eq!(index.recipe(366), None);
        assert!(index.get_by_week(54).is_err());
    }
}
