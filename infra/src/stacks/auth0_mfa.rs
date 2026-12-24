//! The tenant's multi-factor sign-in methods in the `auth0` stack.
//!
//! **Off: the tenant is on Auth0's Free plan, which includes no MFA
//! factor** (Jim, 2026-12-15: "You have added feature not in my
//! subscription", with Auth0's usage page showing Enterprise MFA "1 of 0"
//! and Pro MFA "1 Users", both "not included in your subscription").
//! Auth0 meters WebAuthn (security keys, device biometrics) and email or
//! SMS codes as Enterprise MFA, and authenticator-app codes as Pro MFA, so
//! every factor this stack turned on (2026-12-12) was a paid feature.
//!
//! So every factor is off and the MFA Action in `auth0.rs` asks for none
//! while [`MFA_ON`] is false. The resource stays (with `prevent_destroy`),
//! so turning MFA back on after a plan change is one constant. The guard
//! (IAC-003, `paid_auth0_factors` in `guard.rs`) fails any plan that turns
//! a factor on while `standards/radar/limits.toml` budgets none.

use crate::tfschema::auth0::{
    BuildGuardian, BuildGuardian_WebauthnPlatform, BuildGuardian_WebauthnRoaming,
};

/// Auth0's tenant-wide MFA policy. `never` leaves the choice to Actions.
pub const POLICY: &str = "never";

/// Whether the tenant offers second factors and the MFA Action asks for
/// one. False on Auth0's Free plan, which includes none.
pub const MFA_ON: bool = false;

/// Add the tenant's MFA factors: every one off unless [`MFA_ON`].
pub fn add(stack: &mut terrars::Stack) {
    let mut roaming = BuildGuardian_WebauthnRoaming {
        enabled: MFA_ON.into(),
    }
    .build();
    // Auth0 has no such setting while the factor is off, so asking for one
    // was a change on every plan.
    if MFA_ON {
        roaming = roaming.set_user_verification("required");
    }
    BuildGuardian {
        tf_id: "jimhillr".into(),
        policy: POLICY.into(),
    }
    .build(stack)
    .set_otp(MFA_ON)
    .set_recovery_code(MFA_ON)
    .set_webauthn_roaming(vec![roaming])
    .set_webauthn_platform(vec![
        BuildGuardian_WebauthnPlatform {
            enabled: MFA_ON.into(),
        }
        .build(),
    ])
    .set_prevent_destroy(true);
}

#[cfg(test)]
mod tests {
    use super::MFA_ON;
    use serde_json::json;

    fn guardian() -> anyhow::Result<serde_json::Value> {
        let synth = crate::stacks::auth0::synth(&[], &[], &[])?;
        Ok(synth.json["resource"]["auth0_guardian"]["jimhillr"].clone())
    }

    #[test]
    fn no_factor_is_on_while_the_plan_includes_none() -> anyhow::Result<()> {
        const { assert!(!MFA_ON, "Auth0 Free includes no MFA factor") };
        let g = guardian()?;
        assert_eq!(g["policy"], "never");
        assert_eq!(g["otp"], false);
        assert_eq!(g["recovery_code"], false);
        assert_eq!(g["webauthn_roaming"][0]["enabled"], false);
        assert!(g["webauthn_roaming"][0].get("user_verification").is_none());
        assert_eq!(g["webauthn_platform"][0]["enabled"], false);
        assert_eq!(g["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn no_other_factor_is_set() -> anyhow::Result<()> {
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
