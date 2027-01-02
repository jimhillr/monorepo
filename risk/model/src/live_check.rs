//! The weekly live check on the repo's files: which URLs to request, and
//! what their answers and the account say against every threat model
//! ([`check_live`]). The job engine (`operate/job_engine`) builds the files
//! in, lists the account and makes the requests. No I/O.

use std::collections::{BTreeMap, BTreeSet};

use crate::repo_files::{RESOURCES, is_wrangler, models_in};
use crate::{Account, Date, Model, Probe, Target, ThreatFile, check_live, parse_wrangler, targets};

/// Every threat model, and the part of the account to hold to them.
pub struct LiveCheck {
    models: Vec<(String, ThreatFile)>,
    account: Account,
}

impl LiveCheck {
    /// The check of `account` against `files` (repo-relative path to text,
    /// those [`crate::inventory_reads`] takes).
    ///
    /// Two kinds of deployment are left out because the public surfaces
    /// inventory already reports them: one no `wrangler.toml` defines and
    /// `standards/resources.toml` doesn't keep, and one retired there and not
    /// deleted yet.
    #[must_use]
    pub fn new(files: &BTreeMap<String, String>, mut account: Account) -> Self {
        let known = known(files);
        account
            .pages
            .retain(|p| known.contains(&(true, p.name.clone())));
        account
            .workers
            .retain(|w| known.contains(&(false, w.clone())));
        Self {
            models: models_in(files),
            account,
        }
    }

    fn models(&self) -> Vec<Model<'_>> {
        self.models
            .iter()
            .map(|(project, file)| Model { project, file })
            .collect()
    }

    /// Every URL to request, once each and without following redirects.
    #[must_use]
    pub fn targets(&self) -> Vec<Target> {
        targets(&self.models(), &self.account)
    }

    /// What doesn't match, given the answer to each target.
    #[must_use]
    pub fn findings(&self, probes: &[Probe], today: Date) -> Vec<String> {
        check_live(&self.models(), &self.account, probes, today)
            .into_iter()
            .map(|f| match f.project {
                Some(project) => format!("{project}: {}", f.message),
                None => f.message,
            })
            .collect()
    }
}

/// `(is a Pages project, name)` of each deployment the code defines or keeps.
/// A file that doesn't parse is the inventory's to report.
fn known(files: &BTreeMap<String, String>) -> BTreeSet<(bool, String)> {
    let mut known: BTreeSet<(bool, String)> = files
        .iter()
        .filter(|(path, _)| is_wrangler(path))
        .filter_map(|(path, text)| parse_wrangler("", path, text).ok())
        .flatten()
        .map(|d| (d.pages, d.name))
        .collect();
    let resources: toml::Table = files
        .get(RESOURCES)
        .and_then(|text| text.parse().ok())
        .unwrap_or_default();
    let listed = |list: &str| {
        let entries = resources.get(list).and_then(toml::Value::as_array);
        entries.cloned().unwrap_or_default()
    };
    let named = |entry: &toml::Value| {
        let pages = match entry.get("kind")?.as_str()? {
            "pages" => true,
            "worker" => false,
            _ => return None,
        };
        Some((pages, entry.get("name")?.as_str()?.to_owned()))
    };
    known.extend(listed("keep").iter().filter_map(named));
    for entry in listed("retired") {
        let deleted = entry.get("deleted").and_then(toml::Value::as_str);
        if deleted.unwrap_or_default().is_empty()
            && let Some(retired) = named(&entry)
        {
            known.remove(&retired);
        }
    }
    known
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PagesProject;

    const FILES: [(&str, &str); 6] = [
        (
            "app/wrangler.toml",
            "name = \"jimhillr-app\"\npages_build_output_dir = \"dist\"\n",
        ),
        (
            "api/wrangler.toml",
            "name = \"unclaimed\"\nmain = \"x.mjs\"\nworkers_dev = false\npreview_urls = false\n",
        ),
        (
            "old/wrangler.toml",
            "name = \"going\"\nmain = \"x.mjs\"\nworkers_dev = false\npreview_urls = false\n",
        ),
        ("broken/docs/threat.toml", "nope"),
        (
            "app/docs/threat.toml",
            "reviewed = \"2026-11-27\"\nsummary = \"x\"\n[[surface]]\nname = \"site\"\nkind = \"pages\"\nurl = \"https://jimhillr-app.pages.dev\"\naccess = \"public\"\ndata = \"public\"\npreviews = \"public\"\n",
        ),
        (
            "standards/resources.toml",
            "[[keep]]\nkind = \"worker\"\nname = \"by-hand\"\n[[retired]]\nkind = \"worker\"\nname = \"going\"\ndeleted = \"\"\n",
        ),
    ];

    fn check() -> LiveCheck {
        let files = FILES
            .map(|(path, text)| (path.to_owned(), text.to_owned()))
            .into();
        let page = |name: &str, preview: Option<&str>| PagesProject {
            name: name.into(),
            domains: Vec::new(),
            preview_url: preview.map(Into::into),
        };
        LiveCheck::new(
            &files,
            Account {
                pages: vec![
                    page("jimhillr-app", Some("https://abc.jimhillr-app.pages.dev")),
                    page("stray-site", None),
                ],
                workers: ["unclaimed", "by-hand", "going", "stray"]
                    .map(Into::into)
                    .into(),
            },
        )
    }

    #[test]
    fn asks_for_each_site_its_security_txt_and_its_newest_preview() {
        let urls: Vec<String> = check().targets().into_iter().map(|t| t.url).collect();
        assert_eq!(
            urls,
            [
                "https://jimhillr-app.pages.dev/.well-known/security.txt",
                "https://jimhillr-app.pages.dev",
                "https://abc.jimhillr-app.pages.dev",
            ]
        );
    }

    /// The stray ones and the one being retired are the inventory's findings.
    #[test]
    fn names_the_project_and_never_repeats_the_inventory() {
        let answer = |url: &str, status: u16| Probe {
            url: url.into(),
            status,
            location: None,
            headers: BTreeMap::new(),
            body: None,
        };
        let probes = [
            answer(
                "https://jimhillr-app.pages.dev/.well-known/security.txt",
                404,
            ),
            answer("https://jimhillr-app.pages.dev", 0),
            answer("https://abc.jimhillr-app.pages.dev", 500),
        ];
        let today = "2026-12-31".parse().expect("a date");
        let found = check().findings(&probes, today);
        let starts = [
            "Worker `unclaimed` is deployed, but no docs/threat.toml",
            "Worker `by-hand` is deployed, but no docs/threat.toml",
            "app: surface `site` at https://jimhillr-app.pages.dev/.well-known/security.txt answered 404",
            "app: surface `site` at https://jimhillr-app.pages.dev didn't answer",
            "app: surface `site` preview https://abc.jimhillr-app.pages.dev answered 500",
        ];
        assert_eq!(found.len(), starts.len(), "{found:?}");
        for (found, start) in found.iter().zip(starts) {
            assert!(found.starts_with(start), "{found}");
        }
    }
}
