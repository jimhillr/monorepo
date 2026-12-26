//! How to-dos order each other: `blocked_by` and `replaced_by` in an issue
//! file's front matter (standards/docs/issue-management.md, "Which to-do
//! comes first"). Both name other issue files by path from the repo root.
//! Closing an issue deletes its file, so a link counts only while the file
//! it names exists, and nobody has to clean up links when a to-do closes.

use std::collections::{BTreeMap, BTreeSet};

use crate::issues::Issue;

/// The open to-dos and the links between them.
pub struct Links<'a> {
    open: BTreeMap<&'a str, &'a Issue>,
}

impl<'a> Links<'a> {
    pub fn new(all: &'a [Issue]) -> Self {
        Links {
            open: all.iter().map(|i| (i.path.as_str(), i)).collect(),
        }
    }

    fn still_open<'i>(&self, named: &'i [String]) -> Vec<&'i str> {
        named
            .iter()
            .map(String::as_str)
            .filter(|p| self.open.contains_key(p))
            .collect()
    }

    /// The to-dos this one waits for.
    pub fn blockers<'i>(&self, issue: &'i Issue) -> Vec<&'i str> {
        self.still_open(&issue.blocked_by)
    }

    /// The planned migrations that will make this one unnecessary.
    pub fn replacements<'i>(&self, issue: &'i Issue) -> Vec<&'i str> {
        self.still_open(&issue.replaced_by)
    }

    /// Every migration that was to replace this one is finished, so the
    /// issue is probably done too.
    pub fn replacement_finished(&self, issue: &Issue) -> bool {
        !issue.replaced_by.is_empty() && self.replacements(issue).is_empty()
    }

    /// What has to be worked before this one stops waiting: its
    /// replacements when it has any, else its blockers.
    fn waits_for<'i>(&self, issue: &'i Issue) -> Vec<&'i str> {
        let replacements = self.replacements(issue);
        if replacements.is_empty() {
            self.blockers(issue)
        } else {
            replacements
        }
    }

    /// The open to-dos that name `path` in `blocked_by`.
    pub fn unblocks(&self, path: &str) -> Vec<&'a str> {
        self.naming(path, |i| &i.blocked_by)
    }

    /// The open to-dos that name `path` in `replaced_by`.
    pub fn replaces(&self, path: &str) -> Vec<&'a str> {
        self.naming(path, |i| &i.replaced_by)
    }

    fn naming(&self, path: &str, field: impl Fn(&Issue) -> &Vec<String>) -> Vec<&'a str> {
        self.open
            .iter()
            .filter(|(_, i)| field(i).iter().any(|p| p == path))
            .map(|(p, _)| *p)
            .collect()
    }

    /// Each to-do's rank after it takes the best rank of everything that
    /// waits for it, however far down the chain, with the to-do that rank
    /// came from. `own` gives a to-do's own rank (lower is worked first), or
    /// `None` for one nobody will work, which lifts nothing.
    pub fn ranks<R: Ord + Copy>(
        &self,
        own: impl Fn(&Issue) -> Option<R>,
    ) -> BTreeMap<&'a str, (R, &'a str)> {
        let mut ranks: BTreeMap<&str, (R, &str)> = self
            .open
            .iter()
            .filter_map(|(p, i)| own(i).map(|r| (*p, (r, *p))))
            .collect();
        // Ranks only ever improve, so this ends even when links form a loop.
        let mut todo: Vec<&str> = ranks.keys().copied().collect();
        while let Some(path) = todo.pop() {
            let (rank, from) = ranks[path];
            for target in self.waits_for(self.open[path]) {
                let Some((target, _)) = self.open.get_key_value(target) else {
                    continue;
                };
                if ranks.get(target).is_some_and(|(r, _)| rank < *r) {
                    ranks.insert(target, (rank, from));
                    todo.push(target);
                }
            }
        }
        ranks
    }

    /// ISS-007: links that can't work.
    pub fn errors(&self) -> Vec<String> {
        let mut errors = Vec::new();
        for (path, issue) in &self.open {
            for (field, named) in [
                ("blocked_by", &issue.blocked_by),
                ("replaced_by", &issue.replaced_by),
            ] {
                for target in named {
                    if target == path {
                        errors.push(format!("{path}: '{field}' names the issue itself"));
                    } else if !is_issue_path(target) {
                        errors.push(format!(
                            "{path}: '{field}' must list issue files by path from the repo root, such as pane/issues/x.md, not '{target}'"
                        ));
                    }
                }
            }
        }
        if let Some(cycle) = self.cycle() {
            errors.push(format!(
                "to-dos wait for each other, so none is ever picked: {}",
                cycle.join(" -> ")
            ));
        }
        errors
    }

    /// One loop of links between different to-dos, if there is any.
    fn cycle(&self) -> Option<Vec<&'a str>> {
        let mut done: BTreeSet<&str> = BTreeSet::new();
        for start in self.open.keys() {
            // Each entry is a to-do on the current path and its links left
            // to follow.
            let mut path: Vec<(&'a str, Vec<&'a str>)> = vec![(start, self.links(start))];
            while let Some((node, left)) = path.last_mut() {
                let Some(next) = left.pop() else {
                    done.insert(node);
                    path.pop();
                    continue;
                };
                if let Some(at) = path.iter().position(|(p, _)| *p == next) {
                    let mut cycle: Vec<&str> = path[at..].iter().map(|(p, _)| *p).collect();
                    cycle.push(next);
                    return Some(cycle);
                }
                if !done.contains(next) {
                    path.push((next, self.links(next)));
                }
            }
        }
        None
    }

    fn links(&self, path: &'a str) -> Vec<&'a str> {
        let issue = self.open[path];
        let mut out = self.blockers(issue);
        out.extend(self.replacements(issue));
        out.retain(|p| *p != path);
        out
    }
}

/// Whether `path` has the shape of an issue file's path from the repo root.
pub fn is_issue_path(path: &str) -> bool {
    let Some((folder, file)) = path.rsplit_once('/') else {
        return false;
    };
    let plain = !path.starts_with(['/', '.']) && !path.contains("..") && !path.contains(' ');
    plain
        && file != "README.md"
        && file.strip_suffix(".md").is_some_and(|s| !s.is_empty())
        && (folder == "issues/human" || folder.ends_with("/issues"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issues::parse;

    fn issue(path: &str, extra: &str) -> Issue {
        parse(
            path,
            &format!("---\nkind: todo\npriority: backlog\n{extra}added: 2026-12-26\n---\n\nDo.\n"),
        )
        .expect("front matter")
    }

    #[test]
    fn a_link_counts_only_while_its_file_exists() {
        let all = vec![
            issue("a/issues/open.md", ""),
            issue(
                "a/issues/x.md",
                "blocked_by: [a/issues/open.md, a/issues/closed.md]\nreplaced_by: a/issues/gone.md\n",
            ),
        ];
        let links = Links::new(&all);
        assert_eq!(links.blockers(&all[1]), vec!["a/issues/open.md"]);
        assert!(links.replacements(&all[1]).is_empty());
        assert!(links.replacement_finished(&all[1]));
        assert!(!links.replacement_finished(&all[0]));
        assert_eq!(links.unblocks("a/issues/open.md"), vec!["a/issues/x.md"]);
        assert!(links.replaces("a/issues/open.md").is_empty());
        assert!(links.errors().is_empty());
    }

    #[test]
    fn ranks_pass_down_the_whole_chain() {
        let all = vec![
            issue("a/issues/1.md", ""),
            issue("a/issues/2.md", "blocked_by: [a/issues/1.md]\n"),
            issue(
                "b/issues/urgent.md",
                "replaced_by: [a/issues/2.md]\nblocked_by: [b/issues/moot.md]\n",
            ),
            issue("b/issues/moot.md", ""),
            issue("c/issues/held.md", "blocked_by: [c/issues/quiet.md]\n"),
            issue("c/issues/quiet.md", ""),
        ];
        let ranks = Links::new(&all).ranks(|i| match i.path.as_str() {
            "b/issues/urgent.md" => Some(1),
            "c/issues/held.md" => None,
            _ => Some(5),
        });
        assert_eq!(ranks["a/issues/1.md"], (1, "b/issues/urgent.md"));
        assert_eq!(ranks["a/issues/2.md"], (1, "b/issues/urgent.md"));
        // What a replaced to-do waited for isn't needed for its sake.
        assert_eq!(ranks["b/issues/moot.md"].0, 5);
        assert_eq!(ranks["c/issues/quiet.md"].0, 5);
        assert!(!ranks.contains_key("c/issues/held.md"));
    }

    #[test]
    fn refuses_loops_itself_and_other_paths() {
        let all = vec![
            issue("a/issues/1.md", "blocked_by: [a/issues/2.md]\n"),
            issue("a/issues/2.md", "replaced_by: [a/issues/1.md]\n"),
            issue("a/issues/3.md", "blocked_by: [a/issues/3.md, 1.md]\n"),
        ];
        let links = Links::new(&all);
        let errors = links.errors().join("\n");
        assert_eq!(links.errors().len(), 3, "{errors}");
        assert!(errors.contains("a/issues/3.md: 'blocked_by' names the issue itself"));
        assert!(errors.contains("not '1.md'"));
        assert!(errors.contains("a/issues/1.md -> a/issues/2.md -> a/issues/1.md"));
        // A loop still ends.
        assert_eq!(links.ranks(|_| Some(1)).len(), 3);
    }

    #[test]
    fn issue_paths() {
        for good in ["a/issues/x.md", "a/b/docs/issues/x.md", "issues/human/x.md"] {
            assert!(is_issue_path(good), "{good}");
        }
        for bad in [
            "x.md",
            "issues/x.md",
            "a/issues/README.md",
            "a/issues/.md",
            "a/issues/x",
            "../a/issues/x.md",
            "a/docs/x.md",
        ] {
            assert!(!is_issue_path(bad), "{bad}");
        }
    }
}
