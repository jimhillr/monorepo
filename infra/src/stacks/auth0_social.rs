//! Social sign-in in the `auth0` stack: off.
//!
//! The tenant had Google and Apple sign-in on Auth0's developer keys, which
//! Auth0 says must never be used in production. Jim chose on 2026-12-12 to
//! turn both off rather than register our own OAuth clients (Google Cloud,
//! or Apple's developer program at $99 a year), so the jimhillr account
//! signs in with a password (and the MFA factors in `auth0_mfa.rs`).
//!
//! Turning a connection off means no application may use it: its enabled
//! clients are set to none. The connection itself stays (IaC never
//! deletes, decision 0007 item 8), so it can come back with our own keys.
//!
//! The connections are looked up by name with a data source, whose state
//! holds the connection's options. On developer keys those hold no
//! secret. Before any connection gets our own keys, replace the lookup
//! with a fixed connection ID, so its client secret never enters state.

use crate::synth::Synth;
use crate::tfschema::auth0::BuildConnectionClients;
use serde_json::json;

/// The social connections that are off, by Auth0 connection name.
pub const OFF: &[&str] = &["google-oauth2", "apple"];

/// Whether `infra-read` holds `read:connections` yet. The lookup by name
/// reads the connections at plan time, so every plan fails until an Infra
/// Mint run after this scope landed (2026-12-12). Flip to `true` in a PR
/// once it has run.
pub const READ_SCOPE_MINTED: bool = false;

/// Turn every connection in [`OFF`] off for every application, once
/// [`READ_SCOPE_MINTED`].
pub fn add(stack: &mut terrars::Stack, synth: &mut Synth) {
    if READ_SCOPE_MINTED {
        add_off(stack, synth);
    }
}

fn add_off(stack: &mut terrars::Stack, synth: &mut Synth) {
    for name in OFF {
        let local = name.replace('-', "_");
        let address = synth.data("auth0_connection", &local, json!({ "name": name }));
        let id: terrars::PrimExpr<String> = terrars::Ref::new(stack.shared.clone(), address);
        BuildConnectionClients {
            tf_id: format!("{local}_off"),
            connection_id: id.into(),
            enabled_clients: Vec::<terrars::PrimField<String>>::new().into(),
        }
        .build(stack)
        .set_prevent_destroy(true);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn google_and_apple_have_no_clients() -> anyhow::Result<()> {
        let mut stack = terrars::BuildStack {}.build();
        let mut synth = crate::synth::Synth::new("t");
        super::add_off(&mut stack, &mut synth);
        let synth = synth.finish(&stack)?;
        for (local, name) in [("google_oauth2", "google-oauth2"), ("apple", "apple")] {
            assert_eq!(
                synth.json["data"]["auth0_connection"][local],
                json!({ "name": name })
            );
            let off = &synth.json["resource"]["auth0_connection_clients"][format!("{local}_off")];
            assert_eq!(
                off["connection_id"],
                format!("${{data.auth0_connection.{local}.id}}")
            );
            assert_eq!(off["enabled_clients"], json!([]));
            assert_eq!(off["lifecycle"]["prevent_destroy"], true);
        }
        Ok(())
    }
}
