//! A product's data key pair (risk issue `encrypt-user-fields-with-our-key`,
//! `sparkhill/issues/blue-eel-consent-forms-own-key.md`): the same X-Wing
//! key as an authz key, made for the product name `<project>/data`, so its
//! recipient is never mistaken for, and never opens, the product's grants.
//! The private opening key goes only into the product's deploy secret; the
//! public recipient goes to the job summary, for an agent to commit at
//! `<project>/authz/data.pub` by PR.

use super::Minter;
use crate::declared::Credential;
use anyhow::Context;
use auth_sdk_authz::seal::OpeningKey;
use getrandom::SysRng;
use getrandom::rand_core::UnwrapErr;

/// The product name a data key is made for: `<project>/data`.
#[must_use]
pub fn product(project: &str) -> String {
    format!("{project}/data")
}

impl Minter<'_> {
    /// Makes the key pair when its secret is missing from a target. Never
    /// remade on purpose: a new key leaves everything it sealed unopenable
    /// until it is resealed (`rotation = "never"`, checked by the
    /// declarations).
    pub(super) fn data_key(&mut self, c: &Credential) -> anyhow::Result<()> {
        if !self.wanted(c) {
            return Ok(());
        }
        let project = c
            .project
            .as_deref()
            .context("a data key names its project")?;
        let key = OpeningKey::generate(&product(project), &mut UnwrapErr(SysRng))
            .with_context(|| format!("generating the {project} data key"))?;
        let name = c.secrets[0].clone();
        self.put(c, &name, &key.to_text())?;
        let recipient = key.recipient().to_text();
        self.say(&format!(
            "made the {project} data key; commit its public recipient at {project}/authz/data.pub:"
        ))?;
        for line in recipient.lines() {
            self.say(line)?;
        }
        self.outcome
            .data_recipients
            .push((project.to_string(), recipient));
        Ok(())
    }
}
