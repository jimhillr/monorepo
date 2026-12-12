//! A product's authz key pair (`auth_sdk` decision 0001 item 5): the
//! private opening key goes only into the product's deploy secret, and the
//! public recipient goes to the job summary, for an agent to commit at
//! `<project>/authz/recipient.pub` by PR. The recipient isn't secret: it
//! only seals grants, which only the opening key opens.

use super::Minter;
use crate::declared::Credential;
use anyhow::Context;
use auth_sdk_authz::seal::OpeningKey;
use getrandom::SysRng;
use getrandom::rand_core::UnwrapErr;

impl Minter<'_> {
    /// Makes the key pair when its secret is missing from a target. Never
    /// remade on purpose: a new key leaves every sealed grant unopenable
    /// until they are resealed (`rotation = "never"`, checked by the
    /// declarations).
    pub(super) fn authz_key(&mut self, c: &Credential) -> anyhow::Result<()> {
        if !self.wanted(c) {
            return Ok(());
        }
        let project = c
            .project
            .as_deref()
            .context("an authz key names its project")?;
        let key = OpeningKey::generate(project, &mut UnwrapErr(SysRng))
            .with_context(|| format!("generating the {project} authz key"))?;
        let name = c.secrets[0].clone();
        self.put(c, &name, &key.to_text())?;
        let recipient = key.recipient().to_text();
        self.say(&format!(
            "made the {project} authz key; commit its public recipient at {project}/authz/recipient.pub:"
        ))?;
        for line in recipient.lines() {
            self.say(line)?;
        }
        self.outcome
            .recipients
            .push((project.to_string(), recipient));
        Ok(())
    }
}
