//! Reads a project's risk model: `docs/threat.toml` and the files in its
//! `docs/risks/` folder.

use std::fs;
use std::path::Path;

use anyhow::Result;
use risk_model::{EntryText, ModelText, RISKS_DIR, THREAT_FILE, ThreatFile};

use crate::check::projects;

/// The project's risk model as it is in the working tree.
pub fn read(root: &Path, project: &str) -> ModelText {
    let project = root.join(project);
    let mut entries = Vec::new();
    collect(&project.join(RISKS_DIR), "", &mut entries);
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    ModelText {
        main: fs::read_to_string(project.join(THREAT_FILE)).ok(),
        entries,
    }
}

/// Every `.toml` file under `dir`; others, such as a README, aren't entries.
fn collect(dir: &Path, prefix: &str, out: &mut Vec<EntryText>) {
    let Ok(found) = fs::read_dir(dir) else {
        return;
    };
    for entry in found.flatten() {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let path = entry.path();
        if path.is_dir() {
            collect(&path, &format!("{name}/"), out);
        } else if is_entry(&name)
            && let Ok(text) = fs::read_to_string(&path)
        {
            out.push(EntryText { name, text });
        }
    }
}

/// Whether a file in `docs/risks/` is an entry.
pub fn is_entry(name: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e == "toml")
}

/// Each project's risk model that parses. Missing or broken files are the
/// audit's job (THR-001, THR-002), so they are skipped here.
pub fn models(root: &Path) -> Result<Vec<(String, ThreatFile)>> {
    Ok(projects(root)?
        .into_iter()
        .filter_map(|name| {
            let (file, _) = read(root, &name).parse(&name);
            Some((name, file?))
        })
        .collect())
}
