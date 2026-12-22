//! The `cloudflare` stack: account settings for our Pages projects and
//! Cloudflare Zero Trust Access applications for internal Workers.
//!
//! Wrangler still creates the Pages projects and Workers and deploys their
//! content (`free-tiers.sh` guards how many). This stack manages:
//! - Web Analytics on each production Pages site (not auto-installed:
//!   Cloudflare allows that only on proxied zone hostnames, so each app adds
//!   the beacon script itself).
//! - Cloudflare Zero Trust Access self-hosted applications and policies for
//!   internal tools (starting with `pane`), restricting access to members of
//!   this Cloudflare account (`cloudflare_account_member`) so no personal email
//!   enters git, with a path-scoped Bypass application for `/version.json`
//!   (deploy decision 0002) and outputs for `ACCESS_TEAM` and `ACCESS_AUD`.
//! - Each zone's DNS records, Pages and Workers custom domains, redirect
//!   rules and TLS settings, listed in `zones.rs`.
//! - The domains that send mail through Cloudflare Email Service
//!   (`email_sending.rs`) and Cloudflare's own billing alert
//!   (`billing_alert.rs`).
//! - Email Routing, which forwards our public addresses such as
//!   privacy@jimhillr.com to the account's member (`email_routing.rs`).
//!
//! The account ID comes from the `cloudflare_account_id` variable
//! (`TF_VAR_cloudflare_account_id`, from the `CLOUDFLARE_ACCOUNT_ID` secret)
//! and the token from `CLOUDFLARE_API_TOKEN`, never from this code.

use super::{billing_alert, email_routing, email_sending, zones};
use crate::constructs::{AccessApp, WebApp};
use crate::synth::Synth;
use crate::tfschema::cloudflare::{
    BuildProviderCloudflare, BuildWebAnalyticsSite, BuildZeroTrustAccessApplication,
    BuildZeroTrustAccessApplication_Destinations, BuildZeroTrustAccessApplication_Policies,
    BuildZeroTrustAccessPolicy, BuildZeroTrustAccessPolicy_Include,
    BuildZeroTrustAccessPolicy_Include_CloudflareAccountMember,
    BuildZeroTrustAccessPolicy_Include_Everyone,
};
use terrars::{BuildOutput, BuildStack, BuildVariable, Referable, Variable};

/// The stack's name, which is also its directory under `out/`.
pub const NAME: &str = "cloudflare";

/// Synthesize the stack for these web apps and Zero Trust Access applications.
pub fn synth(apps: &[WebApp], access_apps: &[AccessApp]) -> anyhow::Result<Synth> {
    let mut stack = BuildStack {}.build();
    stack.set_command("tofu");
    BuildProviderCloudflare {}.build(&mut stack);
    let account_id: Variable<String> = BuildVariable {
        tf_id: "cloudflare_account_id".into(),
    }
    .build(&mut stack);
    for app in apps.iter().filter(|a| a.web_analytics) {
        BuildWebAnalyticsSite {
            tf_id: app.project.clone(),
            account_id: (&account_id).into(),
        }
        .build(&mut stack)
        // The `pages.dev` host, even after the site moves to its own
        // host: changing a site's host replaces it and its beacon token.
        .set_host(app.pages_host())
        // Off: Cloudflare injects the beacon itself only on hostnames
        // proxied through a zone in the account, and refuses
        // `auto_install` (`autoInstallInvalid`) for a bare `*.pages.dev`
        // host. Each app loads the beacon with its site token instead.
        .set_auto_install(false)
        // Holds analytics history: never deleted by IaC (infra decision 0003).
        .set_prevent_destroy(true);
    }

    let mut synth = Synth::new(NAME);
    // Each host an Access application covers, with that application, so a
    // Worker host is never served before Access guards it.
    let mut guards = Vec::new();
    for access in access_apps {
        let app = add_access_app(&mut stack, &mut synth, &account_id, access);
        guards.extend(
            access
                .hosts()
                .into_iter()
                .map(|host| zones::Guard::new(host, &app)),
        );
        add_bypass_app(&mut stack, &account_id, access);
    }

    zones::add_all(&mut stack, &mut synth, &account_id, &guards);
    email_sending::add_all(&mut stack);
    let member = billing_alert::add(&mut stack, &account_id);
    email_routing::add_all(&mut stack, &account_id, &member);

    synth.finish(&stack)
}

fn add_access_app(
    stack: &mut terrars::Stack,
    synth: &mut Synth,
    account_id: &Variable<String>,
    access: &AccessApp,
) -> String {
    let allow_policy = BuildZeroTrustAccessPolicy {
        tf_id: format!("{}_allow", access.project),
        account_id: account_id.into(),
        decision: "allow".into(),
        name: format!("{} allow account members", access.name).into(),
    }
    .build(stack)
    .set_include(vec![
        BuildZeroTrustAccessPolicy_Include {}
            .build()
            .set_cloudflare_account_member(
                BuildZeroTrustAccessPolicy_Include_CloudflareAccountMember {}
                    .build()
                    .set_account_id(account_id),
            ),
    ])
    .set_prevent_destroy(true);

    let uris = access.protected_uris();
    let destinations = uris
        .iter()
        .map(|uri| {
            BuildZeroTrustAccessApplication_Destinations {}
                .build()
                .set_type("public")
                .set_uri(uri.as_str())
        })
        .collect::<Vec<_>>();
    let app = BuildZeroTrustAccessApplication {
        tf_id: access.project.clone(),
    }
    .build(stack)
    .set_account_id(account_id)
    .set_name(access.name.as_str())
    .set_type("self_hosted")
    .set_domain(uris.first().map_or(access.domain.as_str(), String::as_str))
    .set_destinations(destinations)
    .set_session_duration(access.session_duration.as_str())
    .set_app_launcher_visible(true)
    .set_http_only_cookie_attribute(true)
    .set_same_site_cookie_attribute("lax")
    .set_enable_binding_cookie(true)
    .set_policies(vec![
        BuildZeroTrustAccessApplication_Policies {}
            .build()
            .set_id(allow_policy.id())
            .set_precedence(1.0),
    ])
    .set_prevent_destroy(true);
    if let Some(id) = &access.existing {
        synth.import(
            app.extract_ref(),
            &format!("accounts/${{var.cloudflare_account_id}}/{id}"),
        );
    }

    BuildOutput {
        tf_id: format!("{}_access_aud", access.project),
        value: app.aud().into(),
    }
    .build(stack);

    BuildOutput {
        tf_id: format!("{}_access_team", access.project),
        value: access.team.as_str().into(),
    }
    .build(stack);
    app.extract_ref()
}

fn add_bypass_app(stack: &mut terrars::Stack, account_id: &Variable<String>, access: &AccessApp) {
    let bypass_uris = access.bypass_uris();
    let Some(primary_bypass_uri) = bypass_uris.first() else {
        return;
    };
    let bypass_policy = BuildZeroTrustAccessPolicy {
        tf_id: format!("{}_bypass", access.project),
        account_id: account_id.into(),
        decision: "bypass".into(),
        name: format!("{} public bypass", access.name).into(),
    }
    .build(stack)
    .set_include(vec![
        BuildZeroTrustAccessPolicy_Include {}
            .build()
            .set_everyone(BuildZeroTrustAccessPolicy_Include_Everyone {}.build()),
    ])
    .set_prevent_destroy(true);

    let destinations = bypass_uris
        .iter()
        .map(|uri| {
            BuildZeroTrustAccessApplication_Destinations {}
                .build()
                .set_type("public")
                .set_uri(uri.as_str())
        })
        .collect::<Vec<_>>();

    BuildZeroTrustAccessApplication {
        tf_id: format!("{}_bypass", access.project),
    }
    .build(stack)
    .set_account_id(account_id)
    .set_name(format!("{} bypass", access.name))
    .set_type("self_hosted")
    .set_domain(primary_bypass_uri.as_str())
    .set_destinations(destinations)
    .set_app_launcher_visible(false)
    .set_policies(vec![
        BuildZeroTrustAccessApplication_Policies {}
            .build()
            .set_id(bypass_policy.id())
            .set_precedence(1.0),
    ])
    .set_prevent_destroy(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pane_access() -> AccessApp {
        AccessApp::new(
            "pane",
            "jimhillr-pane",
            "jimhillr-pane.jim-hill-r.workers.dev",
            "jimhillr",
        )
        .bypass_path("/version.json")
    }

    #[test]
    fn web_analytics_is_on_for_each_production_host() -> anyhow::Result<()> {
        let apps = [
            WebApp::new("cookbook").web_analytics(),
            WebApp::new("bear_down").web_analytics(),
            WebApp::new("quiet"),
        ];
        let synth = synth(&apps, &[])?;
        let sites = &synth.json["resource"]["cloudflare_web_analytics_site"];
        assert_eq!(sites["cookbook"]["host"], "jimhillr-cookbook.pages.dev");
        assert_eq!(sites["bear_down"]["host"], "jimhillr-bear-down.pages.dev");
        // Cloudflare refuses auto_install for a `*.pages.dev` host.
        assert_eq!(sites["cookbook"]["auto_install"], false);
        assert_eq!(sites["bear_down"]["auto_install"], false);
        assert_eq!(
            sites["cookbook"]["account_id"],
            "${var.cloudflare_account_id}"
        );
        assert_eq!(sites["cookbook"]["lifecycle"]["prevent_destroy"], true);
        assert!(sites.get("quiet").is_none());
        Ok(())
    }

    #[test]
    fn access_app_synthesizes_allow_policy() -> anyhow::Result<()> {
        let synth = synth(&[], &[pane_access()])?;
        let allow = &synth.json["resource"]["cloudflare_zero_trust_access_policy"]["pane_allow"];
        assert_eq!(allow["account_id"], "${var.cloudflare_account_id}");
        assert_eq!(allow["decision"], "allow");
        assert_eq!(
            allow["include"],
            serde_json::json!([{
                "cloudflare_account_member": {
                    "account_id": "${var.cloudflare_account_id}"
                }
            }])
        );
        assert_eq!(allow["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn access_app_synthesizes_application_and_outputs() -> anyhow::Result<()> {
        let synth = synth(&[], &[pane_access()])?;
        let pane = &synth.json["resource"]["cloudflare_zero_trust_access_application"]["pane"];
        assert_eq!(pane["account_id"], "${var.cloudflare_account_id}");
        assert_eq!(pane["name"], "jimhillr-pane");
        assert_eq!(pane["type"], "self_hosted");
        assert_eq!(pane["domain"], "jimhillr-pane.jim-hill-r.workers.dev");
        assert_eq!(pane["session_duration"], "24h");
        assert_eq!(pane["http_only_cookie_attribute"], true);
        assert_eq!(pane["same_site_cookie_attribute"], "lax");
        assert_eq!(pane["enable_binding_cookie"], true);
        assert_eq!(
            pane["policies"],
            serde_json::json!([{
                "id": "${cloudflare_zero_trust_access_policy.pane_allow.id}",
                "precedence": 1.0
            }])
        );
        assert_eq!(pane["lifecycle"]["prevent_destroy"], true);

        let outputs = &synth.json["output"];
        assert_eq!(
            outputs["pane_access_aud"]["value"],
            "${cloudflare_zero_trust_access_application.pane.aud}"
        );
        assert_eq!(outputs["pane_access_team"]["value"], "jimhillr");
        Ok(())
    }

    #[test]
    fn access_app_synthesizes_bypass_app_for_version_json() -> anyhow::Result<()> {
        let synth = synth(&[], &[pane_access()])?;
        let bypass_policy =
            &synth.json["resource"]["cloudflare_zero_trust_access_policy"]["pane_bypass"];
        assert_eq!(bypass_policy["decision"], "bypass");
        assert_eq!(
            bypass_policy["include"],
            serde_json::json!([{"everyone": {}}])
        );
        assert_eq!(bypass_policy["lifecycle"]["prevent_destroy"], true);

        let pane_bypass =
            &synth.json["resource"]["cloudflare_zero_trust_access_application"]["pane_bypass"];
        assert_eq!(pane_bypass["type"], "self_hosted");
        assert_eq!(
            pane_bypass["domain"],
            "jimhillr-pane.jim-hill-r.workers.dev/version.json"
        );
        assert_eq!(
            pane_bypass["destinations"],
            serde_json::json!([{
                "type": "public",
                "uri": "jimhillr-pane.jim-hill-r.workers.dev/version.json"
            }])
        );
        assert_eq!(pane_bypass["app_launcher_visible"], false);
        assert_eq!(
            pane_bypass["policies"],
            serde_json::json!([{
                "id": "${cloudflare_zero_trust_access_policy.pane_bypass.id}",
                "precedence": 1.0
            }])
        );
        assert_eq!(pane_bypass["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn path_scoped_access_app_protects_each_path() -> anyhow::Result<()> {
        let merger = AccessApp::new(
            "forge_merger",
            "jimhillr-forge-merger",
            "merger.example.workers.dev",
            "jimhillr",
        )
        .protect_path("/v1/coordinator")
        .protect_path("/v1/parity");
        let synth = synth(&[], &[merger])?;
        let app =
            &synth.json["resource"]["cloudflare_zero_trust_access_application"]["forge_merger"];
        assert_eq!(app["domain"], "merger.example.workers.dev/v1/coordinator");
        assert_eq!(
            app["destinations"],
            serde_json::json!([
                {"type": "public", "uri": "merger.example.workers.dev/v1/coordinator"},
                {"type": "public", "uri": "merger.example.workers.dev/v1/parity"}
            ])
        );
        Ok(())
    }

    #[test]
    fn hand_made_access_app_is_imported() -> anyhow::Result<()> {
        let admin = AccessApp::new(
            "secrets_admin",
            "admin",
            "s.example.workers.dev",
            "jimhillr",
        )
        .protect_path("/admin")
        .import("abc-123");
        let synth = synth(&[], &[admin])?;
        let imports = synth.json["import"].as_array().cloned().unwrap_or_default();
        assert!(imports.contains(&serde_json::json!({
            "to": "cloudflare_zero_trust_access_application.secrets_admin",
            "id": "accounts/${var.cloudflare_account_id}/abc-123"
        })));
        Ok(())
    }

    #[test]
    fn account_id_is_a_variable_not_a_value() -> anyhow::Result<()> {
        let synth = synth(&[WebApp::new("cookbook").web_analytics()], &[])?;
        assert!(
            synth.json["variable"]
                .get("cloudflare_account_id")
                .is_some()
        );
        Ok(())
    }

    #[test]
    fn provider_is_pinned() -> anyhow::Result<()> {
        let synth = synth(&[], &[])?;
        let provider = &synth.json["terraform"]["required_providers"]["cloudflare"];
        assert_eq!(provider["source"], "cloudflare/cloudflare");
        assert_eq!(
            provider["version"],
            crate::tfschema::CLOUDFLARE_PROVIDER_VERSION
        );
        Ok(())
    }
}
