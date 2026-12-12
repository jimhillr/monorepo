//! The tenant's multi-factor sign-in methods in the `auth0` stack.
//!
//! The Post-Login Action in `auth0.rs` asks for a second factor on every
//! management sign-in and for every manager role, but Auth0 can only ask
//! for a factor the tenant has turned on. With none on, the management
//! sign-in loops (Blue Eel management app, 2026-12-12). So: one-time
//! passwords from an authenticator app, security keys and device
//! biometrics (passkey-style WebAuthn, phishing resistant), and recovery
//! codes so a lost phone isn't a locked account. Nothing that bills (SMS,
//! voice, push through Guardian, Duo) and no email codes, which are only as
//! strong as the inbox. The tenant-wide policy is `never`: only the Action
//! decides who must use a second factor, so everyday sign-in stays one step.

use crate::tfschema::auth0::{
    BuildGuardian, BuildGuardian_WebauthnPlatform, BuildGuardian_WebauthnRoaming,
};

/// Auth0's tenant-wide MFA policy. `never` leaves the choice to Actions.
pub const POLICY: &str = "never";

/// Add the tenant's MFA factors.
pub fn add(stack: &mut terrars::Stack) {
    BuildGuardian {
        tf_id: "jimhillr".into(),
        policy: POLICY.into(),
    }
    .build(stack)
    .set_otp(true)
    .set_recovery_code(true)
    .set_webauthn_roaming(vec![
        BuildGuardian_WebauthnRoaming {
            enabled: true.into(),
        }
        .build()
        .set_user_verification("required"),
    ])
    .set_webauthn_platform(vec![
        BuildGuardian_WebauthnPlatform {
            enabled: true.into(),
        }
        .build(),
    ])
    .set_prevent_destroy(true);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    fn guardian() -> anyhow::Result<serde_json::Value> {
        let synth = crate::stacks::auth0::synth(&[], &[])?;
        Ok(synth.json["resource"]["auth0_guardian"]["jimhillr"].clone())
    }

    #[test]
    fn free_phishing_resistant_factors_are_on() -> anyhow::Result<()> {
        let g = guardian()?;
        assert_eq!(g["policy"], "never");
        assert_eq!(g["otp"], true);
        assert_eq!(g["recovery_code"], true);
        assert_eq!(g["webauthn_roaming"][0]["enabled"], true);
        assert_eq!(g["webauthn_roaming"][0]["user_verification"], "required");
        assert_eq!(g["webauthn_platform"][0]["enabled"], true);
        assert_eq!(g["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn nothing_that_bills_or_leans_on_email_is_on() -> anyhow::Result<()> {
        let g = guardian()?;
        for absent in ["phone", "push", "duo", "email"] {
            assert!(
                g.get(absent).is_none() || g[absent] == json!(false),
                "{absent} should be off"
            );
        }
        Ok(())
    }
}
