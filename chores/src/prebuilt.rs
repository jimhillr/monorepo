//! The prebuilt CLIs a pull request's checks run instead of compiling them
//! (`.github/actions/prebuilt-clis`, forge decision 0006 amendment). That
//! action verifies each one and names their folder in `JIMHILLR_TOOLS_DIR`.
//! Everywhere else the variable is unset or empty, and cargo builds the CLI.

use std::path::{Path, PathBuf};

/// The folder of verified CLIs, set only by pull request CI.
pub const DIR_VAR: &str = "JIMHILLR_TOOLS_DIR";

/// The prebuilt `tool`, when this run has one.
pub fn find(tool: &str) -> Option<PathBuf> {
    let dir = std::env::var_os(DIR_VAR).filter(|d| !d.is_empty())?;
    find_in(Path::new(&dir), tool)
}

fn find_in(dir: &Path, tool: &str) -> Option<PathBuf> {
    Some(dir.join(tool)).filter(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_a_tool_that_is_there() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::write(dir.path().join("risk"), "")?;
        assert_eq!(find_in(dir.path(), "risk"), Some(dir.path().join("risk")));
        assert_eq!(find_in(dir.path(), "evals"), None);
        Ok(())
    }
}
