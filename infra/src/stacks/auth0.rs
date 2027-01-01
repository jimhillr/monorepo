//! The `auth0` stack: the Auth0 applications our web apps sign in with, plus
//! each management app's API (only a token audience for apps on the shared
//! access pattern, auth_sdk decisions 0001 and 0002; with a permission and
//! manager role for apps still on decision 0018 item 6), its own
//! single-page application when it says where it is served, the own
//! application of each prerendered site that signs people in at its edge
//! (auth_sdk decision 0007 item 3), the
//! Post-Login Action that requires multi-factor sign-in for any sign-in to a
//! management API and for anyone holding a manager role, the Post-Login
//! Action that puts a verified email in a management API's access token
//! (auth_sdk decision 0002, item 5), and the sign-in
//! page's look and address (`auth0_branding`).
//!
//! Existing applications are brought in with `import` blocks. Provider
//! credentials come from the environment (`AUTH0_DOMAIN`, `AUTH0_CLIENT_ID`,
//! `AUTH0_CLIENT_SECRET`), never from this code.

use crate::constructs::{EdgeSignIn, ManagementApi, WebApp};
use crate::synth::Synth;
use crate::tfschema::auth0::{
    BuildAction, BuildAction_SupportedTriggers, BuildClient, BuildProviderAuth0,
    BuildResourceServer, BuildResourceServerScope, BuildRole, BuildRolePermission, BuildTenant,
    BuildTenant_Flags, BuildTriggerAction,
};
use plan_rules::client_ids::OUTPUT_SUFFIX as CLIENT_ID_OUTPUT_SUFFIX;
use terrars::{BuildOutput, BuildStack, PrimField, Referable};

/// The stack's name, which is also its directory under `out/`.
pub const NAME: &str = "auth0";

/// Short-lived access token lifetime (1 hour, in seconds) for management APIs
/// (decision 0018 threat model).
const MANAGEMENT_TOKEN_LIFETIME_SECS: f64 = 3600.0;

/// The tenant's friendly name, shown on the sign-in page and in Auth0's
/// emails (decision 0027's words). The tenant's slug,
/// `dev-jdadpn4pckxevrv5`, can't be renamed; `account.jimhillr.com` hides it.
pub const TENANT_FRIENDLY_NAME: &str = "jimhillr";

/// Name of the Post-Login Action that enforces MFA for app managers.
const MFA_ACTION_NAME: &str = "require-mfa-for-managers";

/// Name of the Post-Login Action that puts a verified email in a
/// management API's access token (auth_sdk decision 0002, item 5).
const EMAIL_ACTION_NAME: &str = "verified-email-for-managers";

/// What the sign-in page says to a management sign-in whose email Auth0
/// hasn't verified: a sign-in step, not an app error (Jim, 2026-12-15).
const NOT_YET_VERIFIED: &str = "Your jimhillr account's email isn't verified yet. Open the verification email we sent you (check spam), then sign in again.";

/// The access-token claim holding the verified email. Namespaced with a
/// domain we own, as Auth0 asks of custom claims; `auth_sdk_token_check`
/// reads the same name (`EMAIL_CLAIM`).
pub const EMAIL_CLAIM: &str = "https://jimhillr.com/email";

/// Build the Post-Login Action source code that adds the user's email to
/// the access token, only for a sign-in asking for one of `audiences` and
/// only when Auth0 says the email is verified. Other apps' tokens carry
/// no email, so no more personal data travels than the management apps
/// need.
fn email_action_code(audiences: &[&str]) -> anyhow::Result<String> {
    let audiences_json = serde_json::to_string(audiences)?;
    let claim_json = serde_json::to_string(EMAIL_CLAIM)?;
    let lines = [
        "// Put the user's verified email in a management app's access token, so its Worker"
            .to_string(),
        "// can tell the admin who is asking for access (auth_sdk decision 0002, item 5)."
            .to_string(),
        "// An unverified email is never sent: anyone can type one. Auth0 itself sends and"
            .to_string(),
        "// checks the verification email; an unverified sign-in ends here with a plain"
            .to_string(),
        "// message, so it reads as a sign-in step, not an app error (Jim, 2026-12-15)."
            .to_string(),
        format!("const MANAGEMENT_AUDIENCES = {audiences_json};"),
        format!("const EMAIL_CLAIM = {claim_json};"),
        format!(
            "const NOT_YET_VERIFIED = {};",
            serde_json::to_string(NOT_YET_VERIFIED)?
        ),
        String::new(),
        "function audienceOf(event) {".to_string(),
        "  return (event.resource_server && event.resource_server.identifier) || \"\";".to_string(),
        "}".to_string(),
        String::new(),
        "exports.onExecutePostLogin = async (event, api) => {".to_string(),
        "  if (!MANAGEMENT_AUDIENCES.includes(audienceOf(event))) return;".to_string(),
        "  const user = event.user || {};".to_string(),
        "  if (typeof user.email !== \"string\" || !user.email) return;".to_string(),
        "  if (user.email_verified === true) {".to_string(),
        "    api.accessToken.setCustomClaim(EMAIL_CLAIM, user.email);".to_string(),
        "  } else {".to_string(),
        "    api.access.deny(NOT_YET_VERIFIED);".to_string(),
        "  }".to_string(),
        "};".to_string(),
    ];
    Ok(format!("{}\n", lines.join("\n")))
}

fn strings(values: Vec<String>) -> Vec<PrimField<String>> {
    values.into_iter().map(PrimField::from).collect()
}

/// Build the Post-Login Action source code that requires multi-factor sign-in
/// for any sign-in asking for one of `audiences` (auth_sdk decision 0001,
/// item 1) and for anyone holding one of `manager_roles` (decision 0018).
fn mfa_action_code(audiences: &[&str], manager_roles: &[&str]) -> anyhow::Result<String> {
    let mfa_on = crate::stacks::auth0_mfa::MFA_ON;
    let audiences_json = serde_json::to_string(audiences)?;
    let roles_json = serde_json::to_string(manager_roles)?;
    let lines = [
        "// Require multi-factor sign-in for any sign-in that asks for a management app's API"
            .to_string(),
        "// (auth_sdk decision 0001, item 1), and for anyone holding an app manager role (decision 0018)."
            .to_string(),
        format!("const MANAGEMENT_AUDIENCES = {audiences_json};"),
        format!("const MANAGER_ROLES = {roles_json};"),
        "// Off while the tenant's Auth0 plan includes no MFA factor (infra/src/stacks/auth0_mfa.rs)."
            .to_string(),
        format!("const MFA_ON = {mfa_on};"),
        String::new(),
        "exports.onExecutePostLogin = async (event, api) => {".to_string(),
        "  if (!MFA_ON) return;".to_string(),
        "  const audience = (event.resource_server && event.resource_server.identifier) || \"\";"
            .to_string(),
        "  const roles = (event.authorization && event.authorization.roles) || [];".to_string(),
        "  if (MANAGEMENT_AUDIENCES.includes(audience) || roles.some((role) => MANAGER_ROLES.includes(role))) {".to_string(),
        "    api.multifactor.enable(\"any\", { allowRememberBrowser: false });".to_string(),
        "  }".to_string(),
        "};".to_string(),
    ];
    Ok(format!("{}\n", lines.join("\n")))
}

/// Synthesize the stack for these web apps and management APIs. Apps without
/// sign-in are skipped.
pub fn synth(
    apps: &[WebApp],
    management_apis: &[ManagementApi],
    edge_sites: &[EdgeSignIn],
) -> anyhow::Result<Synth> {
    let mut stack = BuildStack {}.build();
    stack.set_command("tofu");
    BuildProviderAuth0 {}.build(&mut stack);
    let mut synth = Synth::new(NAME);

    for app in apps {
        let Some(auth0) = &app.sign_in else {
            continue;
        };
        let client = BuildClient {
            tf_id: app.project.clone(),
            name: auth0.name.as_str().into(),
        }
        .build(&mut stack)
        .set_app_type("spa")
        .set_callbacks(strings(app.callback_urls()))
        .set_web_origins(strings(app.origins()))
        .set_allowed_logout_urls(strings(app.origins()))
        // Stops an accidental replace, which would change the client ID
        // and break sign-in (infra decision 0003).
        .set_prevent_destroy(true);
        synth.import(client.extract_ref(), &auth0.client_id);
    }

    for api in management_apis {
        add_management_api(&mut stack, api);
    }

    for site in edge_sites {
        add_edge_sign_in(&mut stack, site);
    }

    // Only a management app needs a second factor and a verified email.
    let managed: Vec<&ManagementApi> = management_apis.iter().filter(|a| !a.for_anyone).collect();
    if !managed.is_empty() {
        add_mfa_action(&mut stack, &managed)?;
        add_email_action(&mut stack, &managed)?;
    }

    add_tenant(&mut stack);

    // The second factors the MFA Action can ask for.
    crate::stacks::auth0_mfa::add(&mut stack);

    // Passkeys on the database connection, free on every plan.
    crate::stacks::auth0_passkeys::add(&mut stack, &mut synth);

    // The tenant's sign-in page: one look and one address for every app.
    crate::stacks::auth0_branding::add(&mut stack);

    synth.finish(&stack)
}

/// The tenant's own name and picture, so the sign-in page and Auth0's
/// emails say jimhillr rather than whatever the tenant was first called.
/// Auth0 has one settings object per tenant, so "creating" it only updates
/// the settings named here; every other tenant setting stays as it is live
/// until a PR names it. Not imported: an import reads the settings, which
/// needs `read:tenant_settings` on `infra-read`, and that scope arrives
/// only with the next Infra Mint run after this lands.
fn add_tenant(stack: &mut terrars::Stack) {
    let picture = format!(
        "{}/apple-touch-icon.png",
        crate::stacks::auth0_branding::WWW_URL
    );
    BuildTenant {
        tf_id: "jimhillr".into(),
    }
    .build(stack)
    .set_friendly_name(TENANT_FRIENDLY_NAME)
    .set_picture_url(picture.as_str())
    // The links in Auth0's emails (verification, password reset) open our own
    // sign-in domain, not the tenant's old name. Only this flag is sent, so
    // the other live flags stay as they are.
    .set_flags(vec![
        BuildTenant_Flags {}
            .build()
            .set_enable_custom_domain_in_emails(true),
    ])
    .set_prevent_destroy(true);
}

/// One management app's API, its permission and role if it has them, and
/// its own single-page application if it says where it is served.
fn add_management_api(stack: &mut terrars::Stack, api: &ManagementApi) {
    let resource_server = BuildResourceServer {
        tf_id: api.api_tf_id(),
        identifier: api.identifier.as_str().into(),
    }
    .build(stack)
    .set_name(api.api_name.as_str())
    .set_signing_alg("RS256")
    .set_enforce_policies(true)
    .set_token_dialect("access_token_authz")
    .set_allow_offline_access(false)
    .set_token_lifetime(MANAGEMENT_TOKEN_LIFETIME_SECS)
    .set_token_lifetime_for_web(MANAGEMENT_TOKEN_LIFETIME_SECS)
    .set_skip_consent_for_verifiable_first_party_clients(true)
    .set_prevent_destroy(true);

    if let Some(manager) = &api.role {
        let scope = BuildResourceServerScope {
            tf_id: format!("{}_manage", api.project),
            resource_server_identifier: resource_server.identifier().into(),
            scope: manager.permission.as_str().into(),
        }
        .build(stack)
        .set_description(manager.permission_description.as_str())
        .set_prevent_destroy(true);

        let role = BuildRole {
            tf_id: format!("{}_manager", api.project),
            name: manager.role_name.as_str().into(),
        }
        .build(stack)
        .set_description(manager.role_description.as_str())
        .set_prevent_destroy(true);

        BuildRolePermission {
            tf_id: format!("{}_manager_manage", api.project),
            role_id: role.id().into(),
            resource_server_identifier: resource_server.identifier().into(),
            permission: scope.scope().into(),
        }
        .build(stack)
        .set_prevent_destroy(true);
    }

    if !api.app_origins.is_empty() {
        // The management app's own sign-in: production only, so no preview
        // or local program can receive a manager's tokens. Created, not
        // imported, so applying it is a credential change (decision 0010).
        let only_here = api.app_origins.clone();
        let callbacks = only_here.iter().map(|o| format!("{o}/")).collect();
        BuildClient {
            tf_id: format!("{}_manage", api.project),
            name: api.client_name().as_str().into(),
        }
        .build(stack)
        .set_app_type("spa")
        .set_oidc_conformant(true)
        .set_grant_types(strings(vec!["authorization_code".to_string()]))
        .set_callbacks(strings(callbacks))
        .set_web_origins(strings(only_here.clone()))
        .set_allowed_logout_urls(strings(only_here))
        .set_prevent_destroy(true);
    }

    if let Some(app) = &api.product_app {
        // The product app's own sign-in for this API (sparkhill decision
        // 0006 item 4: a guardian on the tablet). Production origins only,
        // no refresh tokens, and every sign-in it starts asks for the
        // password again (`prompt=login`). Created, not imported, so applying
        // it is a credential change (decision 0010).
        let mut callbacks: Vec<String> = app
            .origins
            .iter()
            .map(|o| format!("{o}{}", app.callback_path))
            .collect();
        let mut logout_urls = app.origins.clone();
        if let Some(itself) = &app.installed {
            // INFR-006's one exception: back to the device itself, where
            // only the app that started the sign-in can finish it (PKCE).
            callbacks.extend(itself.callbacks());
            logout_urls.extend(itself.logout_urls());
        }
        let client = BuildClient {
            tf_id: format!("{}_product", api.project),
            name: app.name.as_str().into(),
        }
        .build(stack)
        .set_app_type("spa")
        .set_oidc_conformant(true)
        .set_grant_types(strings(vec!["authorization_code".to_string()]))
        .set_callbacks(strings(callbacks))
        .set_web_origins(strings(app.origins.clone()))
        .set_allowed_logout_urls(strings(logout_urls))
        .set_prevent_destroy(true);
        output_client_id(stack, &api.project, &client.extract_ref());
    }
}

/// `app`'s client ID as an output, so a plan says it and nobody copies it
/// from Auth0's dashboard (plan_rules/src/client_ids.rs). It is public:
/// every browser that signs in sends it.
fn output_client_id(stack: &mut terrars::Stack, app: &str, client: &str) {
    BuildOutput {
        tf_id: format!("{app}{CLIENT_ID_OUTPUT_SUFFIX}"),
        value: stack.expr::<String>(format!("{client}.client_id")).into(),
    }
    .build(stack);
}

/// A prerendered site's own Auth0 application for sign-in at the edge
/// (auth_sdk decision 0007 item 3). Its Worker swaps the code for a token
/// server-side with PKCE and no client secret, so it is a public client
/// (`spa`, the type Auth0 lets finish a PKCE exchange without a secret):
/// no secret exists to leak or rotate. Only the site's own callback and
/// home page are allowed, no wildcard, preview or localhost; no refresh
/// tokens. Created, not imported, so applying it is a credential change
/// (decision 0010).
fn add_edge_sign_in(stack: &mut terrars::Stack, site: &EdgeSignIn) {
    BuildClient {
        tf_id: format!("{}_edge", site.project),
        name: site.name.as_str().into(),
    }
    .build(stack)
    .set_app_type("spa")
    .set_oidc_conformant(true)
    .set_grant_types(strings(vec!["authorization_code".to_string()]))
    .set_callbacks(strings(vec![site.callback_url()]))
    .set_allowed_logout_urls(strings(vec![site.logout_url()]))
    .set_prevent_destroy(true);
}

/// The shared Post-Login Action requiring multi-factor sign-in for every
/// management API's audience and every manager role.
fn add_mfa_action(
    stack: &mut terrars::Stack,
    management_apis: &[&ManagementApi],
) -> anyhow::Result<()> {
    let audiences: Vec<&str> = management_apis
        .iter()
        .map(|a| a.identifier.as_str())
        .collect();
    let manager_roles: Vec<&str> = management_apis
        .iter()
        .filter_map(|a| a.role.as_ref().map(|r| r.role_name.as_str()))
        .collect();
    let code = mfa_action_code(&audiences, &manager_roles)?;
    let action = BuildAction {
        tf_id: "require_mfa_for_managers".into(),
        name: MFA_ACTION_NAME.into(),
        code: code.into(),
    }
    .build(stack)
    .set_runtime("node22")
    .set_deploy(true)
    .set_supported_triggers(vec![
        BuildAction_SupportedTriggers {
            id: "post-login".into(),
            version: "v3".into(),
        }
        .build(),
    ])
    .set_prevent_destroy(true);

    BuildTriggerAction {
        tf_id: "post_login_require_mfa_for_managers".into(),
        trigger: "post-login".into(),
        action_id: action.id().into(),
    }
    .build(stack)
    .set_display_name(MFA_ACTION_NAME)
    .set_prevent_destroy(true);
    Ok(())
}

/// The shared Post-Login Action that puts a verified email in every
/// management API's access token.
fn add_email_action(
    stack: &mut terrars::Stack,
    management_apis: &[&ManagementApi],
) -> anyhow::Result<()> {
    let audiences: Vec<&str> = management_apis
        .iter()
        .map(|a| a.identifier.as_str())
        .collect();
    let action = BuildAction {
        tf_id: "verified_email_for_managers".into(),
        name: EMAIL_ACTION_NAME.into(),
        code: email_action_code(&audiences)?.into(),
    }
    .build(stack)
    .set_runtime("node22")
    .set_deploy(true)
    .set_supported_triggers(vec![
        BuildAction_SupportedTriggers {
            id: "post-login".into(),
            version: "v3".into(),
        }
        .build(),
    ])
    .set_prevent_destroy(true);

    BuildTriggerAction {
        tf_id: "post_login_verified_email_for_managers".into(),
        trigger: "post-login".into(),
        action_id: action.id().into(),
    }
    .build(stack)
    .set_display_name(EMAIL_ACTION_NAME)
    .set_prevent_destroy(true);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constructs::{Auth0App, NativeApp};
    use serde_json::json;

    fn cookbook() -> WebApp {
        WebApp::new("cookbook").sign_in(Auth0App::import("abc", "cookbook"))
    }

    fn cookbook_manage() -> ManagementApi {
        ManagementApi::new(
            "cookbook",
            "Curate recipes, plans and cooking logs in the cookbook management app",
            "App manager (curator) for the cookbook management app (decision 0018)",
        )
    }

    #[test]
    fn client_signs_in_on_production_only_and_is_a_spa() -> anyhow::Result<()> {
        let synth = synth(&[cookbook()], &[], &[])?;
        let client = &synth.json["resource"]["auth0_client"]["cookbook"];
        assert_eq!(client["name"], "cookbook");
        assert_eq!(client["app_type"], "spa");
        assert_eq!(
            client["callbacks"],
            json!(["https://jimhillr-cookbook.pages.dev/",])
        );
        let origins = json!(["https://jimhillr-cookbook.pages.dev",]);
        assert_eq!(client["web_origins"], origins);
        assert_eq!(client["allowed_logout_urls"], origins);
        assert_eq!(client["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn existing_client_is_imported_by_client_id() -> anyhow::Result<()> {
        let synth = synth(&[cookbook()], &[], &[])?;
        let imports = synth.json["import"].as_array().cloned().unwrap_or_default();
        assert!(imports.contains(&json!({ "id": "abc", "to": "auth0_client.cookbook" })));
        Ok(())
    }

    #[test]
    fn tenant_is_named_jimhillr() -> anyhow::Result<()> {
        let synth = synth(&[], &[], &[])?;
        let tenant = &synth.json["resource"]["auth0_tenant"]["jimhillr"];
        assert_eq!(tenant["friendly_name"], "jimhillr");
        assert_eq!(
            tenant["picture_url"],
            "https://www.jimhillr.com/apple-touch-icon.png"
        );
        assert_eq!(tenant["lifecycle"]["prevent_destroy"], true);
        assert_eq!(
            tenant["flags"],
            json!([{ "enable_custom_domain_in_emails": true }])
        );
        // Nothing else is set, so no other live tenant setting changes
        // (`dynamic` is terrars' empty companion of `flags`).
        assert_eq!(tenant.as_object().map(serde_json::Map::len), Some(5));
        Ok(())
    }

    #[test]
    fn apps_without_sign_in_are_skipped() -> anyhow::Result<()> {
        let synth = synth(&[WebApp::new("bear_down")], &[], &[])?;
        assert!(synth.json["resource"].get("auth0_client").is_none());
        let imports = synth.json["import"].as_array().cloned().unwrap_or_default();
        assert!(!imports.iter().any(|i| {
            i["to"]
                .as_str()
                .is_some_and(|t| t.starts_with("auth0_client."))
        }));
        Ok(())
    }

    #[test]
    fn provider_is_pinned_and_has_no_credentials() -> anyhow::Result<()> {
        let synth = synth(&[cookbook()], &[], &[])?;
        let provider = &synth.json["terraform"]["required_providers"]["auth0"];
        assert_eq!(provider["source"], "auth0/auth0");
        assert_eq!(provider["version"], crate::tfschema::AUTH0_PROVIDER_VERSION);
        assert_eq!(synth.json["provider"]["auth0"], json!([{}]));
        Ok(())
    }

    #[test]
    fn management_api_creates_rbac_api_permission_role_and_mfa_action() -> anyhow::Result<()> {
        let synth = synth(&[], &[cookbook_manage()], &[])?;
        let resources = &synth.json["resource"];

        let rs = &resources["auth0_resource_server"]["cookbook_manage"];
        assert_eq!(rs["name"], "cookbook-manage");
        assert_eq!(
            rs["identifier"],
            "https://jimhillr-cookbook-manage.pages.dev/api"
        );
        assert_eq!(rs["signing_alg"], "RS256");
        assert_eq!(rs["enforce_policies"], true);
        assert_eq!(rs["token_dialect"], "access_token_authz");
        assert_eq!(rs["allow_offline_access"], false);
        assert_eq!(rs["token_lifetime"], 3600.0);
        assert_eq!(rs["token_lifetime_for_web"], 3600.0);
        assert_eq!(rs["lifecycle"]["prevent_destroy"], true);

        let scope = &resources["auth0_resource_server_scope"]["cookbook_manage"];
        assert_eq!(
            scope["resource_server_identifier"],
            "${auth0_resource_server.cookbook_manage.identifier}"
        );
        assert_eq!(scope["scope"], "manage:cookbook");
        assert_eq!(scope["lifecycle"]["prevent_destroy"], true);

        let role = &resources["auth0_role"]["cookbook_manager"];
        assert_eq!(role["name"], "cookbook-manager");
        assert_eq!(role["lifecycle"]["prevent_destroy"], true);

        let perm = &resources["auth0_role_permission"]["cookbook_manager_manage"];
        assert_eq!(perm["role_id"], "${auth0_role.cookbook_manager.id}");
        assert_eq!(
            perm["resource_server_identifier"],
            "${auth0_resource_server.cookbook_manage.identifier}"
        );
        assert_eq!(
            perm["permission"],
            "${auth0_resource_server_scope.cookbook_manage.scope}"
        );
        assert_eq!(perm["lifecycle"]["prevent_destroy"], true);

        let action = &resources["auth0_action"]["require_mfa_for_managers"];
        assert_eq!(action["name"], "require-mfa-for-managers");
        assert_eq!(action["runtime"], "node22");
        assert_eq!(action["deploy"], true);
        assert_eq!(
            action["supported_triggers"],
            json!([{ "id": "post-login", "version": "v3" }])
        );
        let code = action["code"].as_str().unwrap_or_default();
        assert!(code.contains("\"cookbook-manager\""));
        assert!(code.contains("api.multifactor.enable(\"any\", { allowRememberBrowser: false })"));
        assert_eq!(action["lifecycle"]["prevent_destroy"], true);

        let trigger = &resources["auth0_trigger_action"]["post_login_require_mfa_for_managers"];
        assert_eq!(trigger["trigger"], "post-login");
        assert_eq!(
            trigger["action_id"],
            "${auth0_action.require_mfa_for_managers.id}"
        );
        assert_eq!(trigger["display_name"], "require-mfa-for-managers");
        assert_eq!(trigger["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    fn blue_eel_manage() -> ManagementApi {
        ManagementApi::audience_only("blue_eel")
            .served_at("https://jimhillr-blue-eel-manage.example.dev/")
    }

    #[test]
    fn an_audience_only_api_has_no_permission_or_role() -> anyhow::Result<()> {
        let synth = synth(&[], &[blue_eel_manage()], &[])?;
        let resources = &synth.json["resource"];
        let rs = &resources["auth0_resource_server"]["blue_eel_manage"];
        assert_eq!(rs["name"], "blue-eel-manage");
        assert_eq!(
            rs["identifier"],
            "https://jimhillr-blue-eel-manage.pages.dev/api"
        );
        assert_eq!(rs["token_lifetime"], 3600.0);
        assert_eq!(rs["allow_offline_access"], false);
        assert!(resources.get("auth0_resource_server_scope").is_none());
        assert!(resources.get("auth0_role").is_none());
        assert!(resources.get("auth0_role_permission").is_none());
        Ok(())
    }

    /// A management app moving hosts signs in on each, canonical first.
    #[test]
    fn a_management_app_on_two_hosts_signs_in_on_both() -> anyhow::Result<()> {
        let api = blue_eel_manage().served_at("https://old.example.dev");
        let synth = synth(&[], &[api], &[])?;
        let client = &synth.json["resource"]["auth0_client"]["blue_eel_manage"];
        assert_eq!(
            client["callbacks"],
            json!([
                "https://jimhillr-blue-eel-manage.example.dev/",
                "https://old.example.dev/"
            ])
        );
        let origins = json!([
            "https://jimhillr-blue-eel-manage.example.dev",
            "https://old.example.dev"
        ]);
        assert_eq!(client["web_origins"], origins);
        assert_eq!(client["allowed_logout_urls"], origins);
        Ok(())
    }

    #[test]
    fn a_served_management_app_gets_its_own_production_only_client() -> anyhow::Result<()> {
        let synth = synth(&[], &[blue_eel_manage()], &[])?;
        let client = &synth.json["resource"]["auth0_client"]["blue_eel_manage"];
        assert_eq!(client["name"], "blue-eel-manage");
        assert_eq!(client["app_type"], "spa");
        assert_eq!(client["oidc_conformant"], true);
        assert_eq!(client["grant_types"], json!(["authorization_code"]));
        assert_eq!(
            client["callbacks"],
            json!(["https://jimhillr-blue-eel-manage.example.dev/"])
        );
        let origin = json!(["https://jimhillr-blue-eel-manage.example.dev"]);
        assert_eq!(client["web_origins"], origin);
        assert_eq!(client["allowed_logout_urls"], origin);
        assert_eq!(client["lifecycle"]["prevent_destroy"], true);
        // Created, not imported, so applying it is a credential change.
        let imports = synth.json["import"].as_array().cloned().unwrap_or_default();
        assert!(
            !imports
                .iter()
                .any(|i| i["to"] == "auth0_client.blue_eel_manage")
        );
        Ok(())
    }

    /// Blue Eel signs a guardian in on the tablet (sparkhill decision 0006
    /// item 4) with its own production-only client.
    #[test]
    fn a_product_app_gets_its_own_production_only_client() -> anyhow::Result<()> {
        let api = blue_eel_manage().product_app("Blue Eel", &["https://blue-eel.example.dev/"]);
        let synth = synth(&[], &[api], &[])?;
        let client = &synth.json["resource"]["auth0_client"]["blue_eel_product"];
        assert_eq!(client["name"], "Blue Eel");
        assert_eq!(client["app_type"], "spa");
        assert_eq!(client["grant_types"], json!(["authorization_code"]));
        assert_eq!(
            client["callbacks"],
            json!(["https://blue-eel.example.dev/"])
        );
        let origin = json!(["https://blue-eel.example.dev"]);
        assert_eq!(client["web_origins"], origin);
        assert_eq!(client["allowed_logout_urls"], origin);
        assert_eq!(client["lifecycle"]["prevent_destroy"], true);
        assert_eq!(
            synth.json["output"]["blue_eel_client_id"]["value"],
            "${auth0_client.blue_eel_product.client_id}"
        );
        // The management app keeps its own client.
        assert!(synth.json["resource"]["auth0_client"]["blue_eel_manage"].is_object());
        Ok(())
    }

    /// Blue Eel's installed app signs in back to itself (sparkhill decision
    /// 0009 item 3), with the website's application.
    #[test]
    fn a_native_app_returns_only_to_itself_on_the_device() -> anyhow::Result<()> {
        let api = blue_eel_manage()
            .product_app("Blue Eel", &["https://blue-eel.example.dev/"])
            .installed_too("com.example.app");
        let synth = synth(&[], &[api], &[])?;
        let client = &synth.json["resource"]["auth0_client"]["blue_eel_product"];
        assert_eq!(client["grant_types"], json!(["authorization_code"]));
        assert_eq!(
            client["callbacks"],
            json!([
                "https://blue-eel.example.dev/",
                "http://127.0.0.1:53682/callback",
                "http://127.0.0.1:53683/callback",
                "http://127.0.0.1:53684/callback",
                "http://127.0.0.1:53685/callback",
                "com.example.app://callback",
            ])
        );
        assert_eq!(
            client["allowed_logout_urls"],
            json!([
                "https://blue-eel.example.dev",
                "http://127.0.0.1:53682/signed-in",
                "http://127.0.0.1:53683/signed-in",
                "http://127.0.0.1:53684/signed-in",
                "http://127.0.0.1:53685/signed-in",
                "com.example.app://signed-in",
            ])
        );
        // No page on the device may call Auth0 with it.
        assert_eq!(
            client["web_origins"],
            json!(["https://blue-eel.example.dev"])
        );
        // The ports and paths are the ones the app listens on.
        let listener = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../auth_sdk/src/native/loopback.rs");
        let listener = std::fs::read_to_string(listener)?;
        for line in [
            format!("DEFAULT_PORTS: [u16; 4] = {:?};", NativeApp::PORTS),
            "CALLBACK_PATH: &str = \"/callback\";".to_string(),
            "SIGNED_IN_PATH: &str = \"/signed-in\";".to_string(),
        ] {
            assert!(listener.contains(&line), "{line}");
        }
        Ok(())
    }

    /// Bear Down signs in on its admin page only, so its fans' pages carry
    /// no sign-in code.
    #[test]
    fn a_product_app_can_come_back_to_one_page() -> anyhow::Result<()> {
        let api = blue_eel_manage()
            .product_app("Blue Eel", &["https://blue-eel.example.dev/"])
            .signing_in_at("/admin");
        let synth = synth(&[], &[api], &[])?;
        let client = &synth.json["resource"]["auth0_client"]["blue_eel_product"];
        assert_eq!(
            client["callbacks"],
            json!(["https://blue-eel.example.dev/admin"])
        );
        Ok(())
    }

    #[test]
    fn an_edge_site_gets_a_public_client_for_its_own_callback_only() -> anyhow::Result<()> {
        let site = EdgeSignIn::new("www", "jimhillr.com", "https://www.example.com/");
        let synth = synth(&[], &[], &[site])?;
        let client = &synth.json["resource"]["auth0_client"]["www_edge"];
        assert_eq!(client["name"], "jimhillr.com");
        assert_eq!(client["app_type"], "spa");
        assert_eq!(client["oidc_conformant"], true);
        assert_eq!(
            client["grant_types"],
            serde_json::json!(["authorization_code"])
        );
        assert_eq!(
            client["callbacks"],
            serde_json::json!(["https://www.example.com/auth/callback"])
        );
        assert_eq!(
            client["allowed_logout_urls"],
            serde_json::json!(["https://www.example.com/"])
        );
        // No browser calls Auth0 from the page: no web origins.
        assert!(client.get("web_origins").is_none());
        assert_eq!(client["lifecycle"]["prevent_destroy"], true);
        // Created, not imported: a credential change.
        let imports = synth.json["import"].as_array().cloned().unwrap_or_default();
        assert!(imports.iter().all(|i| i["to"] != "auth0_client.www_edge"));
        Ok(())
    }

    #[test]
    fn an_unserved_management_app_has_no_client() -> anyhow::Result<()> {
        let synth = synth(&[], &[cookbook_manage()], &[])?;
        assert!(synth.json["resource"].get("auth0_client").is_none());
        Ok(())
    }

    #[test]
    fn mfa_action_covers_every_audience_and_every_role() -> anyhow::Result<()> {
        let synth = synth(&[], &[cookbook_manage(), blue_eel_manage()], &[])?;
        let action = &synth.json["resource"]["auth0_action"]["require_mfa_for_managers"];
        let code = action["code"].as_str().unwrap_or_default();
        assert!(code.contains(
            "const MANAGEMENT_AUDIENCES = [\"https://jimhillr-cookbook-manage.pages.dev/api\",\"https://jimhillr-blue-eel-manage.pages.dev/api\"];"
        ));
        assert!(code.contains("const MANAGER_ROLES = [\"cookbook-manager\"];"));
        assert!(code.contains("event.resource_server.identifier"));
        Ok(())
    }

    #[test]
    fn email_action_sends_only_a_verified_email_to_management_apis() -> anyhow::Result<()> {
        let synth = synth(&[], &[cookbook_manage(), blue_eel_manage()], &[])?;
        let resources = &synth.json["resource"];
        let action = &resources["auth0_action"]["verified_email_for_managers"];
        assert_eq!(action["name"], "verified-email-for-managers");
        assert_eq!(action["runtime"], "node22");
        assert_eq!(action["deploy"], true);
        assert_eq!(
            action["supported_triggers"],
            json!([{ "id": "post-login", "version": "v3" }])
        );
        assert_eq!(action["lifecycle"]["prevent_destroy"], true);
        let code = action["code"].as_str().unwrap_or_default();
        assert!(code.contains(
            "const MANAGEMENT_AUDIENCES = [\"https://jimhillr-cookbook-manage.pages.dev/api\",\"https://jimhillr-blue-eel-manage.pages.dev/api\"];"
        ));
        assert!(code.contains("const EMAIL_CLAIM = \"https://jimhillr.com/email\";"));
        assert!(code.contains("user.email_verified === true"));
        assert!(code.contains("api.accessToken.setCustomClaim(EMAIL_CLAIM, user.email)"));
        // Never in the ID token, and never for another app's audience.
        assert!(!code.contains("idToken"));
        assert!(code.contains("if (!MANAGEMENT_AUDIENCES.includes(audienceOf(event))) return;"));
        // Auth0-native (Jim, 2026-12-15): an unverified email ends the
        // sign-in with a plain message; no form of ours, no Flow.
        assert!(code.contains("api.access.deny(NOT_YET_VERIFIED)"));
        assert!(code.contains("Your jimhillr account's email isn't verified yet."));
        assert!(!code.contains("api.prompt.render"));
        assert!(!code.contains("onContinuePostLogin"));
        for gone in ["auth0_form", "auth0_flow", "auth0_flow_vault_connection"] {
            assert!(resources.get(gone).is_none(), "{gone} is retired");
        }

        let trigger = &resources["auth0_trigger_action"]["post_login_verified_email_for_managers"];
        assert_eq!(trigger["trigger"], "post-login");
        assert_eq!(
            trigger["action_id"],
            "${auth0_action.verified_email_for_managers.id}"
        );
        assert_eq!(trigger["display_name"], "verified-email-for-managers");
        assert_eq!(trigger["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn an_api_for_anyone_asks_for_no_second_factor_and_no_email() -> anyhow::Result<()> {
        let cued = ManagementApi::for_anyone("cued", "https://cued.example/api")
            .product_app("Cued", &["https://cued.example"]);
        let alone = synth(&[], std::slice::from_ref(&cued), &[])?;
        let resources = &alone.json["resource"];
        assert!(resources.get("auth0_action").is_none());
        let api = &resources["auth0_resource_server"]["cued_api"];
        assert_eq!(api["name"], "cued");
        assert_eq!(api["identifier"], "https://cued.example/api");
        let client = &resources["auth0_client"]["cued_product"];
        assert_eq!(client["callbacks"], json!(["https://cued.example/"]));
        assert!(alone.json["output"]["cued_client_id"].is_object());

        // Beside a management app, the Actions name only that one.
        let both = synth(&[], &[cookbook_manage(), cued], &[])?;
        let actions = both.json["resource"]["auth0_action"].to_string();
        assert!(actions.contains("cookbook-manage"));
        assert!(!actions.contains("cued.example"));
        Ok(())
    }

    #[test]
    fn without_management_apis_there_is_no_email_action() -> anyhow::Result<()> {
        let synth = synth(&[cookbook()], &[], &[])?;
        assert!(synth.json["resource"].get("auth0_action").is_none());
        Ok(())
    }
}
