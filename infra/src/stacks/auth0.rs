//! The `auth0` stack: the Auth0 applications our web apps sign in with, plus
//! each management app's API, permission, manager role and the Post-Login Action
//! that requires multi-factor sign-in for anyone holding a manager role
//! (decision 0018, item 6).
//!
//! Existing applications are brought in with `import` blocks. Provider
//! credentials come from the environment (`AUTH0_DOMAIN`, `AUTH0_CLIENT_ID`,
//! `AUTH0_CLIENT_SECRET`), never from this code.

use crate::constructs::{ManagementApi, WebApp};
use crate::synth::Synth;
use crate::tfschema::auth0::{
    BuildAction, BuildAction_SupportedTriggers, BuildClient, BuildProviderAuth0,
    BuildResourceServer, BuildResourceServerScope, BuildRole, BuildRolePermission,
    BuildTriggerAction,
};
use terrars::{BuildStack, PrimField, Referable};

/// The stack's name, which is also its directory under `out/`.
pub const NAME: &str = "auth0";

/// Short-lived access token lifetime (1 hour, in seconds) for management APIs
/// (decision 0018 threat model).
const MANAGEMENT_TOKEN_LIFETIME_SECS: f64 = 3600.0;

/// Name of the Post-Login Action that enforces MFA for app managers.
const MFA_ACTION_NAME: &str = "require-mfa-for-managers";

fn strings(values: Vec<String>) -> Vec<PrimField<String>> {
    values.into_iter().map(PrimField::from).collect()
}

/// Build the Post-Login Action source code that requires multi-factor sign-in
/// for anyone holding one of `manager_roles`.
fn mfa_action_code(manager_roles: &[&str]) -> anyhow::Result<String> {
    let roles_json = serde_json::to_string(manager_roles)?;
    let lines = [
        "// Require multi-factor sign-in for anyone holding an app manager role (decision 0018)."
            .to_string(),
        format!("const MANAGER_ROLES = {roles_json};"),
        String::new(),
        "exports.onExecutePostLogin = async (event, api) => {".to_string(),
        "  const roles = (event.authorization && event.authorization.roles) || [];".to_string(),
        "  if (roles.some((role) => MANAGER_ROLES.includes(role))) {".to_string(),
        "    api.multifactor.enable(\"any\", { allowRememberBrowser: false });".to_string(),
        "  }".to_string(),
        "};".to_string(),
    ];
    Ok(format!("{}\n", lines.join("\n")))
}

/// Synthesize the stack for these web apps and management APIs. Apps without
/// sign-in are skipped.
pub fn synth(apps: &[WebApp], management_apis: &[ManagementApi]) -> anyhow::Result<Synth> {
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
        // IaC never destroys (decision 0007, item 8).
        .set_prevent_destroy(true);
        synth.import(client.extract_ref(), &auth0.client_id);
    }

    for api in management_apis {
        let resource_server = BuildResourceServer {
            tf_id: format!("{}_manage", api.project),
            identifier: api.identifier.as_str().into(),
        }
        .build(&mut stack)
        .set_name(api.api_name.as_str())
        .set_signing_alg("RS256")
        .set_enforce_policies(true)
        .set_token_dialect("access_token_authz")
        .set_allow_offline_access(false)
        .set_token_lifetime(MANAGEMENT_TOKEN_LIFETIME_SECS)
        .set_token_lifetime_for_web(MANAGEMENT_TOKEN_LIFETIME_SECS)
        .set_skip_consent_for_verifiable_first_party_clients(true)
        .set_prevent_destroy(true);

        let scope = BuildResourceServerScope {
            tf_id: format!("{}_manage", api.project),
            resource_server_identifier: resource_server.identifier().into(),
            scope: api.permission.as_str().into(),
        }
        .build(&mut stack)
        .set_description(api.permission_description.as_str())
        .set_prevent_destroy(true);

        let role = BuildRole {
            tf_id: format!("{}_manager", api.project),
            name: api.role_name.as_str().into(),
        }
        .build(&mut stack)
        .set_description(api.role_description.as_str())
        .set_prevent_destroy(true);

        BuildRolePermission {
            tf_id: format!("{}_manager_manage", api.project),
            role_id: role.id().into(),
            resource_server_identifier: resource_server.identifier().into(),
            permission: scope.scope().into(),
        }
        .build(&mut stack)
        .set_prevent_destroy(true);
    }

    if !management_apis.is_empty() {
        let manager_roles: Vec<&str> = management_apis
            .iter()
            .map(|a| a.role_name.as_str())
            .collect();
        let code = mfa_action_code(&manager_roles)?;
        let action = BuildAction {
            tf_id: "require_mfa_for_managers".into(),
            name: MFA_ACTION_NAME.into(),
            code: code.into(),
        }
        .build(&mut stack)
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
        .build(&mut stack)
        .set_display_name(MFA_ACTION_NAME)
        .set_prevent_destroy(true);
    }

    synth.finish(&stack)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constructs::Auth0App;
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
    fn client_has_every_origin_and_is_a_spa() -> anyhow::Result<()> {
        let synth = synth(&[cookbook()], &[])?;
        let client = &synth.json["resource"]["auth0_client"]["cookbook"];
        assert_eq!(client["name"], "cookbook");
        assert_eq!(client["app_type"], "spa");
        assert_eq!(
            client["callbacks"],
            json!([
                "https://jimhillr-cookbook.pages.dev/",
                "https://*.jimhillr-cookbook.pages.dev/",
                "http://localhost:8080/",
            ])
        );
        let origins = json!([
            "https://jimhillr-cookbook.pages.dev",
            "https://*.jimhillr-cookbook.pages.dev",
            "http://localhost:8080",
        ]);
        assert_eq!(client["web_origins"], origins);
        assert_eq!(client["allowed_logout_urls"], origins);
        assert_eq!(client["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn existing_client_is_imported_by_client_id() -> anyhow::Result<()> {
        let synth = synth(&[cookbook()], &[])?;
        assert_eq!(
            synth.json["import"],
            json!([{ "id": "abc", "to": "auth0_client.cookbook" }])
        );
        Ok(())
    }

    #[test]
    fn apps_without_sign_in_are_skipped() -> anyhow::Result<()> {
        let synth = synth(&[WebApp::new("bear_down")], &[])?;
        assert!(synth.json.get("resource").is_none());
        assert!(synth.json.get("import").is_none());
        Ok(())
    }

    #[test]
    fn provider_is_pinned_and_has_no_credentials() -> anyhow::Result<()> {
        let synth = synth(&[cookbook()], &[])?;
        let provider = &synth.json["terraform"]["required_providers"]["auth0"];
        assert_eq!(provider["source"], "auth0/auth0");
        assert_eq!(provider["version"], crate::tfschema::AUTH0_PROVIDER_VERSION);
        assert_eq!(synth.json["provider"]["auth0"], json!([{}]));
        Ok(())
    }

    #[test]
    fn management_api_creates_rbac_api_permission_role_and_mfa_action() -> anyhow::Result<()> {
        let synth = synth(&[], &[cookbook_manage()])?;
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
}
