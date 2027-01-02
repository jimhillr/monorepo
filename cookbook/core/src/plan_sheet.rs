//! What a week's plan needs from the kitchen and the shop, as Markdown.
//!
//! The site serves this as `/plan/48.md`: agents read it, and the plan page
//! fetches it instead of the seven recipes it is worked out from. So one
//! module writes it ([`PlanSheet::to_markdown`]) and reads it back
//! ([`PlanSheet::parse`]).

use crate::shopping::{ShoppingList, staples_on_hand};

const STAPLES: &str = "## Kitchen Staples";
const SHOPPING: &str = "## Shopping List";

/// A week's staples and its shopping list, in words.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanSheet {
    /// What the week assumes is on hand.
    pub staples: Vec<String>,
    /// What to buy, by aisle, in the order of a walk through the shop.
    pub aisles: Vec<(String, Vec<String>)>,
}

impl PlanSheet {
    /// The sheet for a week whose plan assumes `plan_staples` and whose
    /// recipes add up to `list`. The staples are one list: the amounts the
    /// recipes use, then anything else the plan assumes.
    #[must_use]
    pub fn new(plan_staples: &[String], list: &ShoppingList) -> Self {
        Self {
            staples: staples_on_hand(plan_staples, &list.staples),
            aisles: list
                .by_aisle()
                .into_iter()
                .map(|(aisle, lines)| {
                    let lines = lines.iter().map(ToString::to_string).collect();
                    (aisle.to_string(), lines)
                })
                .collect(),
        }
    }

    /// The two sections, staples first.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let bullets = |lines: &[String]| -> String {
            lines.iter().map(|line| format!("- {line}\n")).collect()
        };
        let mut out = format!("{STAPLES}\n\n{}\n{SHOPPING}\n", bullets(&self.staples));
        for (aisle, lines) in &self.aisles {
            out.push_str(&format!("\n### {aisle}\n\n{}", bullets(lines)));
        }
        out
    }

    /// Reads the two sections out of a page's Markdown. `None` when there is
    /// no shopping list heading, so it isn't a plan (a server's own error
    /// page, say).
    #[must_use]
    pub fn parse(markdown: &str) -> Option<Self> {
        let mut sheet = Self::default();
        let mut section = "";
        let mut found = false;
        for line in markdown.lines().map(str::trim) {
            if line.starts_with("## ") {
                section = line;
                found |= line == SHOPPING;
            } else if let Some(aisle) = line.strip_prefix("### ")
                && section == SHOPPING
            {
                sheet.aisles.push((aisle.to_string(), Vec::new()));
            } else if let Some(item) = line.strip_prefix("- ") {
                match (section, sheet.aisles.last_mut()) {
                    (STAPLES, _) => sheet.staples.push(item.to_string()),
                    (SHOPPING, Some((_, lines))) => lines.push(item.to_string()),
                    _ => {}
                }
            }
        }
        found.then_some(sheet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shopping::build_shopping_list;

    #[test]
    fn a_sheet_reads_back_as_it_was_written() {
        let list = build_shopping_list(["1 lb chicken", "2 carrots", "1 tablespoon olive oil"]);
        let sheet = PlanSheet::new(&["Kosher salt".to_string()], &list);
        assert_eq!(sheet.staples, ["1 tablespoon olive oil", "Kosher salt"]);
        assert_eq!(sheet.aisles.len(), 2);
        let page = format!("# Week 1\n\n- Monday: soup\n\n{}", sheet.to_markdown());
        assert_eq!(PlanSheet::parse(&page), Some(sheet));
    }

    #[test]
    fn a_week_with_nothing_to_buy_is_still_a_sheet() {
        let sheet = PlanSheet::default();
        assert_eq!(PlanSheet::parse(&sheet.to_markdown()), Some(sheet));
    }

    #[test]
    fn another_page_is_no_sheet() {
        assert_eq!(PlanSheet::parse("<!DOCTYPE html><html></html>"), None);
    }
}
