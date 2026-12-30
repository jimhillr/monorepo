//! `cost api-check`: reads every top-level project's `docs/api.toml` and
//! runs the API rules (API-001 to API-009, API-012) in `cost_model`.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::NaiveDate;
use cost_model::{API_FILE, ApiFinding, check_api_files};

/// Each project that has a `docs/api.toml`, with the file's text, sorted.
pub fn api_files(root: &Path) -> Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root).with_context(|| format!("reading {}", root.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "target" || !entry.file_type()?.is_dir() {
            continue;
        }
        let path = entry.path().join(API_FILE);
        if path.is_file() {
            let text =
                fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            files.push((name, text));
        }
    }
    files.sort();
    Ok(files)
}

pub fn api_check(root: &Path, today: NaiveDate) -> Result<(usize, Vec<ApiFinding>)> {
    let files = api_files(root)?;
    Ok((files.len(), check_api_files(&files, today)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reads_only_projects_with_an_api_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        for project in ["a", "b", ".hidden", "target"] {
            fs::create_dir_all(root.join(project).join("docs")).expect("mkdir");
        }
        let bad = "host = \"api.a.jimhillr.com\"\nsite = \"a.jimhillr.com\"\n[[endpoint]]\npath = \"/v1/x\"\n";
        for project in ["a", ".hidden", "target"] {
            fs::write(root.join(project).join(API_FILE), bad).expect("write");
        }
        let day = NaiveDate::from_ymd_opt(2026, 12, 13).expect("date");
        let (count, findings) = api_check(root, day).expect("runs");
        assert_eq!(count, 1);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "a/docs/api.toml");
    }
}
