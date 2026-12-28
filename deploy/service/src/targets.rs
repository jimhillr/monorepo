//! Which targets there are and which files each is built from, so a
//! landing's changed files say what to deploy.
//!
//! The map comes in the `TARGET_MAP` var. Nobody writes the real one yet
//! (`deploy/docs/issues/deploy-phase-1-targets.md`):
//!
//! ```json
//! {"infra": {"paths": ["infra/"]},
//!  "operate/events": {"paths": ["operate/events/"], "after": ["infra"]}}
//! ```

use std::collections::BTreeMap;

use events_envelope::Paths;
use serde::Deserialize;

use crate::name::TargetName;

/// One target.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuiltFrom {
    /// The files it is built from; a folder ends in `/`.
    pub paths: Paths,
    /// The targets that go live first when one landing touches both.
    #[serde(default)]
    pub after: Vec<TargetName>,
}

/// Every target.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "BTreeMap<TargetName, BuiltFrom>")]
pub struct Targets(BTreeMap<TargetName, BuiltFrom>);

impl TryFrom<BTreeMap<TargetName, BuiltFrom>> for Targets {
    type Error = String;

    fn try_from(all: BTreeMap<TargetName, BuiltFrom>) -> Result<Self, String> {
        if all.is_empty() {
            return Err("there are no targets".into());
        }
        if let Some((name, _)) = all.iter().find(|(_, t)| t.paths.iter().next().is_none()) {
            return Err(format!("{name} is built from nothing"));
        }
        // Take away the targets that wait for nothing left, until none are:
        // what remains waits for itself, or for a target that isn't there.
        let mut left: Vec<_> = all.iter().collect();
        loop {
            let names: Vec<_> = left.iter().map(|(name, _)| *name).collect();
            let known = |t: &TargetName| all.contains_key(t) && !names.contains(&t);
            left.retain(|(_, target)| !target.after.iter().all(known));
            match left.first() {
                None => return Ok(Self(all)),
                Some((name, _)) if left.len() == names.len() => {
                    return Err(format!("{name} waits for a target that can't go first"));
                }
                Some(_) => {}
            }
        }
    }
}

/// Whether two paths can mean the same file.
fn meet(a: &str, b: &str) -> bool {
    let inside = |folder: &str, path: &str| folder.ends_with('/') && path.starts_with(folder);
    a == b || inside(a, b) || inside(b, a)
}

impl Targets {
    /// Reads the map.
    ///
    /// # Errors
    ///
    /// Why it doesn't hold: no targets, a target built from nothing, or one
    /// that could wait forever.
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| e.to_string())
    }

    /// The targets built from something in `changed`; all of them when the
    /// gate couldn't tell what changed.
    #[must_use]
    pub fn touched(&self, changed: Option<&Paths>) -> BTreeMap<&TargetName, &BuiltFrom> {
        let touches = |target: &BuiltFrom| {
            changed.is_none_or(|c| c.iter().any(|c| target.paths.iter().any(|p| meet(p, c))))
        };
        self.0.iter().filter(|(_, t)| touches(t)).collect()
    }
}
