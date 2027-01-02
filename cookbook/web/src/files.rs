//! The Markdown files the app fetches and agents read (WEB-203): one per
//! recipe and plan, and every written recipe together for the book. Release
//! writes them next to the pages (`site.rs`); `mise run dev` writes them
//! into `public/`.

use std::fmt::Write as _;
use std::path::Path;
use std::{fs, io};

use cookbook_core::calendar::{PLAN_WEEKS, WEEKDAYS};
use cookbook_core::plan_sheet::PlanSheet;
use cookbook_core::{RecipeReader, RecipeStatus};
use cookbook_data_md::embedded::{EmbeddedRecipeStore, recipe_files};

use crate::content::{BOOK_PATH, plan_path, recipe_path};
use crate::schedule::{get_week_plan_days, get_week_shopping_list, get_week_staples};

/// A week's plan: its dinners, its staples and its shopping list.
fn plan(week: u32) -> String {
    let mut out = format!("# Meal Plan for Week {week}\n\n");
    if let Some(theme) = crate::schedule::get_week_plan(week)
        .as_ref()
        .and_then(cookbook_core::Plan::curated_theme)
    {
        let _ = writeln!(out, "Theme: {theme}\n");
    }
    out.push_str("## Recipes This Week\n\n");
    for (weekday, dinner) in WEEKDAYS.iter().zip(get_week_plan_days(week, None)) {
        let note = if dinner.placeholder {
            " (not a real recipe yet)"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "- {weekday}: [{}]({}){note}",
            dinner.title,
            recipe_path(dinner.day)
        );
    }
    let sheet = PlanSheet::new(&get_week_staples(week), &get_week_shopping_list(week));
    out.push('\n');
    out.push_str(&sheet.to_markdown());
    out
}

/// Every recipe that is written, in day order, one file after another.
fn book() -> String {
    let store = EmbeddedRecipeStore::global();
    let written = |day: u32| {
        store
            .get_by_id(&format!("day-{day}"))
            .is_ok_and(|recipe| recipe.status != RecipeStatus::Placeholder)
    };
    let mut files = recipe_files();
    files.retain(|(day, _)| written(*day));
    files.sort_by_key(|(day, _)| *day);
    let files: Vec<&str> = files.iter().map(|(_, file)| file.trim_end()).collect();
    format!("{}\n", files.join("\n\n"))
}

/// Every file, as its address and its text.
pub fn all() -> Vec<(String, String)> {
    let recipes = recipe_files()
        .into_iter()
        .map(|(day, file)| (recipe_path(day), file.to_string()));
    let plans = (1..=PLAN_WEEKS).map(|week| (plan_path(week), plan(week)));
    recipes
        .chain(plans)
        .chain([(BOOK_PATH.to_string(), book())])
        .collect()
}

/// The file at `path`, as the site would answer.
pub fn at(path: &str) -> Option<String> {
    let number = |folder: &str| -> Option<u32> {
        let name = path.strip_prefix(folder)?.strip_suffix(".md")?;
        name.parse().ok()
    };
    if path == BOOK_PATH {
        return Some(book());
    }
    if let Some(day) = number("/recipe/") {
        let file = recipe_files().into_iter().find(|(d, _)| *d == day);
        return file.map(|(_, file)| file.to_string());
    }
    number("/plan/")
        .filter(|week| (1..=PLAN_WEEKS).contains(week))
        .map(plan)
}

/// Writes every file into `folder`, the top of the site.
pub fn write(folder: &Path) -> io::Result<()> {
    for (path, text) in all() {
        put(folder, &path, &text)?;
    }
    Ok(())
}

/// Writes `text` where the site serves `path` from, making its folder.
pub fn put(folder: &Path, path: &str, text: &str) -> io::Result<()> {
    let file = folder.join(path.trim_start_matches('/'));
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cookbook_core::shopping::staples_on_hand;

    #[test]
    fn there_is_a_file_for_each_recipe_each_plan_and_the_book() {
        let files = all();
        assert_eq!(files.len(), 365 + 53 + 1);
        for (path, text) in files {
            assert_eq!(at(&path), Some(text), "{path}");
        }
        assert_eq!(at("/recipe/366.md"), None);
        assert_eq!(at("/plan/0.md"), None);
        assert_eq!(at("/recipe/1"), None);
    }

    #[test]
    fn a_plan_names_its_dinners_and_says_what_to_buy() {
        for week in 1..=PLAN_WEEKS {
            let sheet = PlanSheet::parse(&plan(week)).unwrap();
            let list = get_week_shopping_list(week);
            assert_eq!(
                sheet.staples,
                staples_on_hand(&get_week_staples(week), &list.staples)
            );
            let lines: usize = sheet.aisles.iter().map(|(_, lines)| lines.len()).sum();
            assert_eq!(lines, list.items.len(), "week {week}");
        }
        let plan = plan(50);
        assert!(
            plan.contains("Theme: A warm week around the world"),
            "{plan}"
        );
        assert!(plan.contains("- Monday: ["), "{plan}");
        assert!(plan.contains("](/recipe/344.md)"), "{plan}");
    }

    #[test]
    fn the_book_file_holds_the_written_recipes_only() {
        let recipes = cookbook_data_md::recipes_in(&book());
        assert!(!recipes.is_empty());
        assert!(
            recipes
                .iter()
                .all(|recipe| recipe.status != RecipeStatus::Placeholder)
        );
    }
}
