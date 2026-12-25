//! One table-driven test of the per-resource template `terrars-generate` emits
//! for every generated resource, whatever its `fields` list keeps: the
//! meta-arguments (`depends_on`, `provider`, `for_each`, `provisioner`), the
//! `lifecycle` setters, the reference getters on the resource and on its
//! `*Ref` struct, and the provider settings. Each case synthesizes a stack
//! and checks the JSON it writes, so the generated code is tested by what it
//! produces (README "How the generated code is tested"). A newly generated
//! resource gets a row in `resource_template!` below.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};
use terrars::{BuildProvisionerLocalExec, BuildStack, ListRef, PrimExpr, Stack};

/// Serialize a stack the way `synth` does, without the backend it adds.
fn synthesize(stack: &Stack) -> anyhow::Result<Value> {
    let bytes = stack
        .serialize(Path::new("unused.tfstate"))
        .map_err(|e| anyhow::anyhow!("serializing the stack: {e}"))?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// The attribute name a getter reads: `type_` reads `type`.
fn attr(getter: &str) -> &str {
    getter.trim_end_matches('_')
}

/// For each row: the test name, its Terraform type, its provider's builder,
/// a closure that builds one with its required fields, the getters that return a `PrimExpr` (checked by the
/// expression they write) and the other getters (lists, sets, blocks).
macro_rules! resource_template {
    ($(
        $test:ident: $tf_type:literal, $provider:ident,
        $build:expr,
        prim: [$($prim:ident),* $(,)?],
        other: [$($other:ident),* $(,)?];
    )*) => {
        /// The Terraform types with a row above.
        pub const ROWS: &[&str] = &[$($tf_type),*];

        $(
        #[test]
        fn $test() -> anyhow::Result<()> {
            let build = $build;
            let mut stack = BuildStack {}.build();
            let provider = $provider {}.build(&mut stack).set_alias("alt");

            let first = build(&mut stack, "first");
            let _second = build(&mut stack, "second")
                .depends_on(&first)
                .set_provider(&provider)
                .set_create_before_destroy(true)
                .set_prevent_destroy(true)
                .ignore_changes_to_attr("a")
                .ignore_changes_to_attr("b")
                .replace_triggered_by_resource(&first)
                .replace_triggered_by_attr("first.id")
                .add_provisioner(BuildProvisionerLocalExec { command: "true".into() }.build())
                .add_lifecycle_precondition(true, "before")
                .add_lifecycle_postcondition(true, "after");
            let _everything = build(&mut stack, "everything").ignore_changes_to_all();
            let _narrowed = build(&mut stack, "narrowed")
                .ignore_changes_to_all()
                .ignore_changes_to_attr("c");

            let names: ListRef<PrimExpr<String>> =
                terrars::Ref::new(stack.shared.clone(), "var.names".into());
            let each = names.map(|_| build(&mut stack, "each"));
            let item = each.get(0);

            $(
                assert_eq!(
                    first.$prim().raw(),
                    format!("{}.first.{}", $tf_type, attr(stringify!($prim))),
                );
                assert_eq!(
                    item.$prim().raw(),
                    format!("{}.each[0].{}", $tf_type, attr(stringify!($prim))),
                );
            )*
            $(
                let _ = first.$other();
                let _ = item.$other();
            )*

            let json = synthesize(&stack)?;
            let of = &json["resource"][$tf_type];
            assert!(of["first"].get("lifecycle").is_none());
            assert!(of["first"].get("depends_on").is_none());
            let second = &of["second"];
            assert_eq!(second["depends_on"], json!([format!("{}.first", $tf_type)]));
            assert_eq!(second["provider"], provider.provider_ref());
            assert_eq!(
                second["lifecycle"],
                json!({
                    "create_before_destroy": true,
                    "prevent_destroy": true,
                    "ignore_changes": ["a", "b"],
                    "replace_triggered_by": [format!("{}.first", $tf_type), "first.id"],
                    "precondition": [{ "condition": true, "error_message": "before" }],
                    "postcondition": [{ "condition": true, "error_message": "after" }],
                }),
            );
            assert_eq!(second["provisioner"], json!([{ "local-exec": { "command": "true" } }]));
            assert_eq!(of["everything"]["lifecycle"]["ignore_changes"], "all");
            assert_eq!(of["narrowed"]["lifecycle"]["ignore_changes"], json!(["c"]));
            assert_eq!(of["each"]["for_each"], "${var.names}");
            Ok(())
        }
    )*};
}

/// The same for data sources, whose template is smaller: `depends_on`,
/// `provider`, `for_each`, the conditions and the reference getters.
macro_rules! data_template {
    ($(
        $test:ident: $tf_type:literal, $provider:ident,
        $build:expr,
        prim: [$($prim:ident),* $(,)?],
        other: [$($other:ident),* $(,)?];
    )*) => {
        /// The Terraform types with a row above.
        pub const DATA_ROWS: &[&str] = &[$($tf_type),*];

        $(
        #[test]
        fn $test() -> anyhow::Result<()> {
            let build = $build;
            let mut stack = BuildStack {}.build();
            let provider = $provider {}.build(&mut stack).set_alias("alt");

            let first = build(&mut stack, "first");
            build(&mut stack, "second")
                .depends_on(&first)
                .add_lifecycle_precondition(true, "before")
                .add_lifecycle_postcondition(true, "after")
                .set_provider(&provider);

            let names: ListRef<PrimExpr<String>> =
                terrars::Ref::new(stack.shared.clone(), "var.names".into());
            let each = names.map(|_| build(&mut stack, "each"));
            let item = each.get(0);

            $(
                assert_eq!(
                    first.$prim().raw(),
                    format!("data.{}.first.{}", $tf_type, attr(stringify!($prim))),
                );
                assert_eq!(
                    item.$prim().raw(),
                    format!("data.{}.each[0].{}", $tf_type, attr(stringify!($prim))),
                );
            )*
            $(
                let _ = first.$other();
                let _ = item.$other();
            )*

            let json = synthesize(&stack)?;
            let of = &json["data"][$tf_type];
            let second = &of["second"];
            assert_eq!(second["depends_on"], json!([format!("data.{}.first", $tf_type)]));
            assert_eq!(second["provider"], provider.provider_ref());
            assert_eq!(
                second["lifecycle"],
                json!({
                    "precondition": [{ "condition": true, "error_message": "before" }],
                    "postcondition": [{ "condition": true, "error_message": "after" }],
                }),
            );
            assert_eq!(of["each"]["for_each"], "${var.names}");
            Ok(())
        }
    )*};
}

mod auth0 {
    use super::*;
    use crate::tfschema::auth0::*;

    resource_template! {
        action: "auth0_action", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildAction { tf_id: id.into(), code: "c".into(), name: "n".into() }.build(s),
        prim: [code, deploy, id, name, runtime],
        other: [supported_triggers];

        client: "auth0_client", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildClient { tf_id: id.into(), name: "n".into() }.build(s),
        prim: [app_type, name],
        other: [allowed_logout_urls, callbacks, web_origins];

        resource_server: "auth0_resource_server", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildResourceServer { tf_id: id.into(), identifier: "i".into() }.build(s),
        prim: [
            allow_offline_access, enforce_policies, identifier, name, signing_alg,
            skip_consent_for_verifiable_first_party_clients, token_dialect, token_lifetime,
            token_lifetime_for_web,
        ],
        other: [];

        resource_server_scope: "auth0_resource_server_scope", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildResourceServerScope {
            tf_id: id.into(),
            resource_server_identifier: "i".into(),
            scope: "s".into(),
        }
        .build(s),
        prim: [description, resource_server_identifier, scope],
        other: [];

        role: "auth0_role", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildRole { tf_id: id.into(), name: "n".into() }.build(s),
        prim: [description, id, name],
        other: [];

        role_permission: "auth0_role_permission", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildRolePermission {
            tf_id: id.into(),
            permission: "p".into(),
            resource_server_identifier: "i".into(),
            role_id: "r".into(),
        }
        .build(s),
        prim: [permission, resource_server_identifier, role_id],
        other: [];

        tenant: "auth0_tenant", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildTenant { tf_id: id.into() }.build(s),
        prim: [friendly_name, picture_url],
        other: [flags];

        guardian: "auth0_guardian", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildGuardian { tf_id: id.into(), policy: "p".into() }.build(s),
        prim: [otp, policy, recovery_code],
        other: [webauthn_platform, webauthn_roaming];

        trigger_action: "auth0_trigger_action", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildTriggerAction {
            tf_id: id.into(),
            action_id: "a".into(),
            trigger: "t".into(),
        }
        .build(s),
        prim: [action_id, display_name, trigger],
        other: [];

        branding: "auth0_branding", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildBranding { tf_id: id.into() }.build(s),
        prim: [favicon_url, logo_url],
        other: [colors, universal_login];

        branding_theme: "auth0_branding_theme", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildBrandingTheme { tf_id: id.into() }.build(s),
        prim: [display_name],
        other: [borders, colors, fonts, page_background, widget];

        connection: "auth0_connection", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildConnection { tf_id: id.into(), name: "n".into(), strategy: "auth0".into() }.build(s),
        prim: [name, strategy],
        other: [options];

        custom_domain: "auth0_custom_domain", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildCustomDomain { tf_id: id.into(), domain: "d".into(), type_: "auth0_managed_certs".into() }.build(s),
        prim: [domain, tls_policy, type_],
        other: [];

        custom_domain_default: "auth0_custom_domain_default", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildCustomDomainDefault { tf_id: id.into(), domain: "d".into() }.build(s),
        prim: [domain],
        other: [];

        flow: "auth0_flow", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildFlow { tf_id: id.into(), name: "n".into() }.build(s),
        prim: [actions, id, name],
        other: [];

        flow_vault_connection: "auth0_flow_vault_connection", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildFlowVaultConnection { tf_id: id.into(), app_id: "AUTH0".into(), name: "n".into() }.build(s),
        prim: [app_id, id, name],
        other: [];

        form: "auth0_form", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildForm { tf_id: id.into(), name: "n".into() }.build(s),
        prim: [ending, id, name, nodes, start],
        other: [languages];

        prompt: "auth0_prompt", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildPrompt { tf_id: id.into() }.build(s),
        prim: [identifier_first, universal_login_experience],
        other: [];
    }

    data_template! {
        data_connection: "auth0_connection", BuildProviderAuth0,
        |s: &mut Stack, id: &str| BuildDataConnection { tf_id: id.into() }.build(s),
        prim: [id, name],
        other: [];
    }
}

mod cloudflare {
    use super::*;
    use crate::tfschema::cloudflare::*;

    resource_template! {
        dns_record: "cloudflare_dns_record", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildDnsRecord {
            tf_id: id.into(),
            name: "n".into(),
            ttl: 1.0.into(),
            type_: "CNAME".into(),
            zone_id: "z".into(),
        }
        .build(s),
        prim: [comment, content, name, proxied, ttl, type_, zone_id],
        other: [];

        pages_domain: "cloudflare_pages_domain", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildPagesDomain {
            tf_id: id.into(),
            account_id: "a".into(),
            name: "n".into(),
            project_name: "p".into(),
        }
        .build(s),
        prim: [account_id, name, project_name],
        other: [];

        ruleset: "cloudflare_ruleset", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildRuleset {
            tf_id: id.into(),
            kind: "zone".into(),
            name: "n".into(),
            phase: "http_request_dynamic_redirect".into(),
        }
        .build(s),
        prim: [description, kind, name, phase, zone_id],
        other: [rules];

        web_analytics_site: "cloudflare_web_analytics_site", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildWebAnalyticsSite { tf_id: id.into(), account_id: "a".into() }.build(s),
        prim: [account_id, auto_install, enabled, host, zone_tag],
        other: [];

        workers_custom_domain: "cloudflare_workers_custom_domain", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildWorkersCustomDomain {
            tf_id: id.into(),
            account_id: "a".into(),
            hostname: "h".into(),
            service: "s".into(),
        }
        .build(s),
        prim: [account_id, hostname, service, zone_id],
        other: [];

        workers_route: "cloudflare_workers_route", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildWorkersRoute {
            tf_id: id.into(),
            pattern: "p".into(),
            zone_id: "z".into(),
        }
        .build(s),
        prim: [pattern, script, zone_id],
        other: [];

        zero_trust_access_application: "cloudflare_zero_trust_access_application", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildZeroTrustAccessApplication { tf_id: id.into() }.build(s),
        prim: [
            account_id, app_launcher_visible, aud, domain, enable_binding_cookie,
            http_only_cookie_attribute, name, same_site_cookie_attribute, session_duration, type_,
        ],
        other: [destinations, policies];

        zero_trust_access_policy: "cloudflare_zero_trust_access_policy", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildZeroTrustAccessPolicy {
            tf_id: id.into(),
            account_id: "a".into(),
            decision: "allow".into(),
            name: "n".into(),
        }
        .build(s),
        prim: [account_id, decision, id, name],
        other: [include];

        zone_setting: "cloudflare_zone_setting", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildZoneSetting {
            tf_id: id.into(),
            setting_id: "ssl".into(),
            value: serde_json::json!("strict").into(),
            zone_id: "z".into(),
        }
        .build(s),
        prim: [setting_id, value, zone_id],
        other: [];

        email_routing_address: "cloudflare_email_routing_address", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildEmailRoutingAddress { tf_id: id.into(), account_id: "a".into(), email: "e".into() }.build(s),
        prim: [account_id, email],
        other: [];

        email_routing_dns: "cloudflare_email_routing_dns", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildEmailRoutingDns { tf_id: id.into(), zone_id: "z".into() }.build(s),
        prim: [name, zone_id],
        other: [];

        email_routing_rule: "cloudflare_email_routing_rule", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildEmailRoutingRule { tf_id: id.into(), actions: vec![], matchers: vec![], zone_id: "z".into() }.build(s),
        prim: [enabled, name, zone_id],
        other: [actions, matchers];

        email_routing_settings: "cloudflare_email_routing_settings", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildEmailRoutingSettings { tf_id: id.into(), zone_id: "z".into() }.build(s),
        prim: [zone_id],
        other: [];

        email_sending_subdomain: "cloudflare_email_sending_subdomain", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildEmailSendingSubdomain { tf_id: id.into(), name: "n".into(), zone_id: "z".into() }.build(s),
        prim: [dkim_selector, name, return_path_domain, zone_id],
        other: [];

        notification_policy: "cloudflare_notification_policy", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildNotificationPolicy { tf_id: id.into(), account_id: "a".into(), alert_type: "t".into(), mechanisms: BuildNotificationPolicy_Mechanisms {}.build(), name: "n".into() }.build(s),
        prim: [account_id, alert_type, description, enabled, name],
        other: [filters, mechanisms];

        r2_bucket: "cloudflare_r2_bucket", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildR2Bucket { tf_id: id.into(), account_id: "a".into(), name: "n".into() }.build(s),
        prim: [account_id, name],
        other: [];

        r2_bucket_lifecycle: "cloudflare_r2_bucket_lifecycle", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildR2BucketLifecycle { tf_id: id.into(), account_id: "a".into(), bucket_name: "b".into() }.build(s),
        prim: [account_id, bucket_name],
        other: [rules];

        r2_custom_domain: "cloudflare_r2_custom_domain", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildR2CustomDomain { tf_id: id.into(), account_id: "a".into(), bucket_name: "b".into(), domain: "d".into(), enabled: true.into(), zone_id: "z".into() }.build(s),
        prim: [account_id, bucket_name, domain, enabled, min_tls, zone_id],
        other: [];
    }

    data_template! {
        data_account_members: "cloudflare_account_members", BuildProviderCloudflare,
        |s: &mut Stack, id: &str| BuildDataAccountMembers { tf_id: id.into() }.build(s),
        prim: [account_id],
        other: [result];
    }
}

mod github {
    use super::*;
    use crate::tfschema::github::*;

    resource_template! {
        repository: "github_repository", BuildProviderGithub,
        |s: &mut Stack, id: &str| BuildRepository { tf_id: id.into(), name: "n".into() }.build(s),
        prim: [
            allow_auto_merge, allow_merge_commit, allow_rebase_merge, allow_squash_merge,
            allow_update_branch, archive_on_destroy, archived, delete_branch_on_merge,
            description, has_discussions, has_issues, has_projects, has_wiki, homepage_url,
            is_template, merge_commit_message, merge_commit_title, name,
            squash_merge_commit_message, squash_merge_commit_title, visibility,
            web_commit_signoff_required,
        ],
        other: [security_and_analysis];

        repository_dependabot_security_updates: "github_repository_dependabot_security_updates", BuildProviderGithub,
        |s: &mut Stack, id: &str| BuildRepositoryDependabotSecurityUpdates {
            tf_id: id.into(),
            enabled: true.into(),
            repository: "r".into(),
        }
        .build(s),
        prim: [enabled, repository],
        other: [];

        repository_environment: "github_repository_environment", BuildProviderGithub,
        |s: &mut Stack, id: &str| BuildRepositoryEnvironment {
            tf_id: id.into(),
            environment: "e".into(),
            repository: "r".into(),
        }
        .build(s),
        prim: [can_admins_bypass, environment, prevent_self_review, repository, wait_timer],
        other: [deployment_branch_policy];

        repository_environment_deployment_policy: "github_repository_environment_deployment_policy", BuildProviderGithub,
        |s: &mut Stack, id: &str| BuildRepositoryEnvironmentDeploymentPolicy {
            tf_id: id.into(),
            environment: "e".into(),
            repository: "r".into(),
        }
        .build(s),
        prim: [branch_pattern, environment, repository],
        other: [];

        repository_ruleset: "github_repository_ruleset", BuildProviderGithub,
        |s: &mut Stack, id: &str| BuildRepositoryRuleset {
            tf_id: id.into(),
            enforcement: "active".into(),
            name: "n".into(),
            repository: "r".into(),
            target: "branch".into(),
        }
        .build(s),
        prim: [enforcement, name, repository, target],
        other: [bypass_actors, conditions, rules];

        repository_vulnerability_alerts: "github_repository_vulnerability_alerts", BuildProviderGithub,
        |s: &mut Stack, id: &str| BuildRepositoryVulnerabilityAlerts { tf_id: id.into(), repository: "r".into() }.build(s),
        prim: [enabled, repository],
        other: [];
    }
}

/// Every generated resource and data source has a row above, so a new one
/// can't be added without its template being tested.
#[test]
fn every_generated_type_has_a_row() -> anyhow::Result<()> {
    let schema = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tfschema");
    for (provider, rows, data_rows) in [
        ("auth0", auth0::ROWS, auth0::DATA_ROWS),
        ("cloudflare", cloudflare::ROWS, cloudflare::DATA_ROWS),
        ("github", github::ROWS, &[]),
    ] {
        let mut resources = BTreeSet::new();
        let mut data_sources = BTreeSet::new();
        for entry in std::fs::read_dir(schema.join(provider))? {
            let code = std::fs::read_to_string(entry?.path())?;
            resources.extend(generated_type(&code, "extract_resource_type"));
            data_sources.extend(generated_type(&code, "extract_datasource_type"));
        }
        let rows: BTreeSet<String> = rows.iter().map(ToString::to_string).collect();
        let data_rows: BTreeSet<String> = data_rows.iter().map(ToString::to_string).collect();
        assert_eq!(
            resources, rows,
            "resources generated for {provider}, and their rows"
        );
        assert_eq!(
            data_sources, data_rows,
            "data sources generated for {provider}, and their rows"
        );
    }
    Ok(())
}

/// The Terraform type a generated file's `function` returns.
fn generated_type(code: &str, function: &str) -> Option<String> {
    let (_, body) = code.split_once(&format!("fn {function}("))?;
    body.split('"').nth(1).map(str::to_string)
}

/// Every provider setting the bindings carry lands in the `provider` block
/// under its alias. The values are placeholders: the stacks keep credentials
/// out of the synthesized files.
#[test]
fn provider_settings_are_written_under_the_alias() -> anyhow::Result<()> {
    let mut stack = BuildStack {}.build();
    crate::tfschema::auth0::BuildProviderAuth0 {}
        .build(&mut stack)
        .set_alias("a")
        .set_api_token("placeholder")
        .set_audience("audience")
        .set_cli_login(false)
        .set_client_assertion_private_key("placeholder")
        .set_client_assertion_signing_alg("RS256")
        .set_client_id("id")
        .set_client_secret("placeholder")
        .set_custom_domain_header("header")
        .set_debug(true)
        .set_domain("example.auth0.com")
        .set_dynamic_credentials(false);
    crate::tfschema::cloudflare::BuildProviderCloudflare {}
        .build(&mut stack)
        .set_alias("c")
        .set_api_key("placeholder")
        .set_api_token("placeholder")
        .set_api_user_service_key("placeholder")
        .set_base_url("https://api.example.com")
        .set_email("agent@example.com")
        .set_max_backoff(30.0)
        .set_min_backoff(1.0)
        .set_retries(3.0)
        .set_rps(4.0)
        .set_user_agent_operator_suffix("jimhillr");
    crate::tfschema::github::BuildProviderGithub {}
        .build(&mut stack)
        .set_alias("g")
        .set_base_url("https://api.example.com")
        .set_cache_path("/tmp/cache")
        .set_insecure(false)
        .set_legacy_client(false)
        .set_max_per_page(100.0)
        .set_max_retries(3.0)
        .set_organization("org")
        .set_owner("owner")
        .set_parallel_requests(false)
        .set_read_delay_ms(0.0)
        .set_retry_delay_ms(1000.0)
        .set_retryable_errors(vec![terrars::PrimField::from(502.0)])
        .set_token("placeholder")
        .set_write_delay_ms(1000.0);

    let json = synthesize(&stack)?;
    let auth0 = &json["provider"]["auth0"][0];
    assert_eq!(auth0["alias"], "a");
    assert_eq!(auth0["domain"], "example.auth0.com");
    assert_eq!(auth0["debug"], true);
    assert_eq!(auth0.as_object().map(serde_json::Map::len), Some(12));
    let cloudflare = &json["provider"]["cloudflare"][0];
    assert_eq!(cloudflare["alias"], "c");
    assert_eq!(cloudflare["email"], "agent@example.com");
    assert_eq!(cloudflare["rps"], 4.0);
    assert_eq!(cloudflare.as_object().map(serde_json::Map::len), Some(11));
    let github = &json["provider"]["github"][0];
    assert_eq!(github["alias"], "g");
    assert_eq!(github["retryable_errors"], json!([502.0]));
    assert_eq!(github["max_per_page"], 100.0);
    assert_eq!(github.as_object().map(serde_json::Map::len), Some(15));
    Ok(())
}
