//! Writes the part of the cookbook the app carries with it: each recipe's
//! title and each week's seven days, enough for the calendar, the menus and
//! the page titles. The words of a recipe are files the app fetches
//! (`src/content.rs`). `src/index.rs` reads what this writes.

use std::fmt::Write as _;
use std::{env, error::Error, fs, path::Path};

use cookbook_core::{PlanReader, RecipeReader, RecipeStatus};
use cookbook_data_md::embedded::{EmbeddedPlanStore, EmbeddedRecipeStore, recipe_files};

fn main() -> Result<(), Box<dyn Error>> {
    // The content is compiled into this program, so cargo builds and runs it
    // again when a recipe changes.
    println!("cargo::rerun-if-changed=build.rs");

    let mut recipes = String::new();
    for (day, file) in recipe_files() {
        let recipe = cookbook_data_md::recipe_for_day(file, day)?;
        let written = u8::from(recipe.status != RecipeStatus::Placeholder);
        let ahead = recipe.start_ahead_minutes.unwrap_or_default();
        writeln!(recipes, "{day}\t{written}\t{ahead}\t{}", recipe.title)?;
    }

    let mut weeks = String::new();
    let store = EmbeddedRecipeStore::global();
    for week in 1..=53 {
        let plan = EmbeddedPlanStore::global().get_by_week(week)?;
        write!(
            weeks,
            "{week}\t{}",
            plan.curated_theme().unwrap_or_default()
        )?;
        for uuid in &plan.recipe_uuids {
            let id = store.get_by_uuid(uuid)?.id;
            write!(weeks, "\t{}", id.trim_start_matches("day-"))?;
        }
        weeks.push('\n');
    }

    let out = env::var("OUT_DIR")?;
    fs::write(Path::new(&out).join("recipes.tsv"), recipes)?;
    fs::write(Path::new(&out).join("weeks.tsv"), weeks)?;
    Ok(())
}
