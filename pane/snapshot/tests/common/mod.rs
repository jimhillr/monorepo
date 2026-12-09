//! The fixture repo the integration tests walk: `tests/fixtures/repo`
//! copied into a temporary directory under real file names.

use std::fs;
use std::path::{Path, PathBuf};

/// A temporary copy of `tests/fixtures/repo` with `.fixture` stripped from
/// every file name, plus issue files the walk must skip.
pub struct FixtureRepo(pub PathBuf);

impl FixtureRepo {
    pub fn new(name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("pane_snapshot_{name}_{}", std::process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/repo");
        copy_fixtures(&src, &dir)?;
        for skipped in [
            "app/target/debug",
            "app/web/node_modules/x",
            ".git",
            "app/dist",
        ] {
            fs::create_dir_all(dir.join(skipped).join("issues"))?;
            fs::write(
                dir.join(skipped).join("issues/skip.md"),
                "---\nkind: todo\npriority: priority\n---\n\nMust be skipped.\n",
            )?;
            fs::write(
                dir.join(skipped).join("gen.rs"),
                "// TODO: Must be skipped.\n",
            )?;
        }
        Ok(Self(dir))
    }
}

impl Drop for FixtureRepo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_fixtures(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() {
            copy_fixtures(&entry.path(), &dst.join(&name))?;
        } else if let Some(real) = name.strip_suffix(".fixture") {
            fs::copy(entry.path(), dst.join(real))?;
        }
    }
    Ok(())
}
