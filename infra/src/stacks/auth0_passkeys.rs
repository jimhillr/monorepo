//! Passkey sign-in in the `auth0` stack (auth_sdk issue
//! `second-factor-on-auth0-free.md`).
//!
//! Auth0's Free plan includes no MFA factor (`auth0_mfa.rs`), but a
//! passkey is a sign-in method of the database connection, not a factor,
//! and it is free (Jim, 2026-12-15: "It appears passkeys are free"). So
//! the `Username-Password-Authentication` connection, which every jimhillr
//! app signs in with, is imported here and offers a passkey beside the
//! password: people who have one sign in with it, and Auth0 offers to make
//! one after a password sign-in. A passkey is bound to the domain that
//! made it, which is ours (`account.jimhillr.com`), so passkeys keep
//! working if we leave Auth0's own domain.
//!
//! Auth0 offers passkeys only on the identifier-first Universal Login
//! page (email first, then the passkey or password), so the tenant's
//! prompt settings are set here too. `webauthn_platform_first_factor` is
//! left alone: it needs a paid MFA factor and is not a passkey.
//!
//! **The whole `options` block is written on every update**: the provider
//! sends it to Auth0, which replaces the stored options wholesale. So
//! every option the connection uses is set here, at Auth0's defaults for
//! a database connection, with brute-force protection on (free; cahokia issue
//! `auth0-public-sign-up-collects-accounts.md`). The password dictionary,
//! personal-info check, password history and custom length are Auth0's
//! paid "password-advanced-options" (Infra Apply run 49679478128 answered
//! 403 "Subscription missing entitlement"), so they stay unset and
//! IAC-003 fails a plan that sets one. A plan that changes any
//! other option means the live connection differs from these; read the
//! plan before applying.
//!
//! Plans can't read these options (`plan_rules`), so a line removed here
//! would never be applied. To stop using an option, set it to Auth0's
//! default; the test `no_option_is_dropped` holds the list.
//!
//! The import ID comes from the `auth0_connection` data source, looked up
//! by name, so no connection ID is written into the repo. The connection
//! keeps no secret: it has no custom database scripts or configuration.

use crate::synth::Synth;
use crate::tfschema::auth0::{
    BuildConnection, BuildConnection_Options, BuildConnection_Options_AuthenticationMethods,
    BuildConnection_Options_AuthenticationMethods_Passkey,
    BuildConnection_Options_AuthenticationMethods_Password, BuildConnection_Options_Mfa,
    BuildConnection_Options_PasskeyOptions, BuildDataConnection, BuildPrompt,
};
use terrars::Referable;

/// The tenant's database connection, made with the tenant.
pub const CONNECTION_NAME: &str = "Username-Password-Authentication";

/// Whether the connection offers passkeys. One constant turns them off.
pub const PASSKEYS_ON: bool = true;

/// The data source that finds the connection by name.
const LOOKUP_ID: &str = "username_password";

/// Import the database connection with passkeys on, and set the sign-in
/// page to identifier first, which passkeys need.
pub fn add(stack: &mut terrars::Stack, synth: &mut Synth) {
    let lookup = BuildDataConnection {
        tf_id: LOOKUP_ID.into(),
    }
    .build(stack);
    lookup.set_name(CONNECTION_NAME);
    // OpenTofu reads the data source during the plan, so the ID is known
    // when the import runs.
    let id = format!("${{data.auth0_connection.{LOOKUP_ID}.id}}");

    let connection = BuildConnection {
        tf_id: "username_password".into(),
        name: CONNECTION_NAME.into(),
        strategy: "auth0".into(),
    }
    .build(stack)
    .set_options(vec![options()])
    // Deleting it would delete every jimhillr account (infra decision 0003).
    .set_prevent_destroy(true);
    synth.import(connection.extract_ref(), &id);

    BuildPrompt {
        tf_id: "jimhillr".into(),
    }
    .build(stack)
    .set_universal_login_experience("new")
    .set_identifier_first(PASSKEYS_ON);
}

fn options() -> crate::tfschema::auth0::Connection_Options {
    BuildConnection_Options {}
        .build()
        .set_strategy_version(2.0)
        .set_password_policy("good")
        .set_brute_force_protection(true)
        .set_disable_signup(false)
        .set_disable_self_service_change_password(false)
        .set_requires_username(false)
        .set_import_mode(false)
        // Lets the MFA Action ask for a factor once the plan has one; asks
        // for nothing on its own.
        .set_mfa(vec![
            BuildConnection_Options_Mfa {}
                .build()
                .set_active(true)
                .set_return_enroll_settings(true),
        ])
        .set_authentication_methods(vec![
            BuildConnection_Options_AuthenticationMethods {}
                .build()
                .set_password(vec![
                    BuildConnection_Options_AuthenticationMethods_Password {}
                        .build()
                        .set_enabled(true),
                ])
                .set_passkey(vec![
                    BuildConnection_Options_AuthenticationMethods_Passkey {}
                        .build()
                        .set_enabled(PASSKEYS_ON),
                ]),
            // No `phone_otp` or `email_otp`: Auth0 refuses both on this
            // connection (400 "email_otp is not allowed", Infra Apply run
            // 50465058218), and texts cost money (IAC-003 fails phone_otp).
        ])
        .set_passkey_options(vec![
            BuildConnection_Options_PasskeyOptions {}
                .build()
                // Ask with the passkey button and the browser's autofill.
                .set_challenge_ui("both")
                // Offer a passkey on this device after a phone's passkey.
                .set_local_enrollment_enabled(true)
                // Offer to make one after a password sign-in.
                .set_progressive_enrollment_enabled(true),
        ])
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    fn synth() -> anyhow::Result<Value> {
        Ok(crate::stacks::auth0::synth(&[], &[], &[])?.json)
    }

    #[test]
    fn connection_offers_passkeys_and_passwords_only() -> anyhow::Result<()> {
        let json = synth()?;
        let c = &json["resource"]["auth0_connection"]["username_password"];
        assert_eq!(c["name"], "Username-Password-Authentication");
        assert_eq!(c["strategy"], "auth0");
        let methods = &c["options"][0]["authentication_methods"][0];
        assert_eq!(methods["passkey"][0]["enabled"], true);
        assert_eq!(methods["password"][0]["enabled"], true);
        assert!(methods.get("phone_otp").is_none());
        assert!(methods.get("email_otp").is_none());
        assert_eq!(c["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn every_option_auth0_would_reset_is_set() -> anyhow::Result<()> {
        let json = synth()?;
        let o = &json["resource"]["auth0_connection"]["username_password"]["options"][0];
        assert_eq!(o["brute_force_protection"], true);
        assert_eq!(o["password_policy"], "good");
        assert_eq!(o["strategy_version"], 2.0);
        for paid in [
            "password_dictionary",
            "password_no_personal_info",
            "password_history",
            "password_complexity_options",
        ] {
            assert!(o.get(paid).is_none(), "{paid} is paid on Auth0 Free");
        }
        assert_eq!(
            o["passkey_options"][0]["progressive_enrollment_enabled"],
            true
        );
        assert!(o.get("configuration").is_none(), "no secret in state");
        Ok(())
    }

    #[test]
    fn no_option_is_dropped() -> anyhow::Result<()> {
        let json = synth()?;
        let options =
            json["resource"]["auth0_connection"]["username_password"]["options"][0].as_object();
        let names: Vec<&str> = options
            .into_iter()
            .flatten()
            .map(|(name, _)| name.as_str())
            .filter(|name| *name != "dynamic")
            .collect();
        assert_eq!(
            names,
            [
                "authentication_methods",
                "brute_force_protection",
                "disable_self_service_change_password",
                "disable_signup",
                "import_mode",
                "mfa",
                "passkey_options",
                "password_policy",
                "requires_username",
                "strategy_version",
            ],
            "set an option to Auth0's default instead of removing it"
        );
        Ok(())
    }

    #[test]
    fn connection_is_imported_by_name_lookup() -> anyhow::Result<()> {
        let json = synth()?;
        assert_eq!(
            json["data"]["auth0_connection"]["username_password"]["name"],
            "Username-Password-Authentication"
        );
        let imports = json["import"].as_array().cloned().unwrap_or_default();
        assert!(imports.contains(&json!({
            "id": "${data.auth0_connection.username_password.id}",
            "to": "auth0_connection.username_password"
        })));
        Ok(())
    }

    #[test]
    fn sign_in_page_is_identifier_first_without_paid_factors() -> anyhow::Result<()> {
        let json = synth()?;
        let prompt = &json["resource"]["auth0_prompt"]["jimhillr"];
        assert_eq!(prompt["identifier_first"], true);
        assert_eq!(prompt["universal_login_experience"], "new");
        assert!(prompt.get("webauthn_platform_first_factor").is_none());
        // Passkeys come with no MFA factor: the guardian stays all off.
        let g = &json["resource"]["auth0_guardian"]["jimhillr"];
        assert_eq!(g["webauthn_platform"][0]["enabled"], false);
        assert_eq!(g["webauthn_roaming"][0]["enabled"], false);
        assert_eq!(g["otp"], false);
        Ok(())
    }
}
