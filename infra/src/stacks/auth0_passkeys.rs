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
//! a database connection, with brute-force protection, the password
//! dictionary and the personal-info check on (all free; cahokia issue
//! `auth0-public-sign-up-collects-accounts.md`). A plan that changes any
//! other option means the live connection differs from these; read the
//! plan before applying.
//!
//! The import ID comes from the `auth0_connection` data source, looked up
//! by name, so no connection ID is written into the repo. The connection
//! keeps no secret: it has no custom database scripts or configuration.

use crate::synth::Synth;
use crate::tfschema::auth0::{
    BuildConnection, BuildConnection_Options, BuildConnection_Options_AuthenticationMethods,
    BuildConnection_Options_AuthenticationMethods_EmailOtp,
    BuildConnection_Options_AuthenticationMethods_Passkey,
    BuildConnection_Options_AuthenticationMethods_Password,
    BuildConnection_Options_AuthenticationMethods_PhoneOtp, BuildConnection_Options_Mfa,
    BuildConnection_Options_PasskeyOptions, BuildConnection_Options_PasswordComplexityOptions,
    BuildConnection_Options_PasswordDictionary, BuildConnection_Options_PasswordNoPersonalInfo,
    BuildDataConnection, BuildPrompt,
};
use terrars::Referable;

/// The tenant's database connection, made with the tenant.
pub const CONNECTION_NAME: &str = "Username-Password-Authentication";

/// Whether the connection offers passkeys. One constant turns them off.
pub const PASSKEYS_ON: bool = true;

/// Auth0's default password length for the `good` policy.
const PASSWORD_MIN_LENGTH: f64 = 8.0;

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
        .set_password_complexity_options(vec![
            BuildConnection_Options_PasswordComplexityOptions {}
                .build()
                .set_min_length(PASSWORD_MIN_LENGTH),
        ])
        .set_password_dictionary(vec![
            BuildConnection_Options_PasswordDictionary {}
                .build()
                .set_enable(true),
        ])
        .set_password_no_personal_info(vec![
            BuildConnection_Options_PasswordNoPersonalInfo {}
                .build()
                .set_enable(true),
        ])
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
                ])
                // Codes by text cost money per message; codes by email are
                // not wanted while passwords and passkeys cover sign-in.
                .set_phone_otp(vec![
                    BuildConnection_Options_AuthenticationMethods_PhoneOtp {}
                        .build()
                        .set_enabled(false),
                ])
                .set_email_otp(vec![
                    BuildConnection_Options_AuthenticationMethods_EmailOtp {}
                        .build()
                        .set_enabled(false),
                ]),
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
        Ok(crate::stacks::auth0::synth(&[], &[])?.json)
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
        assert_eq!(methods["phone_otp"][0]["enabled"], false);
        assert_eq!(methods["email_otp"][0]["enabled"], false);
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
        assert_eq!(o["password_dictionary"][0]["enable"], true);
        assert_eq!(o["password_no_personal_info"][0]["enable"], true);
        assert_eq!(o["password_complexity_options"][0]["min_length"], 8.0);
        assert_eq!(
            o["passkey_options"][0]["progressive_enrollment_enabled"],
            true
        );
        assert!(o.get("configuration").is_none(), "no secret in state");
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
