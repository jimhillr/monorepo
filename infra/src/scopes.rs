//! `infra scopes --check`: does each stack's read credential declare every
//! permission its plan needs, and its apply credential every permission
//! its everyday applies need (secrets decision 0004, phase 0)?
//!
//! A plan refreshes every resource in the stack, so the read credential must
//! be able to read every resource type the stack manages. On 2026-12-12 the
//! cloudflare stack gained `cloudflare_workers_custom_domain` (#1469) and
//! the auth0 stack the sign-in page (#1449) before their read tokens could
//! read them, and every plan after failed. This check fails the PR instead.

use crate::declared::{Credential, Declarations, Level};
use crate::guard;
use anyhow::{Context, bail};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// One permission, in the vendor's own spelling.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Permission {
    /// A Cloudflare permission group on the account.
    CloudflareAccount(&'static str),
    /// A Cloudflare permission group on the account's zones.
    CloudflareZone(&'static str),
    /// An Auth0 Management API scope.
    Auth0(&'static str),
    /// A GitHub App permission.
    Github(&'static str),
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CloudflareAccount(p) => write!(f, "scopes.account {p:?}"),
            Self::CloudflareZone(p) => write!(f, "scopes.zone {p:?}"),
            Self::Auth0(p) => write!(f, "scopes.auth0 {p:?}"),
            Self::Github(p) => write!(f, "scopes.github {p:?}"),
        }
    }
}

impl Permission {
    fn held_by(&self, c: &Credential) -> bool {
        let has = |list: &[String], p: &str| list.iter().any(|x| x == p);
        match self {
            Self::CloudflareAccount(p) => has(&c.scopes.account, p),
            Self::CloudflareZone(p) => has(&c.scopes.zone, p),
            Self::Auth0(p) => has(&c.scopes.auth0, p),
            Self::Github(p) => has(&c.scopes.github, p),
        }
    }
}

use Permission::{Auth0, CloudflareAccount as Account, CloudflareZone as Zone, Github};

/// What reading and changing one resource needs.
struct Need {
    read: Vec<Permission>,
    write: Vec<Permission>,
}

fn need(read: &[Permission], write: &[Permission]) -> Need {
    Need {
        read: read.to_vec(),
        write: write.to_vec(),
    }
}

/// The permissions a resource needs, from the vendor's API reference (the
/// `x-api-token-group` of each endpoint the provider calls, for
/// Cloudflare). `None` means nobody has mapped the type yet: add it here in
/// the PR that first uses it.
fn needs(kind: &str, resource: &Value) -> Option<Need> {
    match kind.split('_').next() {
        Some("cloudflare") => cloudflare_needs(kind, resource),
        Some("auth0") => auth0_needs(kind),
        Some("github") => github_needs(kind),
        _ => None,
    }
}

fn cloudflare_needs(kind: &str, resource: &Value) -> Option<Need> {
    Some(match kind {
        "cloudflare_dns_record" | "cloudflare_dns_records" => {
            need(&[Zone("DNS Read")], &[Zone("DNS Write")])
        }
        "cloudflare_zone_setting" => need(
            &[Zone("Zone Settings Read")],
            &[Zone("Zone Settings Write")],
        ),
        "cloudflare_pages_domain" => need(&[Account("Pages Read")], &[Account("Pages Write")]),
        // Web Analytics (the RUM API) takes Account Settings.
        "cloudflare_web_analytics_site" => need(
            &[Account("Account Settings Read")],
            &[Account("Account Settings Write")],
        ),
        "cloudflare_workers_custom_domain" => need(
            &[Account("Workers Scripts Read")],
            &[Account("Workers Scripts Write")],
        ),
        // A bucket, its lifecycle rules and its custom domain (zones.rs,
        // `Target::Bucket`): the R2 groups are account-wide, with no narrower scope.
        "cloudflare_r2_custom_domain"
        | "cloudflare_r2_bucket"
        | "cloudflare_r2_bucket_lifecycle" => need(
            &[Account("Workers R2 Storage Read")],
            &[Account("Workers R2 Storage Write")],
        ),
        "cloudflare_workers_route" => need(
            &[Zone("Workers Routes Read")],
            &[Zone("Workers Routes Write")],
        ),
        "cloudflare_zero_trust_access_application" | "cloudflare_zero_trust_access_policy" => need(
            &[Account("Access: Apps and Policies Read")],
            &[Account("Access: Apps and Policies Write")],
        ),
        // Sign-in email (email_sending.rs): the sending domain and the DNS
        // records Cloudflare makes for it. Cloudflare offers the Email Sending
        // groups at account scope only, though the API path names a zone.
        "cloudflare_email_sending_subdomain" => need(
            &[Account("Email Sending Read")],
            &[Account("Email Sending Write")],
        ),
        // Email Routing (email_routing.rs): turning it on is a zone
        // setting, destinations live on the account and rules on the zone.
        "cloudflare_email_routing_settings" | "cloudflare_email_routing_dns" => need(
            &[Zone("Zone Settings Read")],
            &[Zone("Zone Settings Write")],
        ),
        "cloudflare_email_routing_address" => need(
            &[Account("Email Routing Addresses Read")],
            &[Account("Email Routing Addresses Write")],
        ),
        "cloudflare_email_routing_rule" => need(
            &[Zone("Email Routing Rules Read")],
            &[Zone("Email Routing Rules Write")],
        ),
        // The billing alert (billing_alert.rs) and the members it mails:
        // Account Settings covers both.
        "cloudflare_notification_policy" | "cloudflare_account_members" => need(
            &[Account("Account Settings Read")],
            &[Account("Account Settings Write")],
        ),
        // A ruleset's permission depends on its phase.
        "cloudflare_ruleset" if resource["phase"] == "http_request_dynamic_redirect" => need(
            &[Zone("Dynamic URL Redirects Read")],
            &[Zone("Dynamic URL Redirects Write")],
        ),
        // Rate limiting rules are WAF rules to the API.
        "cloudflare_ruleset" if resource["phase"] == "http_ratelimit" => {
            need(&[Zone("Zone WAF Read")], &[Zone("Zone WAF Write")])
        }
        _ => return None,
    })
}

fn auth0_needs(kind: &str) -> Option<Need> {
    let (read, update): (&[&'static str], &[&'static str]) = match kind {
        "auth0_client" => (&["read:clients"], &["update:clients"]),
        "auth0_resource_server" | "auth0_resource_server_scope" => {
            (&["read:resource_servers"], &["update:resource_servers"])
        }
        "auth0_role" | "auth0_role_permission" => (&["read:roles"], &["update:roles"]),
        "auth0_action" | "auth0_trigger_action" => (&["read:actions"], &["update:actions"]),
        // The provider reads the custom domain to place the sign-in page.
        "auth0_branding" | "auth0_branding_theme" => (
            &["read:branding", "read:custom_domains"],
            &["update:branding"],
        ),
        "auth0_custom_domain" | "auth0_custom_domain_default" => {
            (&["read:custom_domains"], &["update:custom_domains"])
        }
        "auth0_tenant" => (&["read:tenant_settings"], &["update:tenant_settings"]),
        // The email-verify form, its Flows and their vault connection.
        "auth0_form" => (&["read:forms"], &["create:forms", "update:forms"]),
        "auth0_flow" => (&["read:flows"], &["create:flows", "update:flows"]),
        "auth0_flow_vault_connection" => (
            &["read:flows_vault_connections"],
            &[
                "create:flows_vault_connections",
                "update:flows_vault_connections",
            ],
        ),
        // The database connection (passkeys) and the sign-in prompt settings.
        // Auth0 asks for separate scopes to read and change a connection's
        // options. Only the credential-level apply holds the read one: it
        // also shows a social connection's client secret, and every pull
        // request can use the read credential (plan_rules handles the plan).
        "auth0_connection" => (
            &["read:connections"],
            &["update:connections", "update:connections_options"],
        ),
        "auth0_prompt" => (&["read:prompts"], &["update:prompts"]),
        // The second factors and the tenant-wide MFA policy.
        "auth0_guardian" => (
            &["read:guardian_factors", "read:mfa_policies"],
            &["update:guardian_factors", "update:mfa_policies"],
        ),
        _ => return None,
    };
    let read: Vec<Permission> = read.iter().map(|s| Auth0(s)).collect();
    let mut write = vec![read[0].clone()];
    write.extend(update.iter().map(|s| Auth0(s)));
    Some(need(&read, &write))
}

/// The github stack only plans with the read App; every change is a
/// credential change (decision 0010).
fn github_needs(kind: &str) -> Option<Need> {
    matches!(
        kind,
        "github_repository"
            | "github_repository_dependabot_security_updates"
            | "github_repository_environment"
            | "github_repository_environment_deployment_policy"
            | "github_repository_ruleset"
            | "github_repository_vulnerability_alerts"
    )
    .then(|| {
        need(
            &[Github("administration:read"), Github("metadata:read")],
            &[],
        )
    })
}

/// Whether an everyday apply (the `infra` environment) may change this
/// type, rather than only a credential-level apply (decision 0010).
fn applied_by_everyday_apply(kind: &str) -> bool {
    kind == "auth0_client"
        || !guard::CREDENTIAL_TYPE_PREFIXES
            .iter()
            .any(|p| kind.starts_with(p))
}

/// Every `(mode, type, name, body)` in a synthesized stack.
fn resources(json: &Value) -> Vec<(&'static str, &str, &str, &Value)> {
    let mut out = Vec::new();
    for (mode, block) in [("resource", &json["resource"]), ("data", &json["data"])] {
        let types = block.as_object().into_iter().flatten();
        for (kind, items) in types {
            let items = items.as_object().into_iter().flatten();
            out.extend(items.map(|(name, body)| (mode, kind.as_str(), name.as_str(), body)));
        }
    }
    out
}

/// The credential a finding names: its id and the secrets it writes.
fn label(c: &Credential) -> String {
    format!("{} ({})", c.id, c.secrets.join(", "))
}

/// Every finding for one synthesized stack.
pub fn check_stack(stack: &str, json: &Value, declared: &Declarations) -> Vec<String> {
    let mut findings = BTreeSet::new();
    let applies = declared.for_stack(stack, Level::Apply);
    let Some(read) = declared.for_stack(stack, Level::Read).into_iter().next() else {
        return vec![format!(
            "{stack}: no read credential in infra/docs/secrets.toml has stack = {stack:?}"
        )];
    };
    for (mode, kind, name, body) in resources(json) {
        let Some(need) = needs(kind, body) else {
            findings.insert(format!(
                "{stack}: {mode} {kind}.{name}: no known permissions; add {kind} to `needs` in infra/src/scopes.rs from the vendor's API reference"
            ));
            continue;
        };
        let gaps = need.read.iter().filter(|p| !p.held_by(read));
        findings
            .extend(gaps.map(|p| format!("{stack}: {} can't read {kind}: add {p}", label(read))));
        if mode == "data" || !applied_by_everyday_apply(kind) {
            continue;
        }
        for apply in &applies {
            let gaps = need.write.iter().filter(|p| !p.held_by(apply));
            findings.extend(
                gaps.map(|p| format!("{stack}: {} can't change {kind}: add {p}", label(apply))),
            );
        }
    }
    findings.into_iter().collect()
}

/// Check every stack under `out` against the declarations.
pub fn check(out: &Path, declared: &Declarations) -> anyhow::Result<Vec<String>> {
    let mut findings = Vec::new();
    let mut stacks: Vec<_> = std::fs::read_dir(out)
        .with_context(|| format!("reading {}", out.display()))?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .collect();
    stacks.sort_by_key(std::fs::DirEntry::file_name);
    for entry in stacks {
        let stack = entry.file_name().to_string_lossy().to_string();
        let path = entry.path().join("main.tf.json");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let json: Value = serde_json::from_str(&text)
            .with_context(|| format!("{} isn't JSON", path.display()))?;
        findings.extend(check_stack(&stack, &json, declared));
    }
    Ok(findings)
}

/// `infra scopes --check`.
pub fn run(out: &Path, secrets: &Path) -> anyhow::Result<()> {
    let declared = Declarations::load(secrets)?;
    let findings = check(out, &declared)?;
    for f in &findings {
        eprintln!("{f}");
    }
    if !findings.is_empty() {
        bail!(
            "{} scope gap(s): declare them in {} in this PR; Infra Mint gives the tokens the new scopes once it lands",
            findings.len(),
            secrets.display()
        );
    }
    println!("scopes: every stack's credentials declare what it needs");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declared::DEFAULT_PATH;
    use serde_json::json;

    fn declared() -> anyhow::Result<Declarations> {
        Declarations::load(Path::new(DEFAULT_PATH))
    }

    /// The credential-level apply mints a short-lived token in
    /// `scripts/tofu.sh` with its own list of permission groups. It must be
    /// exactly jimhillr-infra-apply's: on 2026-12-22 it lacked Email Routing,
    /// and the apply that turns on privacy@ routing got a 403.
    #[test]
    fn the_ephemeral_apply_token_has_the_apply_credential_scopes() -> anyhow::Result<()> {
        let script = include_str!("../scripts/tofu.sh");
        let list = |marker: &str| -> BTreeSet<String> {
            script
                .lines()
                .find(|l| l.trim_start().starts_with("for name in ") && l.contains(marker))
                .unwrap_or_default()
                .split('"')
                .skip(1)
                .step_by(2)
                .map(str::to_string)
                .collect()
        };
        let d = declared()?;
        let apply = d
            .credential
            .iter()
            .find(|c| c.id == "cloudflare-infra-apply")
            .context("no cloudflare-infra-apply credential")?;
        let set = |v: &[String]| v.iter().cloned().collect::<BTreeSet<_>>();
        assert_eq!(
            list("\"Account Settings Write\""),
            set(&apply.scopes.account)
        );
        assert_eq!(list("\"Zone Read\""), set(&apply.scopes.zone));
        Ok(())
    }

    #[test]
    fn the_committed_stacks_have_no_scope_gaps() -> anyhow::Result<()> {
        let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("out");
        assert_eq!(check(&out, &declared()?)?, Vec::<String>::new());
        Ok(())
    }

    /// Today's break: a Workers custom domain the read token couldn't read.
    #[test]
    fn a_read_gap_fails() -> anyhow::Result<()> {
        let mut d = declared()?;
        for c in &mut d.credential {
            c.scopes.account.retain(|p| p != "Workers Scripts Read");
        }
        let stack = json!({"resource": {"cloudflare_workers_custom_domain": {"pane": {}}}});
        let findings = check_stack("cloudflare", &stack, &d);
        assert_eq!(
            findings,
            vec![
                "cloudflare: cloudflare-infra-read (CLOUDFLARE_INFRA_READ_TOKEN) can't read cloudflare_workers_custom_domain: add scopes.account \"Workers Scripts Read\""
            ]
        );
        Ok(())
    }

    #[test]
    fn an_apply_gap_fails_only_for_everyday_applies() -> anyhow::Result<()> {
        let mut d = declared()?;
        for c in &mut d.credential {
            c.scopes.auth0.retain(|p| p != "update:clients");
        }
        let stack = json!({"resource": {
            "auth0_client": {"a": {}},
            "auth0_role": {"r": {}},
        }});
        let findings = check_stack("auth0", &stack, &d);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("auth0-infra-apply"), "{findings:?}");
        Ok(())
    }

    #[test]
    fn an_unmapped_type_or_ruleset_phase_fails() -> anyhow::Result<()> {
        let d = declared()?;
        let stack = json!({"resource": {
            "cloudflare_r2_bucket_sippy": {"b": {}},
            "cloudflare_ruleset": {"waf": {"phase": "http_request_firewall_custom"}},
        }});
        let findings = check_stack("cloudflare", &stack, &d);
        assert_eq!(findings.len(), 2, "{findings:?}");
        assert!(findings.iter().all(|f| f.contains("no known permissions")));
        Ok(())
    }

    #[test]
    fn a_stack_without_a_read_credential_fails() -> anyhow::Result<()> {
        let findings = check_stack("zones", &json!({}), &declared()?);
        assert!(findings[0].contains("no read credential"), "{findings:?}");
        Ok(())
    }
}
