//! `mint = "copy"`: a value the workflow already holds, written into the one
//! Worker whose job needs it. The state passphrase encrypts the state and a
//! GitHub App's key is made by a person, so neither can be made anew for a
//! job. A copy is written on every run, so it follows its source, and one
//! the workflow wasn't given is left alone: nothing here ever makes or
//! replaces the source.

use super::Minter;
use crate::declared::{Credential, Declarations, Mint};
use std::collections::BTreeMap;

/// The value of every name a `copy` credential lists, from the environment;
/// one that is unset or empty is left out.
pub fn values(
    declared: &Declarations,
    env: &dyn Fn(&str) -> Option<String>,
) -> BTreeMap<String, String> {
    declared
        .credential
        .iter()
        .filter(|c| c.mint == Mint::Copy)
        .flat_map(Credential::stored_names)
        .filter_map(|name| Some((name.clone(), env(name).filter(|v| !v.is_empty())?)))
        .collect()
}

/// Write each value of `c` into its Worker, or all of none: half a
/// credential is no use to its job.
pub fn copy(m: &mut Minter, c: &Credential) -> anyhow::Result<()> {
    let names: Vec<String> = c.stored_names().cloned().collect();
    let missing: Vec<&str> = names
        .iter()
        .filter(|n| !m.settings.copies.contains_key(*n))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        let missing = missing.join(" ");
        m.say(&format!(
            "skipped {}: the workflow wasn't given {missing}",
            c.id
        ))?;
        let row = format!("skipped: the workflow wasn't given {missing}");
        m.outcome.rows.push((c.id.clone(), row));
        return Ok(());
    }
    for name in names {
        let value = m.settings.copies[&name].clone();
        m.put(c, &name, &value)?;
    }
    Ok(())
}
