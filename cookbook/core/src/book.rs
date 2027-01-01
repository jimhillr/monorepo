//! The printed book: a title page, the intro, one recipe a page in day order,
//! and an index of recipe titles.
//!
//! This module only decides what goes on which page. The web app's book viewer
//! (`web/src/components/book.rs`) draws the pages at the trim size below, and
//! the same pages print through the browser's print dialog, so the preview is
//! the printed book. Placeholder recipes are left out, so the book grows as
//! real recipes replace them.

use crate::{Recipe, RecipeStatus, duration, safety, start_ahead};

/// The trim width of a printed page in inches: a standard 7 x 10 inch trim
/// whose shape (0.7) is close to a medium tablet held upright, so one page
/// fills an 10 to 11 inch tablet screen without scrolling.
pub const PAGE_WIDTH_IN: f32 = 7.0;
/// The trim height of a printed page in inches.
pub const PAGE_HEIGHT_IN: f32 = 10.0;

/// Index lines (letter headings and entries) on one index page: two columns
/// of 36. The viewer's page-fit test catches a page that overflows anyway.
pub const INDEX_LINES_PER_PAGE: usize = 72;

/// A recipe on its page, with where the year's plan puts it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookRecipe<'a> {
    /// The recipe.
    pub recipe: &'a Recipe,
    /// The recipe's day of the year (1-365).
    pub day: u32,
    /// The ISO week whose plan holds the recipe, when one does.
    pub week: Option<u32>,
    /// The weekday the plan puts it on (0 is Monday), when a plan holds it.
    pub weekday: Option<usize>,
    /// The curated theme of that week, when it has one.
    pub theme: Option<&'a str>,
}

impl BookRecipe<'_> {
    /// The running head printed above the recipe, such as
    /// `Week 51 · Monday · Cozy weeknights`, or `Day 12` when no plan holds it.
    #[must_use]
    pub fn running_head(&self) -> String {
        let mut parts = Vec::new();
        match self.week {
            Some(week) => parts.push(format!("Week {week}")),
            None => parts.push(format!("Day {}", self.day)),
        }
        if let Some(name) = self.weekday.and_then(|day| WEEKDAYS.get(day)) {
            parts.push((*name).to_string());
        }
        if let Some(theme) = self.theme {
            parts.push(theme.to_string());
        }
        parts.join(" · ")
    }

    /// The times, servings and yield on one line, such as
    /// `Prep 15 min · Cook 30 min · Serves 4`. Empty when the recipe has none.
    #[must_use]
    pub fn facts(&self) -> String {
        let recipe = self.recipe;
        let mut parts = Vec::new();
        if let Some(prep) = recipe.prep_time_minutes {
            parts.push(format!("Prep {}", duration::short(prep)));
        }
        if let Some(cook) = recipe.cook_time_minutes {
            parts.push(format!("Cook {}", duration::short(cook)));
        }
        if recipe.start_ahead_minutes.is_some() {
            parts.push(start_ahead::night_before(None));
        }
        if let Some(servings) = recipe.servings {
            parts.push(format!("Serves {servings}"));
        }
        if let Some(yields) = recipe.yields.as_deref().map(str::trim)
            && !yields.is_empty()
        {
            parts.push(format!("Makes {yields}"));
        }
        parts.join(" · ")
    }

    /// The allergens, the labels to check, the safe temperature and a note for each step that stops
    /// before the USDA calls the food safe, on one line, such as
    /// `Contains: milk, wheat · Safe temperature: 165°F (74°C) for the chicken`.
    /// Empty when the recipe has neither.
    #[must_use]
    pub fn safety(&self) -> String {
        let recipe = self.recipe;
        let mut parts = Vec::new();
        parts.extend(safety::allergen_line(recipe));
        parts.extend(safety::label_line(recipe));
        if let Some(temperature) = recipe.safe_temperature.as_deref().map(str::trim)
            && !temperature.is_empty()
        {
            parts.push(format!("Safe temperature: {temperature}"));
        }
        parts.extend(safety::undercooked_notes(recipe));
        parts.join(" · ")
    }
}

const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// One line of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexLine {
    /// The letter that starts the titles below it.
    Letter(char),
    /// A recipe title and the page it is on.
    Entry {
        /// The recipe's title.
        title: String,
        /// The page number the recipe is on.
        page: usize,
    },
}

/// One page of the book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page<'a> {
    /// The title page.
    Title,
    /// The introduction.
    Intro,
    /// One recipe.
    Recipe(BookRecipe<'a>),
    /// A page of the index.
    Index(Vec<IndexLine>),
}

/// The whole book, page by page. Page numbers start at 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book<'a> {
    pages: Vec<Page<'a>>,
}

impl<'a> Book<'a> {
    /// Lays out the book from the year's recipes: the title page, the intro,
    /// every recipe that isn't a placeholder in day order, then the index.
    #[must_use]
    pub fn new(mut recipes: Vec<BookRecipe<'a>>) -> Self {
        recipes.retain(|r| r.recipe.status != RecipeStatus::Placeholder);
        recipes.sort_by_key(|r| r.day);

        let mut pages = vec![Page::Title, Page::Intro];
        let first_recipe_page = pages.len() + 1;
        let entries: Vec<(String, usize)> = recipes
            .iter()
            .enumerate()
            .map(|(i, r)| (r.recipe.title.trim().to_string(), first_recipe_page + i))
            .collect();
        pages.extend(recipes.into_iter().map(Page::Recipe));
        pages.extend(index_pages(entries).into_iter().map(Page::Index));
        Self { pages }
    }

    /// Every page, in order.
    #[must_use]
    pub fn pages(&self) -> &[Page<'a>] {
        &self.pages
    }

    /// How many pages the book has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.pages.len()
    }

    /// Whether the book has no pages (never: it always has a title page).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }

    /// How many recipes are in the book.
    #[must_use]
    pub fn recipe_count(&self) -> usize {
        self.pages
            .iter()
            .filter(|page| matches!(page, Page::Recipe(_)))
            .count()
    }

    /// The page number of the first index page, if the book has an index.
    #[must_use]
    pub fn index_start(&self) -> Option<usize> {
        self.pages
            .iter()
            .position(|page| matches!(page, Page::Index(_)))
            .map(|i| i + 1)
    }

    /// The page number `page` brought into the book's range (1 to its length).
    #[must_use]
    pub fn clamp_page(&self, page: usize) -> usize {
        page.clamp(1, self.len().max(1))
    }
}

/// The index, alphabetical and case-insensitive, with a letter heading before
/// each new first letter, cut into pages of [`INDEX_LINES_PER_PAGE`]. A
/// heading never ends a page: it moves to the next page with its first entry.
fn index_pages(mut entries: Vec<(String, usize)>) -> Vec<Vec<IndexLine>> {
    entries.sort_by(|(a, pa), (b, pb)| {
        sort_key(a)
            .cmp(&sort_key(b))
            .then_with(|| a.cmp(b))
            .then(pa.cmp(pb))
    });

    let mut lines = Vec::new();
    let mut letter = None;
    for (title, page) in entries {
        let first = index_letter(&title);
        if letter != Some(first) {
            letter = Some(first);
            lines.push(IndexLine::Letter(first));
        }
        lines.push(IndexLine::Entry { title, page });
    }

    let mut pages: Vec<Vec<IndexLine>> = Vec::new();
    let mut current = Vec::new();
    for line in lines {
        let full = current.len() == INDEX_LINES_PER_PAGE;
        let heading_at_end =
            current.len() == INDEX_LINES_PER_PAGE - 1 && matches!(line, IndexLine::Letter(_));
        if full || heading_at_end {
            pages.push(std::mem::take(&mut current));
        }
        current.push(line);
    }
    if !current.is_empty() {
        pages.push(current);
    }
    pages
}

/// The key the index sorts by: lowercase letters and digits only.
fn sort_key(title: &str) -> String {
    title
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The heading letter a title files under: its first letter, uppercase, or
/// `#` for a title that starts with a digit or symbol.
fn index_letter(title: &str) -> char {
    match title.chars().find(|c| c.is_alphanumeric()) {
        Some(c) if c.is_alphabetic() => c.to_uppercase().next().unwrap_or(c),
        _ => '#',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(title: &str, status: RecipeStatus) -> Recipe {
        let mut recipe = Recipe::new(title.to_lowercase(), title.to_string());
        recipe.status = status;
        recipe
    }

    fn at_day(recipe: &Recipe, day: u32) -> BookRecipe<'_> {
        BookRecipe {
            recipe,
            day,
            week: None,
            weekday: None,
            theme: None,
        }
    }

    #[test]
    fn book_is_title_intro_recipes_in_day_order_then_index() {
        let late = recipe("Zucchini Fritters", RecipeStatus::Draft);
        let early = recipe("Apple Crisp", RecipeStatus::Tested);
        let book = Book::new(vec![at_day(&late, 200), at_day(&early, 3)]);

        assert_eq!(book.len(), 5);
        assert_eq!(book.pages()[0], Page::Title);
        assert_eq!(book.pages()[1], Page::Intro);
        assert!(matches!(&book.pages()[2], Page::Recipe(r) if r.day == 3));
        assert!(matches!(&book.pages()[3], Page::Recipe(r) if r.day == 200));
        assert_eq!(book.recipe_count(), 2);
        assert_eq!(book.index_start(), Some(5));
        assert_eq!(
            book.pages()[4],
            Page::Index(vec![
                IndexLine::Letter('A'),
                IndexLine::Entry {
                    title: "Apple Crisp".into(),
                    page: 3
                },
                IndexLine::Letter('Z'),
                IndexLine::Entry {
                    title: "Zucchini Fritters".into(),
                    page: 4
                },
            ])
        );
    }

    #[test]
    fn placeholders_are_left_out() {
        let filler = recipe("Placeholder Stew", RecipeStatus::Placeholder);
        let real = recipe("Real Stew", RecipeStatus::Draft);
        let book = Book::new(vec![at_day(&filler, 1), at_day(&real, 2)]);
        assert_eq!(book.recipe_count(), 1);
        assert!(!format!("{book:?}").contains("Placeholder Stew"));
    }

    #[test]
    fn a_book_with_no_recipes_has_title_and_intro_only() {
        let book = Book::new(Vec::new());
        assert_eq!(book.pages(), &[Page::Title, Page::Intro]);
        assert_eq!(book.index_start(), None);
        assert_eq!(book.clamp_page(0), 1);
        assert_eq!(book.clamp_page(9), 2);
    }

    #[test]
    fn index_sorts_case_insensitively_and_files_digits_under_hash() {
        let pages = index_pages(vec![
            ("banana bread".into(), 4),
            ("Apple Crisp".into(), 5),
            ("5-Minute Salsa".into(), 3),
            ("Bacon Hash".into(), 6),
        ]);
        let titles: Vec<_> = pages[0]
            .iter()
            .map(|line| match line {
                IndexLine::Letter(c) => c.to_string(),
                IndexLine::Entry { title, .. } => title.clone(),
            })
            .collect();
        assert_eq!(
            titles,
            [
                "#",
                "5-Minute Salsa",
                "A",
                "Apple Crisp",
                "B",
                "Bacon Hash",
                "banana bread"
            ]
        );
    }

    #[test]
    fn index_pages_hold_at_most_the_line_budget_and_never_end_on_a_heading() {
        let entries: Vec<(String, usize)> = (0..365)
            .map(|i| {
                let letter = char::from(b'A' + u8::try_from(i % 26).unwrap_or(0));
                (format!("{letter} recipe {i:03}"), i + 3)
            })
            .collect();
        let pages = index_pages(entries);
        let total: usize = pages.iter().map(Vec::len).sum();
        assert_eq!(total, 365 + 26);
        for page in &pages {
            assert!(page.len() <= INDEX_LINES_PER_PAGE);
            assert!(!matches!(page.last(), Some(IndexLine::Letter(_))));
        }
    }

    #[test]
    fn running_head_names_week_weekday_and_theme() {
        let soup = recipe("Soup", RecipeStatus::Draft);
        let mut page = at_day(&soup, 351);
        assert_eq!(page.running_head(), "Day 351");
        page.week = Some(51);
        page.weekday = Some(0);
        page.theme = Some("Cozy weeknights");
        assert_eq!(page.running_head(), "Week 51 · Monday · Cozy weeknights");
    }

    #[test]
    fn facts_join_times_servings_and_yield() {
        let mut loaf = recipe("Loaf", RecipeStatus::Draft);
        assert_eq!(at_day(&loaf, 1).facts(), "");
        loaf.prep_time_minutes = Some(15);
        loaf.cook_time_minutes = Some(210);
        loaf.servings = Some(12);
        loaf.yields = Some("one 9-inch loaf".into());
        assert_eq!(
            at_day(&loaf, 1).facts(),
            "Prep 15 min · Cook 3 h 30 min · Serves 12 · Makes one 9-inch loaf"
        );
        loaf.start_ahead_minutes = Some(480);
        assert!(
            at_day(&loaf, 1)
                .facts()
                .contains(" · Start the night before · Serves 12")
        );
    }

    #[test]
    fn safety_joins_allergens_and_safe_temperature() {
        let mut chicken = recipe("Chicken", RecipeStatus::Draft);
        assert_eq!(at_day(&chicken, 1).safety(), "");
        chicken.ingredients = vec![
            "2 lb chicken thighs".into(),
            "2 tbsp butter".into(),
            "1 lb gnocchi".into(),
        ];
        chicken.safe_temperature = Some("165°F (74°C) for the chicken".into());
        assert_eq!(
            at_day(&chicken, 1).safety(),
            "Contains: milk, wheat · Check the label for: eggs (gnocchi) · Safe temperature: 165°F (74°C) for the chicken"
        );
    }

    #[test]
    fn trim_is_close_to_a_tablet_held_upright() {
        // A 10.9 inch tablet's portrait viewport is 820 x 1180 (0.69).
        let ratio = PAGE_WIDTH_IN / PAGE_HEIGHT_IN;
        assert!((ratio - 820.0 / 1180.0).abs() < 0.02);
    }
}
