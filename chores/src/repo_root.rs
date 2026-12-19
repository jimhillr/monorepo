//! Finds the repo root when `chores` runs without `--root`.
//!
//! Projects keep their own `AGENTS.md` and some keep `issues/README.md`
//! (`evals/` has both), so those two files alone would stop the search at a
//! project. Only the repo root also holds `standards/docs/`, so that is the
//! marker, together with the two files every command relies on.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

/// Whether `dir` is the repo root.
fn is_root(dir: &Path) -> bool {
    dir.join("AGENTS.md").is_file()
        && dir.join("issues/README.md").is_file()
        && dir.join("standards/docs").is_dir()
}

/// The nearest folder at or above `start` that is the repo root.
pub fn find(start: &Path) -> Result<PathBuf> {
    match start.ancestors().find(|dir| is_root(dir)) {
        Some(dir) => Ok(dir.to_path_buf()),
        None => bail!(
            "no repo root (a folder with AGENTS.md, issues/README.md and standards/docs/) above {}; pass --root",
            start.display()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    /// A repo root with an `evals/` project that has its own `AGENTS.md`
    /// and `issues/README.md`, like the real one.
    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        touch(&root.join("AGENTS.md"));
        touch(&root.join("issues/README.md"));
        fs::create_dir_all(root.join("standards/docs")).unwrap();
        touch(&root.join("evals/AGENTS.md"));
        touch(&root.join("evals/issues/README.md"));
        fs::create_dir_all(root.join("evals/src")).unwrap();
        dir
    }

    #[test]
    fn skips_a_project_with_its_own_agents_md_and_issues() {
        let dir = repo();
        let root = dir.path();
        assert_eq!(find(&root.join("evals/src")).unwrap(), root);
        assert_eq!(find(&root.join("evals")).unwrap(), root);
    }

    #[test]
    fn finds_the_root_from_the_root() {
        let dir = repo();
        assert_eq!(find(dir.path()).unwrap(), dir.path());
    }

    #[test]
    fn fails_without_standards_docs() {
        let dir = tempfile::tempdir().unwrap();
        touch(&dir.path().join("AGENTS.md"));
        touch(&dir.path().join("issues/README.md"));
        let err = find(dir.path()).unwrap_err().to_string();
        assert!(err.contains("pass --root"), "{err}");
    }
}
