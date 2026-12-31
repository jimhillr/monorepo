//! A project's requirements from either layout: one file each in
//! `docs/requirements/`, or all of them in `docs/requirements.md`, until
//! every project has moved (standards decision 0054, item 10).

use crate::ParseError;
use crate::requirement_file::parse_requirement_file;
use crate::requirements::{Requirement, parse_requirements};
use crate::verdict::requirement_order;

/// The one-file layout, relative to the project.
pub const OLD_REQUIREMENTS: &str = "docs/requirements.md";
/// The folder with one file per requirement, relative to the project.
pub const REQUIREMENTS_DIR: &str = "docs/requirements";

/// Notes that are not one requirement. Never parsed.
const README: &str = "README.md";

/// Every requirement of a project that could be read, and what couldn't.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectRequirements {
    /// In ID order from the folder, in file order from the old file.
    pub requirements: Vec<Requirement>,
    /// Each problem and its file, relative to the project.
    pub problems: Vec<(String, ParseError)>,
    /// Whether the project has the folder.
    pub folder: bool,
    /// Whether it has the old file.
    pub old_file: bool,
}

impl ProjectRequirements {
    /// Reads the text of `docs/requirements.md`, if there is one, and the
    /// name and text of every file in `docs/requirements/`, if there is one.
    /// A project with both gets the folder's.
    pub fn read(old: Option<&str>, folder: Option<&[(String, String)]>) -> Self {
        let mut read = Self {
            folder: folder.is_some(),
            old_file: old.is_some(),
            ..Self::default()
        };
        if let Some(files) = folder {
            for (name, text) in files.iter().filter(|(name, _)| name != README) {
                let parsed = match name.strip_suffix(".md") {
                    Some(id) => parse_requirement_file(id, text),
                    None => Err(vec![ParseError::whole_file(
                        "only `<ID>.md` files and a README.md belong here",
                    )]),
                };
                match parsed {
                    Ok(file) => read.requirements.push(file.requirement),
                    Err(errors) => {
                        let path = format!("{REQUIREMENTS_DIR}/{name}");
                        read.problems
                            .extend(errors.into_iter().map(|e| (path.clone(), e)));
                    }
                }
            }
            read.requirements.sort_by_key(|r| requirement_order(&r.id));
        } else if let Some(text) = old {
            let (requirements, errors) = parse_requirements(text);
            read.requirements = requirements;
            read.problems = errors
                .into_iter()
                .map(|e| (OLD_REQUIREMENTS.to_string(), e))
                .collect();
        }
        read
    }

    /// Whether the project has requirements files at all.
    pub fn exists(&self) -> bool {
        self.folder || self.old_file
    }

    /// Whether it has both layouts, which nothing may (EVL-011).
    pub fn has_both(&self) -> bool {
        self.folder && self.old_file
    }

    /// The file a requirement is in, relative to the project.
    pub fn file(&self, id: &str) -> String {
        if self.folder {
            format!("{REQUIREMENTS_DIR}/{id}.md")
        } else {
            OLD_REQUIREMENTS.to_string()
        }
    }

    /// Where the project's requirements are, relative to the project.
    pub fn place(&self) -> &'static str {
        if self.folder {
            REQUIREMENTS_DIR
        } else {
            OLD_REQUIREMENTS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "# Notes\n\n## COOK-001: T\n\n- Priority: must\n- Why: w\n- Accept: a\n";

    fn file(id: &str) -> (String, String) {
        let text = format!(
            "---\npriority: must\nadded: 2026-12-01\n---\n\n# {id}: T\n\n## Why\n\nw\n\n## Accept\n\na\n"
        );
        (format!("{id}.md"), text)
    }

    fn ids(read: &ProjectRequirements) -> Vec<&str> {
        read.requirements.iter().map(|r| r.id.as_str()).collect()
    }

    #[test]
    fn reads_the_old_file() {
        let read = ProjectRequirements::read(Some(OLD), None);
        assert_eq!(ids(&read), ["COOK-001"]);
        assert_eq!(read.file("COOK-001"), "docs/requirements.md");
        assert!(read.exists() && !read.has_both());
    }

    #[test]
    fn reads_the_folder_in_number_order_without_its_readme() {
        let files = [
            file("COOK-1000"),
            file("COOK-002"),
            ("README.md".to_string(), "# Cookbook\n".to_string()),
        ];
        let read = ProjectRequirements::read(None, Some(&files));
        assert_eq!(ids(&read), ["COOK-002", "COOK-1000"]);
        assert_eq!(read.problems, vec![]);
        assert_eq!(read.file("COOK-002"), "docs/requirements/COOK-002.md");
        assert_eq!(read.place(), "docs/requirements");
    }

    #[test]
    fn a_problem_names_its_own_file() {
        let files = [
            file("COOK-001"),
            ("COOK-002.md".to_string(), "no front matter".to_string()),
            ("notes.txt".to_string(), String::new()),
        ];
        let read = ProjectRequirements::read(None, Some(&files));
        assert_eq!(ids(&read), ["COOK-001"]);
        let paths: Vec<&str> = read.problems.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(
            paths,
            [
                "docs/requirements/COOK-002.md",
                "docs/requirements/notes.txt"
            ]
        );
    }

    #[test]
    fn neither_and_both() {
        assert!(!ProjectRequirements::read(None, None).exists());
        let both = ProjectRequirements::read(Some(OLD), Some(&[file("COOK-009")]));
        assert!(both.has_both());
        assert_eq!(ids(&both), ["COOK-009"]);
    }
}
