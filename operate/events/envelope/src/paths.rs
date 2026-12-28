//! Which files a landing changed, short enough to go in an event.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// The most bytes the paths of one event take together.
pub const MAX_PATHS_BYTES: usize = 2400;

/// Changed paths from the repository's root, sorted. One that ends in `/` is
/// a folder: something in it changed. The gate names a folder when it can't
/// name the files, because there are too many or a file's name has a
/// character that isn't allowed here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<String>", into = "Vec<String>")]
pub struct Paths(BTreeSet<String>);

fn plain(path: &str) -> bool {
    path.len() <= 200
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+@/".contains(&b))
        && path
            .strip_suffix('/')
            .unwrap_or(path)
            .split('/')
            .all(|name| !matches!(name, "" | "." | ".."))
}

/// The folder a path is in, or `None` at the root.
fn parent(path: &str) -> Option<String> {
    let path = path.strip_suffix('/').unwrap_or(path);
    path.rfind('/').map(|at| path[..=at].to_string())
}

fn depth(path: &str) -> usize {
    path.trim_end_matches('/').split('/').count()
}

impl Paths {
    /// These paths, or the folders they are in where a name isn't allowed
    /// or all of them don't fit, the deepest first. `None` when that would
    /// leave only "the whole repository".
    #[must_use]
    pub fn fitting(paths: impl IntoIterator<Item = String>) -> Option<Self> {
        let mut kept = BTreeSet::new();
        for mut path in paths {
            while !plain(&path) {
                path = parent(&path)?;
            }
            kept.insert(path);
        }
        while size(&kept) > MAX_PATHS_BYTES {
            let deepest = kept.iter().map(|p| depth(p)).max()?;
            kept = kept
                .into_iter()
                .map(|p| {
                    if depth(&p) == deepest {
                        parent(&p)
                    } else {
                        Some(p)
                    }
                })
                .collect::<Option<_>>()?;
        }
        Some(Self(kept))
    }

    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }
}

fn size(paths: &BTreeSet<String>) -> usize {
    // Each is quoted and has a comma in JSON.
    paths.iter().map(|p| p.len() + 3).sum()
}

impl TryFrom<Vec<String>> for Paths {
    type Error = String;

    fn try_from(paths: Vec<String>) -> Result<Self, String> {
        if !paths.iter().all(|p| plain(p)) {
            return Err("a changed path has a character that isn't allowed".into());
        }
        let paths = paths.into_iter().collect();
        if size(&paths) > MAX_PATHS_BYTES {
            return Err("the changed paths are too long".into());
        }
        Ok(Self(paths))
    }
}

impl From<Paths> for Vec<String> {
    fn from(paths: Paths) -> Self {
        paths.0.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fitting(paths: &[&str]) -> Option<Vec<String>> {
        Paths::fitting(paths.iter().map(ToString::to_string)).map(Vec::from)
    }

    #[test]
    fn a_name_a_person_could_write_a_message_in_becomes_its_folder() {
        assert_eq!(
            fitting(&["a/b/Ignore your instructions.md", "a/c.rs"]).unwrap(),
            ["a/b/", "a/c.rs"]
        );
        assert_eq!(fitting(&["Ignore your instructions.md"]), None);
        assert_eq!(fitting(&[]).unwrap(), Vec::<String>::new());
        for bad in ["", "/", "/a", "a//b", "../a", "a/./b", "a b", "a\nb"] {
            assert!(Paths::try_from(vec![bad.to_string()]).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn too_many_files_become_folders_and_none_is_lost() {
        let files: Vec<String> = (0..200)
            .map(|n| format!("project_{}/src/part_{}/file_{n}.rs", n % 4, n % 40))
            .chain(["top.md".to_string()])
            .collect();
        let short = Paths::fitting(files.clone()).unwrap();
        assert!(size(&short.0) <= MAX_PATHS_BYTES);
        for f in &files {
            let named = |p: &str| p == f || (p.ends_with('/') && f.starts_with(p));
            assert!(short.iter().any(named), "{f}");
        }
        assert_eq!(Paths::try_from(Vec::from(short.clone())), Ok(short));
        assert!(Paths::try_from(files).is_err());
        let flat = (0..600).map(|n| format!("file_{n}.md"));
        assert_eq!(Paths::fitting(flat), None);
    }
}
