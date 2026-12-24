//! Reads what the system map is made from (pane decision 0005): the parts
//! and bindings in the deploy files, through the same [`resources`] reader
//! as the Resources page, and each project's `docs/system.toml`.

use std::fs;
use std::path::Path;

use pane_model::resources::Resources;
use pane_model::system_map::{Parts, SYSTEM_FILE, SystemFile, SystemMap};

use crate::{repo, resources};

/// The map's facts, and the system files that couldn't be used, so one bad
/// file doesn't hide what is wrong with the others.
#[derive(Debug, Default)]
pub struct Read {
    pub map: SystemMap,
    pub bad_files: Vec<BadFile>,
}

/// A `docs/system.toml` that doesn't count, and why.
#[derive(Debug, PartialEq, Eq)]
pub struct BadFile {
    /// From the repo root.
    pub path: String,
    pub why: String,
}

/// Read the checkout at `root`.
///
/// # Errors
///
/// When a folder can't be read or a deploy file doesn't parse.
pub fn read(root: &Path) -> Result<Read, String> {
    let mut found = Read::default();
    let mut declared = Resources::default();
    for file in repo::all_files(root)? {
        let rel = repo::relative(root, &file)?;
        let text = || fs::read_to_string(&file).map_err(|e| format!("{rel}: {e}"));
        let top = rel.split('/').next().unwrap_or_default();
        if rel.ends_with("/wrangler.toml") {
            let text = text()?;
            resources::wrangler(&mut declared, &rel, top, &text)?;
            found.map.bindings.extend(resources::bindings(&rel, &text)?);
        } else if resources::is_infra_stack(&rel) {
            resources::infra_stack(&mut declared, &rel, &text()?)?;
        } else if rel == resources::RESOURCES_TOML {
            resources::entries(&mut declared, &text()?)?;
        } else if rel.ends_with(&format!("/{SYSTEM_FILE}")) {
            match system_file(&rel, top, &text()?) {
                Ok(system) => {
                    found.map.files.insert(top.to_owned(), system);
                }
                Err(why) => found.bad_files.push(BadFile { path: rel, why }),
            }
        }
    }
    declared.sort();
    found.map.parts = Parts::from_resources(&declared);
    Ok(found)
}

/// Parse the system file at `rel`, which must be its project's own.
fn system_file(rel: &str, project: &str, text: &str) -> Result<SystemFile, String> {
    let home = format!("{project}/{SYSTEM_FILE}");
    if rel != home {
        return Err(format!("only {home} is read; move it there"));
    }
    toml::from_str(text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::system_map::{Sensitivity, Target};

    /// The example in `standards/docs/system-diagrams.md`.
    const EXAMPLE: &str = r#"
[[part]]
name = "jhr-sv-p1-q190wfq5"
label = "Live Worker"
why = "The only thing that calls the score vendor."
decisions = ["bear_down/docs/decisions/0015-x.md"]
surface = "live"

[[outside]]
id = "balldontlie"
label = "BALLDONTLIE"
vendor = "BALLDONTLIE"

[[call]]
from = "jimhillr-bear-down"
to = "jhr-sv-p1-q190wfq5"
how = "HTTPS, site pass"
carries = "Feedback a fan sends"
data = "personal"
target = "new"
todo = "bear_down/issues/x.md"
"#;

    #[test]
    fn the_format_reads() -> Result<(), String> {
        let f = system_file("bear_down/docs/system.toml", "bear_down", EXAMPLE)?;
        assert_eq!(f.parts[0].surface.as_deref(), Some("live"));
        assert_eq!(f.outside[0].id, "balldontlie");
        assert_eq!(f.calls[0].data, Some(Sensitivity::Personal));
        assert_eq!(f.calls[0].target, Some(Target::New));
        assert!(!f.calls[0].is_today());
        Ok(())
    }

    #[test]
    fn a_misspelled_or_misplaced_file_is_refused() {
        let at = "a/docs/system.toml";
        for bad in [
            "[[parts]]\nname = \"x\"\n",
            "[[part]]\nname = \"x\"\nwhy_not = \"y\"\n",
            "[[call]]\nfrom = \"x\"\nto = \"y\"\ndata = \"private\"\n",
        ] {
            assert!(system_file(at, "a", bad).is_err(), "{bad}");
        }
        let nested = system_file("a/b/docs/system.toml", "a", "");
        assert_eq!(
            nested,
            Err("only a/docs/system.toml is read; move it there".to_owned())
        );
    }

    #[test]
    fn this_repo_reads() -> Result<(), String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let found = read(&root)?;
        assert_eq!(found.bad_files, []);
        assert!(found.map.parts.find("jimhillr-pane").is_ok());
        assert!(found.map.bindings.iter().any(|b| b.from == "jimhillr-pane"));
        Ok(())
    }
}
