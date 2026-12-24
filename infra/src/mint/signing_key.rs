//! The merge gate's commit signing key (forge decision 0022): an Ed25519
//! SSH key pair. The private half goes only into the Worker that signs; the
//! public half goes to the job summary, for the accounts on each forge that
//! verify the gate's commits.

use super::Minter;
use crate::declared::Credential;
use anyhow::Context;
use forge_commit::sign::Signer;
use getrandom::SysRng;
use getrandom::rand_core::TryRng;

impl Minter<'_> {
    /// Makes the key when the Worker lacks it or its generation went up. A
    /// new key verifies only once its public half is on both accounts.
    pub(super) fn signing_key(&mut self, c: &Credential) -> anyhow::Result<()> {
        if !self.wanted(c) {
            return Ok(());
        }
        let mut seed = [0; 32];
        SysRng
            .try_fill_bytes(&mut seed)
            .context("reading random bytes for the signing key")?;
        let signer = Signer::from_seed(&seed);
        let name = c.secrets[0].clone();
        self.put(c, &name, &signer.to_secret())?;
        let public = signer.public_key();
        self.say(&format!("made {}; its public key: {public}", c.id))?;
        self.outcome.signing_keys.push((c.id.clone(), public));
        Ok(())
    }
}
