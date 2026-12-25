//! Plan guards (decision 0007, item 6): `infra guard <plan.json>` reads the
//! JSON of a saved plan (`tofu show -json plan.tfplan`) and fails it when:
//!
//! - IAC-001: it deletes or replaces a resource that holds data, or one of a
//!   type not in [`DELETABLE_TYPES`] (infra decision 0003). Other deletes
//!   pass, and [`deletes`] reports them so the PR states their downtime.
//! - IAC-002: any value the provider marks sensitive would be in state,
//!   whoever set it. Secrets never go in git or state, even encrypted.
//! - IAC-003: it would leave more resources than a free-tier budget allows
//!   (the budgets in `standards/radar/limits.toml`, the same ones
//!   `free-tiers.sh` reads), or any resource of a type that can bill.
//! - IAC-004: it uses a provider or resource type that isn't allowlisted.
//! - IAC-005: it touches the `infra-credentials` environment, which IaC never
//!   manages (decision 0010, item 7), or lets anyone not in [`DOORS`] bypass a
//!   ruleset (infra decision 0002).
//! - IAC-006: an active ruleset turns on a rule a gate push would trip without
//!   every door, which would lock the merge gate out of main (infra decision
//!   0002).
//!
//! [`credential_changes`] also reports, without failing, whether a plan
//! changes a credential, so the workflows send it to the `infra-credentials`
//! environment, where it waits for Jim's second approval (decision 0010).

use anyhow::Context;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

/// Providers the stacks may use, by their full registry address.
pub const ALLOWED_PROVIDERS: &[&str] = &[
    "registry.opentofu.org/auth0/auth0",
    "registry.opentofu.org/cloudflare/cloudflare",
    "registry.opentofu.org/integrations/github",
];

/// Resource types the stacks may manage. Add a type here in the same PR that
/// first uses it, after checking it can't bill.
/// The GitHub types are repository settings on a public repo, which are
/// free (code security included).
pub const ALLOWED_RESOURCE_TYPES: &[&str] = &[
    "auth0_action",
    "auth0_branding",
    "auth0_branding_theme",
    "auth0_client",
    // Free: the database connection, its passkeys included (sign-in
    // methods, not MFA factors). Its paid methods fail IAC-003.
    "auth0_connection",
    "auth0_custom_domain",
    // Free: which of the tenant's domains Auth0's emails link to.
    "auth0_custom_domain_default",
    // Free: Forms and Flows are on every Auth0 plan, the free one included;
    // the email-verify form sends through the tenant's email provider.
    "auth0_flow",
    "auth0_flow_vault_connection",
    "auth0_form",
    "auth0_guardian",
    // Free: the Universal Login prompt settings (identifier first).
    "auth0_prompt",
    "auth0_resource_server",
    "auth0_resource_server_scope",
    "auth0_role",
    "auth0_role_permission",
    "auth0_tenant",
    "auth0_trigger_action",
    "cloudflare_dns_record",
    // Free on every plan: Email Routing only forwards mail
    // (stacks/email_routing.rs).
    "cloudflare_email_routing_address",
    "cloudflare_email_routing_dns",
    "cloudflare_email_routing_rule",
    "cloudflare_email_routing_settings",
    // Bills per email only on Workers Paid (3,000 a month included, then
    // $0.35 per 1,000), held by cost/budgets/cloudflare.toml and the
    // billing alert; on Workers Free it sends only to verified addresses
    // and can't bill.
    "cloudflare_email_sending_subdomain",
    // Free: an alert definition.
    "cloudflare_notification_policy",
    "cloudflare_pages_domain",
    // R2 (standards decision 0047, Jim 2026-12-17): a bucket is free up to
    // 10 GB-month and its operations' free allowance, held by the
    // `r2_buckets` budget below, the R2 usage alerts and the Billing check;
    // its lifecycle rules and custom domain cost nothing.
    "cloudflare_r2_bucket",
    "cloudflare_r2_bucket_lifecycle",
    "cloudflare_r2_custom_domain",
    "cloudflare_ruleset",
    "cloudflare_web_analytics_site",
    "cloudflare_workers_custom_domain",
    // Free: a route only sends a host's requests to a Worker, whose
    // requests count against the Workers budget either way.
    "cloudflare_workers_route",
    "cloudflare_zero_trust_access_application",
    "cloudflare_zero_trust_access_policy",
    "cloudflare_zone_setting",
    "github_repository",
    "github_repository_dependabot_security_updates",
    "github_repository_environment",
    "github_repository_environment_deployment_policy",
    "github_repository_ruleset",
    "github_repository_vulnerability_alerts",
];

/// Allowlisted types that hold no data, so the plan may delete or replace them
/// (infra decision 0003). Every other type is treated as holding data and
/// IAC-001 fails its delete: deny by default, so a newly allowlisted type
/// is protected until someone checks it and adds it here.
///
/// Left out on purpose, because they hold something the code can't bring
/// back: `auth0_tenant` (users, logs, keys), `auth0_role` (who holds it
/// lives only in Auth0), `github_repository` (history, issues, releases),
/// `github_repository_environment` (its secrets and deployment history) and
/// `cloudflare_web_analytics_site` (its analytics history).
pub const DELETABLE_TYPES: &[&str] = &[
    "auth0_action",
    "auth0_branding",
    "auth0_branding_theme",
    "auth0_client",
    "auth0_custom_domain",
    // Only a choice of domain; a delete leaves the live choice as it is.
    "auth0_custom_domain_default",
    // Definitions only; the vault connection is left out, as it holds the
    // key Infra Mint put in it.
    "auth0_flow",
    "auth0_form",
    "auth0_resource_server",
    "auth0_resource_server_scope",
    "auth0_role_permission",
    "auth0_trigger_action",
    "cloudflare_dns_record",
    // Holds only whether its owner clicked Cloudflare's verification
    // link; no mail. Jim, 2026-12-23: no forwarding to a personal inbox, so
    // the unverified one #1918 made is deleted.
    "cloudflare_email_routing_address",
    "cloudflare_email_routing_rule",
    "cloudflare_notification_policy",
    "cloudflare_pages_domain",
    // Rules and the domain only; the bucket and its objects are not these
    // resources. `cloudflare_r2_bucket` holds data and is left out.
    "cloudflare_r2_bucket_lifecycle",
    "cloudflare_r2_custom_domain",
    "cloudflare_ruleset",
    "cloudflare_workers_custom_domain",
    "cloudflare_zero_trust_access_application",
    "cloudflare_zero_trust_access_policy",
    "cloudflare_zone_setting",
    "github_repository_dependabot_security_updates",
    "github_repository_environment_deployment_policy",
    "github_repository_ruleset",
    "github_repository_vulnerability_alerts",
];

/// Resource types that are free only up to a budget, and the
/// `standards/radar/limits.toml` key that holds it. A Cron Trigger resource
/// counts each of its `schedules`, a ruleset each of its `rules`.
pub const BUDGETED_TYPES: &[(&str, &str)] = &[
    ("cloudflare_pages_project", "pages_projects"),
    ("cloudflare_worker", "workers"),
    ("cloudflare_workers_script", "workers"),
    ("cloudflare_workers_cron_trigger", "cron_triggers"),
    ("cloudflare_dns_record", "dns_records_per_zone"),
    // A Workers custom domain makes its own DNS record in the zone.
    ("cloudflare_workers_custom_domain", "dns_records_per_zone"),
    // An R2 custom domain makes its own DNS record in the zone too.
    ("cloudflare_r2_custom_domain", "dns_records_per_zone"),
    ("cloudflare_r2_bucket", "r2_buckets"),
    ("cloudflare_pages_domain", "pages_custom_domains"),
    ("cloudflare_ruleset", "single_redirect_rules"),
];

/// The budget a ruleset of another phase counts against instead of
/// `single_redirect_rules`.
pub const RULESET_PHASE_BUDGETS: &[(&str, &str)] = &[("http_ratelimit", "rate_limiting_rules")];

fn ruleset_budget(resource: &Value) -> Option<&'static str> {
    if str_field(resource, "type") != "cloudflare_ruleset" {
        return None;
    }
    let phase = resource.pointer("/values/phase").and_then(Value::as_str)?;
    RULESET_PHASE_BUDGETS
        .iter()
        .find(|(p, _)| *p == phase)
        .map(|(_, key)| *key)
}

/// Resource type prefixes that can bill, so IaC never creates them, even if
/// someone allowlists one by mistake.
pub const BILLABLE_TYPE_PREFIXES: &[&str] = &[
    "cloudflare_r2_",
    "cloudflare_account_subscription",
    "cloudflare_zone_subscription",
    "cloudflare_argo_",
    "cloudflare_load_balancer",
    "cloudflare_spectrum_",
    "cloudflare_logpush_",
    "cloudflare_workers_for_platforms_",
];

/// Types under a [`BILLABLE_TYPE_PREFIXES`] prefix that can't bill by
/// themselves. An R2 custom domain only serves a bucket: the domain and its
/// egress are free, and the bucket's storage and reads count against the R2
/// budgets in `standards/radar/limits.toml` (standards decision 0047, Jim
/// 2026-12-17). A bucket bills only past its free allowance, and counts
/// against the `r2_buckets` budget in [`BUDGETED_TYPES`].
pub const FREE_UNDER_BILLABLE_PREFIX: &[&str] = &[
    "cloudflare_r2_bucket",
    "cloudflare_r2_bucket_lifecycle",
    "cloudflare_r2_custom_domain",
];

/// One reason a plan fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: &'static str,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error[{}] {}", self.id, self.message)
    }
}

fn finding(id: &'static str, message: String) -> Finding {
    Finding { id, message }
}

/// Free-tier budgets, by `limits.toml` key.
pub type Budgets = BTreeMap<String, u64>;

/// Read the budgets from `limits.toml`: each `[[limit]]`'s `budget`, or its
/// `free` limit when it has no budget.
pub fn read_budgets(path: &Path) -> anyhow::Result<Budgets> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    parse_budgets(&text).with_context(|| format!("parsing {}", path.display()))
}

fn parse_budgets(text: &str) -> anyhow::Result<Budgets> {
    let doc: toml::Table = text.parse()?;
    let mut budgets = Budgets::new();
    for limit in doc
        .get("limit")
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
    {
        let Some(key) = limit.get("key").and_then(|k| k.as_str()) else {
            continue;
        };
        let number = limit
            .get("budget")
            .or_else(|| limit.get("free"))
            .and_then(|n| n.as_integer());
        if let Some(n) = number.and_then(|n| u64::try_from(n).ok()) {
            budgets.insert(key.to_string(), n);
        }
    }
    Ok(budgets)
}

/// Every check, over one plan.
pub fn check(plan: &Value, budgets: &Budgets) -> Vec<Finding> {
    let mut findings = Vec::new();
    findings.extend(no_data_lost(plan));
    findings.extend(no_sensitive_values(plan));
    findings.extend(within_budgets(plan, budgets));
    findings.extend(allowlisted(plan));
    findings.extend(gate_untouched(plan));
    findings
}

pub fn resource_changes(plan: &Value) -> impl Iterator<Item = &Value> {
    plan.get("resource_changes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

pub fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

pub fn actions(change: &Value) -> Vec<&str> {
    change
        .pointer("/change/actions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Every managed resource the plan deletes, alone or as half of a replace.
fn deleted(plan: &Value) -> impl Iterator<Item = &Value> {
    resource_changes(plan)
        .filter(|change| str_field(change, "mode") != "data" && actions(change).contains(&"delete"))
}

fn delete_verb(change: &Value) -> &'static str {
    if actions(change).contains(&"create") {
        "replaces"
    } else {
        "deletes"
    }
}

/// IAC-001: no delete or replace of a resource that holds data (infra
/// decision 0003). A type not in [`DELETABLE_TYPES`] counts as holding data.
fn no_data_lost(plan: &Value) -> Vec<Finding> {
    deleted(plan)
        .filter(|change| !DELETABLE_TYPES.contains(&str_field(change, "type")))
        .map(|change| {
            finding(
                "IAC-001",
                format!(
                    "the plan {} {}, which holds data (or isn't in DELETABLE_TYPES): move its data out and retire it through the cleanup plan, or keep it (infra decision 0003)",
                    delete_verb(change),
                    str_field(change, "address")
                ),
            )
        })
        .collect()
}

/// One resource a plan deletes or replaces that holds no data. The guard
/// passes it; the workflows label the PR `iac-delete` and its description
/// says what goes down and for how long (infra decision 0003).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Delete {
    pub address: String,
    pub kind: String,
    /// `deletes` or `replaces`.
    pub verb: String,
}

/// Every delete or replace in the plan that IAC-001 lets through.
pub fn deletes(plan: &Value) -> Vec<Delete> {
    deleted(plan)
        .filter(|change| DELETABLE_TYPES.contains(&str_field(change, "type")))
        .map(|change| Delete {
            address: str_field(change, "address").to_string(),
            kind: str_field(change, "type").to_string(),
            verb: delete_verb(change).to_string(),
        })
        .collect()
}

/// The top-level attributes of `sensitive` (an `after_sensitive` value) that
/// hold a sensitive value anywhere inside them.
fn sensitive_attributes(sensitive: &Value) -> Vec<&str> {
    fn any_true(v: &Value) -> bool {
        match v {
            Value::Bool(b) => *b,
            Value::Array(items) => items.iter().any(any_true),
            Value::Object(map) => map.values().any(any_true),
            _ => false,
        }
    }
    sensitive
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| any_true(v))
        .map(|(k, _)| k.as_str())
        .collect()
}

/// Attributes a provider marks sensitive that hold no secret, so they may
/// be in state. Each needs a reason.
pub const NOT_SECRET: &[(&str, &str, &str)] = &[
    (
        "cloudflare_email_routing_address",
        "email",
        "where the gate's address forwards: the account member's address with the +jimhillr tag, private but no credential (email_routing.rs)",
    ),
    (
        "cloudflare_email_routing_rule",
        "actions",
        "the forward action's destination, the tagged address above, private but no credential (email_routing.rs)",
    ),
    (
        "auth0_client",
        "signing_keys",
        "the tenant's public signing certificates (`cert`, `pkcs7`); the Management API never returns the private key",
    ),
    (
        "cloudflare_notification_policy",
        "mechanisms",
        "who gets the billing alert: an account member's email address, private but no credential; `sensitive()` in billing_alert.rs only keeps it out of public plan logs",
    ),
];

fn is_set(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Array(items)) => !items.is_empty(),
        Some(Value::Object(map)) => !map.is_empty(),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

pub fn is_unknown(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(b)) => *b,
        Some(Value::Array(items)) => items.iter().any(|v| is_unknown(Some(v))),
        Some(Value::Object(map)) => map.values().any(|v| is_unknown(Some(v))),
        _ => false,
    }
}

/// Whether any value under the `mask` (the plan's `after_sensitive` for one
/// attribute) is set or unknown. Only the sensitive leaves count, so a block
/// with one sensitive field (the guardian's `duo.secret_key`) passes while
/// that field is empty, even though the block itself is present.
fn sensitive_held(after: Option<&Value>, mask: &Value, unknown: Option<&Value>) -> bool {
    match mask {
        Value::Bool(true) => is_set(after) || is_unknown(unknown),
        Value::Array(masks) => masks.iter().enumerate().any(|(i, m)| {
            sensitive_held(
                after.and_then(|a| a.get(i)),
                m,
                unknown.and_then(|u| u.get(i)),
            )
        }),
        Value::Object(masks) => masks.iter().any(|(k, m)| {
            sensitive_held(
                after.and_then(|a| a.get(k)),
                m,
                unknown.and_then(|u| u.get(k)),
            )
        }),
        _ => false,
    }
}

/// IAC-002: no secret value in state, ever, even encrypted (Jim,
/// 2026-11-26). Fails on any attribute the provider marks sensitive that
/// holds a value, or will once applied (a token or client secret the vendor
/// generates), whether our configuration set it or not. Write-only
/// attributes never reach state, so they pass. The only exceptions are the
/// [`NOT_SECRET`] attributes.
fn no_sensitive_values(plan: &Value) -> Vec<Finding> {
    let mut findings = Vec::new();
    for change in resource_changes(plan) {
        let Some(after) = change.pointer("/change/after").filter(|a| !a.is_null()) else {
            continue;
        };
        let Some(sensitive) = change.pointer("/change/after_sensitive") else {
            continue;
        };
        let address = str_field(change, "address");
        let kind = str_field(change, "type");
        let unknown = change.pointer("/change/after_unknown");
        for attribute in sensitive_attributes(sensitive) {
            if NOT_SECRET
                .iter()
                .any(|(t, a, _)| *t == kind && *a == attribute)
            {
                continue;
            }
            let held = sensitive_held(
                after.get(attribute),
                &sensitive[attribute],
                unknown.and_then(|u| u.get(attribute)),
            );
            if held {
                findings.push(finding(
                    "IAC-002",
                    format!(
                        "{address} would keep the sensitive attribute `{attribute}` in state; secrets never go in git or OpenTofu state, even encrypted"
                    ),
                ));
            }
        }
    }
    findings
}

/// Every resource in `planned_values`, the state the plan leads to.
fn planned_resources(plan: &Value) -> Vec<&Value> {
    fn walk<'a>(module: &'a Value, out: &mut Vec<&'a Value>) {
        out.extend(
            module
                .get("resources")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|r| str_field(r, "mode") != "data"),
        );
        for child in module
            .get("child_modules")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    if let Some(root) = plan.pointer("/planned_values/root_module") {
        walk(root, &mut out);
    }
    out
}

/// Whether the Auth0 plan includes MFA factors. Auth0 Free includes none:
/// WebAuthn and email or SMS codes are metered as Enterprise MFA and
/// authenticator-app codes as Pro MFA (Jim, 2026-12-15, after the tenant
/// showed both as "not included in your subscription"). Turn it on only
/// with the plan change that pays for them.
pub const AUTH0_PLAN_INCLUDES_MFA: bool = false;

/// The paid sign-in settings an `auth0_connection` or `auth0_prompt`
/// turns on: codes by text (billed per message through an SMS provider)
/// and the biometrics-first page, which needs a paid MFA factor. The
/// password dictionary, personal-info check, history and custom length
/// are paid too. Passkeys
/// and passwords are free on every plan.
fn paid_auth0_sign_in(resource: &Value) -> Vec<&'static str> {
    let v = resource.get("values").unwrap_or(&Value::Null);
    let mut paid = Vec::new();
    let sms = v
        .pointer("/options/0/authentication_methods/0/phone_otp/0/enabled")
        .is_some_and(|e| e == &Value::Bool(true));
    if sms {
        paid.push("phone_otp");
    }
    if v.get("webauthn_platform_first_factor") == Some(&Value::Bool(true)) {
        paid.push("webauthn_platform_first_factor");
    }
    // Auth0's paid "password-advanced-options" (403 on Free, Infra Apply
    // run 49679478128).
    let set = |block: &str, key: &str| {
        v.pointer(&format!("/options/0/{block}/0/{key}"))
            .is_some_and(|x| !x.is_null() && x != &Value::Bool(false))
    };
    for (block, key) in [
        ("password_dictionary", "enable"),
        ("password_no_personal_info", "enable"),
        ("password_history", "enable"),
        ("password_complexity_options", "min_length"),
    ] {
        if set(block, key) {
            paid.push(block);
        }
    }
    paid
}

/// The paid second factors an `auth0_guardian` resource turns on.
fn paid_auth0_factors(resource: &Value) -> Vec<&'static str> {
    const FLAGS: &[&str] = &["otp", "recovery_code", "email"];
    const BLOCKS: &[&str] = &[
        "webauthn_roaming",
        "webauthn_platform",
        "phone",
        "push",
        "duo",
    ];
    let v = resource.get("values").unwrap_or(&Value::Null);
    let flag_on = |key: &&&str| v.get(**key) == Some(&Value::Bool(true));
    let block_on = |key: &&&str| {
        v.get(**key)
            .and_then(Value::as_array)
            .is_some_and(|blocks| {
                blocks
                    .iter()
                    .any(|b| b.get("enabled").is_none_or(|e| e == &Value::Bool(true)))
            })
    };
    FLAGS
        .iter()
        .filter(flag_on)
        .chain(BLOCKS.iter().filter(block_on))
        .copied()
        .collect()
}

/// IAC-003: nothing that can bill, and budgeted types within their budget
/// once the plan is applied. The budgets are account-wide, so this counts
/// only what IaC manages; `free-tiers.sh` still counts what wrangler creates.
fn within_budgets(plan: &Value, budgets: &Budgets) -> Vec<Finding> {
    let resources = planned_resources(plan);
    let mut findings = Vec::new();
    let mut counts: BTreeMap<&str, u64> = BTreeMap::new();
    for resource in &resources {
        let kind = str_field(resource, "type");
        if matches!(kind, "auth0_connection" | "auth0_prompt") && !AUTH0_PLAN_INCLUDES_MFA {
            let paid = paid_auth0_sign_in(resource);
            if !paid.is_empty() {
                findings.push(finding(
                    "IAC-003",
                    format!(
                        "{} turns on {}: paid sign-in the Auth0 plan doesn't include (infra/src/stacks/auth0_passkeys.rs)",
                        str_field(resource, "address"),
                        paid.join(", ")
                    ),
                ));
            }
        }
        if kind == "auth0_guardian" && !AUTH0_PLAN_INCLUDES_MFA {
            let factors = paid_auth0_factors(resource);
            if !factors.is_empty() {
                findings.push(finding(
                    "IAC-003",
                    format!(
                        "{} turns on {}: paid MFA factors the Auth0 plan doesn't include (infra/src/stacks/auth0_mfa.rs)",
                        str_field(resource, "address"),
                        factors.join(", ")
                    ),
                ));
            }
        }
        if BILLABLE_TYPE_PREFIXES.iter().any(|p| kind.starts_with(p))
            && !FREE_UNDER_BILLABLE_PREFIX.contains(&kind)
        {
            findings.push(finding(
                "IAC-003",
                format!(
                    "{} is a {kind}, which can bill; IaC uses free resources only",
                    str_field(resource, "address")
                ),
            ));
        }
        if let Some((_, key)) = BUDGETED_TYPES.iter().find(|(t, _)| *t == kind) {
            let key = ruleset_budget(resource).unwrap_or(key);
            let list = match kind {
                "cloudflare_workers_cron_trigger" => Some("/values/schedules"),
                "cloudflare_ruleset" => Some("/values/rules"),
                _ => None,
            };
            let n = list.map_or(1, |pointer| {
                resource
                    .pointer(pointer)
                    .and_then(Value::as_array)
                    .map_or(1, |s| s.len() as u64)
            });
            *counts.entry(key).or_default() += n;
        }
    }
    for (key, count) in counts {
        match budgets.get(key) {
            Some(budget) if count <= *budget => {}
            Some(budget) => findings.push(finding(
                "IAC-003",
                format!("the plan leaves {count} {key}; the budget is {budget} (standards/radar/limits.toml)"),
            )),
            None => findings.push(finding(
                "IAC-003",
                format!("no budget for {key} in standards/radar/limits.toml"),
            )),
        }
    }
    findings
}

/// IAC-004: only allowlisted providers and resource types.
fn allowlisted(plan: &Value) -> Vec<Finding> {
    let mut findings = Vec::new();
    for change in resource_changes(plan) {
        let address = str_field(change, "address");
        let provider = str_field(change, "provider_name");
        if !ALLOWED_PROVIDERS.contains(&provider) {
            findings.push(finding(
                "IAC-004",
                format!("{address} uses the provider {provider}, which is not allowlisted in infra/src/guard.rs"),
            ));
        }
        let kind = str_field(change, "type");
        if str_field(change, "mode") != "data" && !ALLOWED_RESOURCE_TYPES.contains(&kind) {
            findings.push(finding(
                "IAC-004",
                format!("{address} is a {kind}, which is not allowlisted in infra/src/guard.rs"),
            ));
        }
    }
    findings
}

/// The GitHub environment that holds the credential-capable tokens and
/// Jim's second approval (decision 0010). IaC never manages it.
pub const CREDENTIALS_ENVIRONMENT: &str = "infra-credentials";

/// Resource type prefixes whose every create or update is a credential
/// change (decision 0010's table). Every GitHub type is here: GitHub can't
/// separate repo settings from rulesets and secrets, so the `github` stack
/// always needs the second approval.
pub const CREDENTIAL_TYPE_PREFIXES: &[&str] = &[
    "auth0_action",
    // The sign-in page: its template is HTML around the password box, and
    // the custom domain is where people type passwords, so both get the
    // second approval (the prefix covers auth0_branding_theme too).
    "auth0_branding",
    "auth0_client_credentials",
    "auth0_client_grant",
    "auth0_resource_server",
    "auth0_connection",
    "auth0_custom_domain",
    // The email-verify form on the sign-in page, its Flows and the vault
    // connection holding the key that marks an email verified (the prefix
    // covers auth0_flow_vault_connection too).
    "auth0_flow",
    "auth0_form",
    // How people prove who they are: the second factors and the MFA policy.
    "auth0_guardian",
    // The sign-in page's flow (identifier first, which passkeys need).
    "auth0_prompt",
    "auth0_role",
    // The tenant's settings hold session lifetimes and sign-in flags.
    "auth0_tenant",
    "auth0_trigger_action",
    "auth0_user_permission",
    "auth0_user_role",
    "cloudflare_api_token",
    "cloudflare_account_token",
    "cloudflare_account_member",
    // Not `cloudflare_email_sending_`: a sending domain holds no secret,
    // and the everyday apply token already holds Email Sending Write, so
    // the second approval would protect nothing (and the bootstrap token
    // has no Email Sending grant: Infra Apply run 49568928980).
    "cloudflare_zero_trust_access_",
    "cloudflare_access_",
    "github_",
];

/// `auth0_client` attributes that hold no credential, so an update that
/// changes only these is everyday IaC. Creating a client, or changing any
/// other attribute (grant types, authentication method, app type, token
/// settings), is a credential change. A list of what's safe, not of what
/// isn't, so a new provider attribute counts as a credential until it is
/// added here.
pub const AUTH0_CLIENT_NOT_CREDENTIAL: &[&str] = &[
    "allowed_clients",
    "allowed_logout_urls",
    "allowed_origins",
    "callbacks",
    "client_id",
    "description",
    "id",
    "initiate_login_uri",
    "logo_uri",
    "name",
    "web_origins",
];

/// One credential change in a plan.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CredentialChange {
    pub address: String,
    pub kind: String,
    pub actions: Vec<String>,
    /// The attributes that change (all of them for a create).
    pub attributes: Vec<String>,
}

/// The top-level attributes whose value differs between `before` and
/// `after`, or that are unknown until apply.
pub fn changed_attributes(change: &Value) -> Vec<String> {
    let empty = serde_json::Map::new();
    let object = |pointer: &str| {
        change
            .pointer(pointer)
            .and_then(Value::as_object)
            .unwrap_or(&empty)
    };
    let (before, after, unknown) = (
        object("/change/before"),
        object("/change/after"),
        object("/change/after_unknown"),
    );
    let mut keys: Vec<&String> = before.keys().chain(after.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|k| before.get(*k) != after.get(*k) || is_unknown(unknown.get(*k)))
        .cloned()
        .collect()
}

/// Every create or update in the plan that changes a credential (decision
/// 0010). Reads, no-ops and imports that change nothing are not changes.
/// An empty list means the plan may apply in the everyday `infra`
/// environment; otherwise it applies only in `infra-credentials`, after
/// Jim approves the run.
pub fn credential_changes(plan: &Value) -> Vec<CredentialChange> {
    let mut out = Vec::new();
    for change in resource_changes(plan) {
        if str_field(change, "mode") == "data" {
            continue;
        }
        let acts = actions(change);
        if !acts.iter().any(|a| *a == "create" || *a == "update") {
            continue;
        }
        let kind = str_field(change, "type");
        let attributes = changed_attributes(change);
        let credential = if kind == "auth0_client" {
            acts.contains(&"create")
                || attributes
                    .iter()
                    .any(|a| !AUTH0_CLIENT_NOT_CREDENTIAL.contains(&a.as_str()))
        } else {
            CREDENTIAL_TYPE_PREFIXES.iter().any(|p| kind.starts_with(p))
        };
        if credential {
            out.push(CredentialChange {
                address: str_field(change, "address").to_string(),
                kind: kind.to_string(),
                actions: acts.iter().map(|a| a.to_string()).collect(),
                attributes,
            });
        }
    }
    out
}

/// The `jimhillr-gate` GitHub App (forge decision 0005), the merge gate's
/// only writer of main. Its ID isn't a secret.
pub const GATE_APP: f64 = 5_981_137.0;

/// One actor that may bypass the rulesets on `main`: a door in a
/// deny-by-default wall (infra decision 0002).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Door {
    /// Who it is, for people reading plans and findings.
    pub who: &'static str,
    /// GitHub's actor type, such as `Integration` for a GitHub App.
    pub actor_type: &'static str,
    /// The App ID for an `Integration`, the user ID for a `User`.
    pub actor_id: f64,
    /// `always`, `pull_request` or `exempt`.
    pub bypass_mode: &'static str,
}

/// Every door into `main` (infra decision 0002). Each ruleset on `main` that
/// a gate push could break lists exactly these (IAC-006), and no ruleset may
/// list anyone else (IAC-005). Adding a door is a change to Jim's rules: it
/// needs his approval of the PR, which says so in its Attention section, and
/// his second approval of the apply (decision 0010).
pub const DOORS: &[Door] = &[Door {
    who: "jimhillr-gate App",
    actor_type: "Integration",
    actor_id: GATE_APP,
    bypass_mode: "always",
}];

/// Ruleset rules the gate never trips: it only fast-forwards main and never
/// deletes it, so a ruleset with only these may have no doors at all.
pub const RULES_THE_GATE_NEVER_TRIPS: &[&str] = &["deletion", "non_fast_forward"];

/// A bypass list's actors as `(type, id, mode)`, with IDs as numbers.
fn actors(list: Option<&Value>) -> Vec<(String, Option<f64>, String)> {
    list.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|x| {
            (
                str_field(x, "actor_type").to_string(),
                x.get("actor_id").and_then(Value::as_f64),
                str_field(x, "bypass_mode").to_string(),
            )
        })
        .collect()
}

fn door_key(door: &Door) -> (String, Option<f64>, String) {
    (
        door.actor_type.to_string(),
        Some(door.actor_id),
        door.bypass_mode.to_string(),
    )
}

/// Whether a set rule (`true`, or a non-empty block) is in `rules`.
fn is_on(value: &Value) -> bool {
    match value {
        Value::Bool(b) => *b,
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
        _ => false,
    }
}

/// The rules a ruleset turns on, by name, from its plan's `after`.
fn rules_on(after: &Value) -> Vec<String> {
    let mut on: Vec<String> = after
        .get("rules")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .flat_map(|rules| rules.iter())
        .filter(|(_, v)| is_on(v))
        .map(|(k, _)| k.clone())
        .collect();
    on.sort();
    on.dedup();
    on
}

/// IAC-005 and IAC-006 over every ruleset a plan creates or updates
/// (infra decision 0002):
///
/// - IAC-005: its bypass list names someone who isn't in [`DOORS`].
/// - IAC-006: it is active and turns on a rule a gate push would trip,
///   but doesn't list every door, so it would lock the gate out of main
///   (the 2026-12-08 `CI` ruleset stop).
pub fn ruleset_findings(plan: &Value) -> Vec<Finding> {
    let doors: Vec<_> = DOORS.iter().map(door_key).collect();
    let mut findings = Vec::new();
    for change in resource_changes(plan) {
        let acts = actions(change);
        if str_field(change, "type") != "github_repository_ruleset"
            || !acts.iter().any(|a| *a == "create" || *a == "update")
        {
            continue;
        }
        let address = str_field(change, "address");
        let Some(after) = change.pointer("/change/after") else {
            continue;
        };
        let listed = actors(after.get("bypass_actors"));
        for actor in listed.iter().filter(|a| !doors.contains(a)) {
            findings.push(finding(
                "IAC-005",
                format!(
                    "{address} lets {} {} bypass it ({}), which isn't a door in `DOORS`; only Jim opens a door into main (infra decision 0002)",
                    actor.0,
                    actor.1.map_or_else(|| "?".to_string(), |id| id.to_string()),
                    actor.2,
                ),
            ));
        }
        let tripping: Vec<String> = rules_on(after)
            .into_iter()
            .filter(|r| !RULES_THE_GATE_NEVER_TRIPS.contains(&r.as_str()))
            .collect();
        let active = str_field(after, "enforcement") == "active";
        let missing: Vec<&str> = DOORS
            .iter()
            .filter(|d| !listed.contains(&door_key(d)))
            .map(|d| d.who)
            .collect();
        if active && !tripping.is_empty() && !missing.is_empty() {
            findings.push(finding(
                "IAC-006",
                format!(
                    "{address} turns on {} without the door(s) {}, so the gate couldn't land on main; give it every door in `DOORS` (infra decision 0002)",
                    tripping.join(", "),
                    missing.join(", "),
                ),
            ));
        }
    }
    findings
}

/// IAC-005: IaC never manages its own gate (decision 0010, item 7): no
/// change to the `infra-credentials` environment, its secrets, variables
/// or deployment policies. Ruleset bypass lists are checked by
/// [`ruleset_findings`].
fn gate_untouched(plan: &Value) -> Vec<Finding> {
    let mut findings = Vec::new();
    for change in resource_changes(plan) {
        let acts = actions(change);
        if str_field(change, "mode") == "data" || acts.iter().all(|a| *a == "no-op" || *a == "read")
        {
            continue;
        }
        if !str_field(change, "type").starts_with("github_") {
            continue;
        }
        let address = str_field(change, "address");
        let names_gate = ["/change/before/environment", "/change/after/environment"]
            .iter()
            .any(|p| change.pointer(p).and_then(Value::as_str) == Some(CREDENTIALS_ENVIRONMENT));
        if names_gate {
            findings.push(finding(
                "IAC-005",
                format!(
                    "{address} changes the `{CREDENTIALS_ENVIRONMENT}` environment, which holds Jim's second approval; IaC never manages it (decision 0010)"
                ),
            ));
        }
    }
    findings.extend(ruleset_findings(plan));
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(name: &str) -> anyhow::Result<Value> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/plans")
            .join(name);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        Ok(serde_json::from_str(&text)?)
    }

    fn budgets() -> anyhow::Result<Budgets> {
        read_budgets(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../standards/radar/limits.toml"))
    }

    fn ids(findings: &[Finding]) -> Vec<&str> {
        findings.iter().map(|f| f.id).collect()
    }

    #[test]
    fn importing_and_updating_auth0_clients_passes() -> anyhow::Result<()> {
        let findings = check(&plan("auth0-import.json")?, &budgets()?);
        assert!(findings.is_empty(), "{findings:?}");
        Ok(())
    }

    #[test]
    fn deleting_a_resource_without_data_passes_and_is_reported() -> anyhow::Result<()> {
        let json = plan("delete.json")?;
        let findings = check(&json, &budgets()?);
        assert!(findings.is_empty(), "{findings:?}");
        let found = deletes(&json);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].address, "auth0_client.cookbook");
        assert_eq!(found[0].verb, "deletes");
        Ok(())
    }

    #[test]
    fn replacing_a_resource_without_data_passes_and_is_reported() -> anyhow::Result<()> {
        let json = plan("replace.json")?;
        let findings = check(&json, &budgets()?);
        assert!(findings.is_empty(), "{findings:?}");
        let found = deletes(&json);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].verb, "replaces");
        Ok(())
    }

    #[test]
    fn deleting_or_replacing_a_resource_with_data_fails() -> anyhow::Result<()> {
        let json = plan("delete-data.json")?;
        let findings = check(&json, &budgets()?);
        assert_eq!(ids(&findings), ["IAC-001", "IAC-001"]);
        assert!(
            findings[0]
                .message
                .contains("deletes github_repository.monorepo")
        );
        assert!(findings[1].message.contains("replaces auth0_role.manager"));
        assert_eq!(deletes(&json), Vec::<Delete>::new());
        Ok(())
    }

    #[test]
    fn deletable_types_are_allowlisted_and_keep_data_types_out() {
        for kind in DELETABLE_TYPES {
            assert!(ALLOWED_RESOURCE_TYPES.contains(kind), "{kind}");
        }
        for kind in [
            "auth0_tenant",
            "auth0_role",
            "github_repository",
            "github_repository_environment",
            "cloudflare_web_analytics_site",
        ] {
            assert!(!DELETABLE_TYPES.contains(&kind), "{kind}");
        }
    }

    #[test]
    fn forgetting_with_a_removed_block_passes() -> anyhow::Result<()> {
        let findings = check(&plan("forget.json")?, &budgets()?);
        assert!(findings.is_empty(), "{findings:?}");
        Ok(())
    }

    #[test]
    fn any_sensitive_value_in_state_fails() -> anyhow::Result<()> {
        // One we set (`encryption_key`) and one the vendor generated
        // (`client_secret`): both would be in state.
        let findings = check(&plan("sensitive.json")?, &budgets()?);
        assert_eq!(ids(&findings), ["IAC-002", "IAC-002"]);
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("`encryption_key`"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("`client_secret`"))
        );
        Ok(())
    }

    fn guardian_plan(secret_key: &str) -> Value {
        serde_json::json!({
            "resource_changes": [{
                "address": "auth0_guardian.jimhillr",
                "type": "auth0_guardian",
                "change": {
                    "actions": ["no-op"],
                    "after": {
                        "duo": [{
                            "enabled": false,
                            "hostname": "",
                            "integration_key": "",
                            "secret_key": secret_key,
                        }],
                        "otp": true,
                    },
                    "after_sensitive": { "duo": [{ "secret_key": true }] },
                    "after_unknown": {},
                },
            }]
        })
    }

    #[test]
    fn a_block_whose_sensitive_field_is_empty_passes() {
        // The provider reads back a disabled Duo block with an empty
        // `secret_key` once the guardian exists (2026-12-12).
        assert!(no_sensitive_values(&guardian_plan("")).is_empty());
    }

    #[test]
    fn a_block_whose_sensitive_field_holds_a_value_fails() {
        let findings = no_sensitive_values(&guardian_plan("s3cret"));
        assert_eq!(ids(&findings), ["IAC-002"]);
        assert!(findings[0].message.contains("`duo`"));
    }

    #[test]
    fn a_generated_token_fails_before_it_exists() -> anyhow::Result<()> {
        // A new token's value is unknown at plan time and lands in state on
        // apply.
        let findings = no_sensitive_values(&plan("minted-token.json")?);
        assert_eq!(ids(&findings), ["IAC-002"]);
        assert!(findings[0].message.contains("cloudflare_api_token.deploy"));
        assert!(findings[0].message.contains("`value`"));
        Ok(())
    }

    #[test]
    fn write_only_and_public_sensitive_attributes_pass() -> anyhow::Result<()> {
        let findings = no_sensitive_values(&plan("not-secret.json")?);
        assert!(findings.is_empty(), "{findings:?}");
        Ok(())
    }

    #[test]
    fn pages_projects_past_the_budget_fail() -> anyhow::Result<()> {
        let mut budgets = budgets()?;
        budgets.insert("pages_projects".into(), 1);
        let findings = within_budgets(&plan("cloudflare.json")?, &budgets);
        assert_eq!(ids(&findings), ["IAC-003"]);
        assert!(
            findings[0]
                .message
                .contains("leaves 2 pages_projects; the budget is 1")
        );
        Ok(())
    }

    #[test]
    fn cron_triggers_count_each_schedule() -> anyhow::Result<()> {
        let mut budgets = budgets()?;
        budgets.insert("cron_triggers".into(), 2);
        let findings = within_budgets(&plan("cloudflare.json")?, &budgets);
        assert_eq!(ids(&findings), ["IAC-003"]);
        assert!(findings[0].message.contains("leaves 3 cron_triggers"));
        Ok(())
    }

    #[test]
    fn rate_limiting_rules_count_against_their_own_budget() -> anyhow::Result<()> {
        let ruleset = |phase: &str, rules: usize| {
            serde_json::json!({
                "address": format!("cloudflare_ruleset.{phase}"),
                "type": "cloudflare_ruleset",
                "values": {"phase": phase, "rules": vec![serde_json::json!({}); rules]},
            })
        };
        let plan = serde_json::json!({"planned_values": {"root_module": {"resources": [
            ruleset("http_request_dynamic_redirect", 2),
            ruleset("http_ratelimit", 2),
        ]}}});
        let findings = within_budgets(&plan, &budgets()?);
        assert_eq!(ids(&findings), ["IAC-003"], "{findings:?}");
        assert!(
            findings[0]
                .message
                .contains("leaves 2 rate_limiting_rules; the budget is 1")
        );
        Ok(())
    }

    fn guardian(values: Value) -> Value {
        serde_json::json!({"planned_values": {"root_module": {"resources": [{
            "address": "auth0_guardian.jimhillr",
            "type": "auth0_guardian",
            "values": values,
        }]}}})
    }

    #[test]
    fn paid_auth0_mfa_factors_fail_while_the_plan_includes_none() -> anyhow::Result<()> {
        let budgets = budgets()?;
        let on = guardian(serde_json::json!({
            "policy": "never", "otp": true, "recovery_code": false,
            "webauthn_roaming": [{"enabled": true}],
            "webauthn_platform": [{"enabled": false}],
        }));
        let findings = within_budgets(&on, &budgets);
        assert_eq!(ids(&findings), ["IAC-003"]);
        assert!(
            findings[0].message.contains("otp, webauthn_roaming"),
            "{findings:?}"
        );
        let off = guardian(serde_json::json!({
            "policy": "never", "otp": false, "recovery_code": false,
            "webauthn_roaming": [{"enabled": false}],
            "webauthn_platform": [{"enabled": false}],
        }));
        assert!(within_budgets(&off, &budgets).is_empty());
        Ok(())
    }

    #[test]
    fn the_committed_auth0_stack_turns_on_no_paid_factor() -> anyhow::Result<()> {
        let synth = crate::stacks::auth0::synth(&[], &[], &[])?;
        let values = synth.json["resource"]["auth0_guardian"]["jimhillr"].clone();
        assert!(paid_auth0_factors(&serde_json::json!({"values": values})).is_empty());
        Ok(())
    }

    #[test]
    fn passkeys_pass_but_paid_sign_in_fails() -> anyhow::Result<()> {
        let budgets = budgets()?;
        let synth = crate::stacks::auth0::synth(&[], &[], &[])?;
        let resource = |kind: &str, values: Value| {
            serde_json::json!({"planned_values": {"root_module": {"resources": [{
                "address": format!("{kind}.x"), "type": kind, "values": values,
            }]}}})
        };
        let committed = synth.json["resource"]["auth0_connection"]["username_password"].clone();
        assert!(
            within_budgets(&resource("auth0_connection", committed.clone()), &budgets).is_empty()
        );
        let prompt = synth.json["resource"]["auth0_prompt"]["jimhillr"].clone();
        assert!(within_budgets(&resource("auth0_prompt", prompt), &budgets).is_empty());

        let mut sms = committed;
        sms["options"][0]["authentication_methods"][0]["phone_otp"] =
            serde_json::json!([{"enabled": true}]);
        let findings = within_budgets(&resource("auth0_connection", sms), &budgets);
        assert_eq!(ids(&findings), ["IAC-003"]);
        assert!(findings[0].message.contains("phone_otp"), "{findings:?}");
        let mut dictionary =
            synth.json["resource"]["auth0_connection"]["username_password"].clone();
        dictionary["options"][0]["password_dictionary"] = serde_json::json!([{"enable": true}]);
        let findings = within_budgets(&resource("auth0_connection", dictionary), &budgets);
        assert_eq!(ids(&findings), ["IAC-003"]);
        assert!(
            findings[0].message.contains("password_dictionary"),
            "{findings:?}"
        );
        let first = resource(
            "auth0_prompt",
            serde_json::json!({"webauthn_platform_first_factor": true}),
        );
        assert_eq!(ids(&within_budgets(&first, &budgets)), ["IAC-003"]);
        Ok(())
    }

    #[test]
    fn billable_types_fail_and_are_not_allowlisted() -> anyhow::Result<()> {
        let findings = check(&plan("r2.json")?, &budgets()?);
        assert_eq!(ids(&findings), ["IAC-003", "IAC-004"]);
        Ok(())
    }

    /// R2 buckets, their lifecycle rules and custom domains pass IAC-003 up
    /// to the `r2_buckets` budget; one bucket past it fails, and another
    /// R2 type (Sippy migration) still can't be made.
    #[test]
    fn r2_buckets_pass_within_their_budget() -> anyhow::Result<()> {
        let budgets = budgets()?;
        let plan = |kinds: &[String]| {
            let resources: Vec<_> = kinds
                .iter()
                .enumerate()
                .map(|(i, kind)| serde_json::json!({"address": format!("{kind}.x{i}"), "type": kind, "values": {}}))
                .collect();
            serde_json::json!({"planned_values": {"root_module": {"resources": resources}}})
        };
        let one = [
            "cloudflare_r2_bucket",
            "cloudflare_r2_bucket_lifecycle",
            "cloudflare_r2_custom_domain",
        ]
        .map(String::from);
        assert!(within_budgets(&plan(&one), &budgets).is_empty());
        let budget = usize::try_from(*budgets.get("r2_buckets").context("no r2_buckets budget")?)?;
        let too_many = vec!["cloudflare_r2_bucket".to_string(); budget + 1];
        assert_eq!(
            ids(&within_budgets(&plan(&too_many), &budgets)),
            ["IAC-003"]
        );
        let sippy = ["cloudflare_r2_bucket_sippy".to_string()];
        assert_eq!(ids(&within_budgets(&plan(&sippy), &budgets)), ["IAC-003"]);
        Ok(())
    }

    #[test]
    fn other_providers_and_types_fail() -> anyhow::Result<()> {
        let findings = allowlisted(&plan("cloudflare.json")?);
        assert!(!findings.is_empty());
        assert!(findings.iter().all(|f| f.id == "IAC-004"));
        Ok(())
    }

    /// A real `tofu show -json` plan (OpenTofu 1.13.10, built-in
    /// `terraform_data`): one delete, one update of a value set from a
    /// sensitive variable, one create.
    #[test]
    fn real_opentofu_plan_is_read() -> anyhow::Result<()> {
        let findings = check(&plan("tofu-real.json")?, &budgets()?);
        let ids = ids(&findings);
        assert_eq!(ids.iter().filter(|id| **id == "IAC-001").count(), 1);
        assert_eq!(ids.iter().filter(|id| **id == "IAC-002").count(), 1);
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("deletes terraform_data.a"))
        );
        assert!(findings.iter().any(|f| {
            f.message
                .contains("terraform_data.b would keep the sensitive attribute `input`")
        }));
        Ok(())
    }

    #[test]
    fn budgets_come_from_limits_toml() -> anyhow::Result<()> {
        let budgets = budgets()?;
        for (_, key) in BUDGETED_TYPES.iter().chain(RULESET_PHASE_BUDGETS) {
            assert!(budgets.contains_key(*key), "no budget for {key}");
        }
        Ok(())
    }

    #[test]
    fn budget_falls_back_to_the_free_limit() -> anyhow::Result<()> {
        let budgets = parse_budgets(
            "[[limit]]\nkey = \"a\"\nfree = 5\nbudget = 3\n\n[[limit]]\nkey = \"b\"\nfree = 7\n",
        )?;
        assert_eq!(budgets.get("a"), Some(&3));
        assert_eq!(budgets.get("b"), Some(&7));
        Ok(())
    }

    #[test]
    fn every_type_the_stacks_use_is_allowlisted() -> anyhow::Result<()> {
        for stack in crate::stacks::all()? {
            for kind in stack
                .json
                .get("resource")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .map(|(k, _)| k.as_str())
            {
                assert!(
                    ALLOWED_RESOURCE_TYPES.contains(&kind),
                    "{kind} is not allowlisted"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn auth0_url_updates_are_not_credential_changes() -> anyhow::Result<()> {
        assert_eq!(credential_changes(&plan("auth0-import.json")?), []);
        Ok(())
    }

    #[test]
    fn creating_an_auth0_client_is_a_credential_change() -> anyhow::Result<()> {
        let changes = credential_changes(&plan("credential-auth0.json")?);
        let addresses: Vec<&str> = changes.iter().map(|c| c.address.as_str()).collect();
        assert_eq!(
            addresses,
            [
                "auth0_client.new_app",
                "auth0_client.cookbook",
                "auth0_client_grant.infra"
            ]
        );
        // The URL-only update in the same plan is not listed.
        assert_eq!(
            changes[1].attributes,
            ["callbacks", "token_endpoint_auth_method"]
        );
        Ok(())
    }

    #[test]
    fn tokens_and_access_are_credential_changes() -> anyhow::Result<()> {
        let changes = credential_changes(&plan("credential-cloudflare.json")?);
        let kinds: Vec<&str> = changes.iter().map(|c| c.kind.as_str()).collect();
        assert_eq!(
            kinds,
            [
                "cloudflare_api_token",
                "cloudflare_zero_trust_access_policy"
            ]
        );
        // The Pages project in the same plan is not a credential.
        assert!(credential_changes(&plan("cloudflare.json")?).is_empty());
        Ok(())
    }

    #[test]
    fn a_sending_domain_is_an_everyday_change() {
        let plan = serde_json::json!({"resource_changes": [{
            "address": "cloudflare_email_sending_subdomain.jimhillr_com",
            "type": "cloudflare_email_sending_subdomain",
            "change": {"actions": ["create"], "before": null, "after": {}},
        }]});
        assert!(credential_changes(&plan).is_empty());
    }

    #[test]
    fn every_github_change_is_a_credential_change() -> anyhow::Result<()> {
        let changes = credential_changes(&plan("gate.json")?);
        assert_eq!(changes.len(), 3);
        assert!(changes.iter().all(|c| c.kind.starts_with("github_")));
        Ok(())
    }

    #[test]
    fn the_github_stack_passes_and_always_needs_the_second_approval() -> anyhow::Result<()> {
        let plan = plan("github.json")?;
        let findings = check(&plan, &budgets()?);
        assert!(findings.is_empty(), "{findings:?}");
        let addresses: Vec<String> = credential_changes(&plan)
            .into_iter()
            .map(|c| c.address)
            .collect();
        assert_eq!(
            addresses,
            [
                "github_repository.jimhillr",
                "github_repository_vulnerability_alerts.jimhillr",
                "github_repository_dependabot_security_updates.jimhillr",
                "github_repository_ruleset.ci",
                "github_repository_ruleset.main",
                "github_repository_ruleset.main_history",
            ]
        );
        Ok(())
    }

    fn ruleset_change(actors: Value, rules: Value) -> Value {
        serde_json::json!({ "resource_changes": [{
            "address": "github_repository_ruleset.main",
            "mode": "managed",
            "type": "github_repository_ruleset",
            "change": {
                "actions": ["create"],
                "before": null,
                "after": { "name": "Main", "enforcement": "active", "bypass_actors": actors, "rules": [rules] },
            },
        }]})
    }

    fn gate_door() -> Value {
        serde_json::json!({ "actor_id": 5_981_137, "actor_type": "Integration", "bypass_mode": "always" })
    }

    #[test]
    fn a_door_outside_doors_fails() -> anyhow::Result<()> {
        let findings = gate_untouched(&plan("ruleset-bypass.json")?);
        assert!(ids(&findings).contains(&"IAC-005"), "{findings:?}");
        assert!(findings[0].message.contains("User 361315700"));
        let jim = serde_json::json!({ "actor_id": 361_315_700, "actor_type": "User", "bypass_mode": "always" });
        let both = ruleset_findings(&ruleset_change(
            serde_json::json!([gate_door(), jim]),
            serde_json::json!({ "update": true }),
        ));
        assert_eq!(ids(&both), ["IAC-005"]);
        Ok(())
    }

    #[test]
    fn the_gate_door_with_another_mode_is_not_the_gate_door() {
        let pr_only = serde_json::json!({ "actor_id": 5_981_137, "actor_type": "Integration", "bypass_mode": "pull_request" });
        let findings = ruleset_findings(&ruleset_change(
            serde_json::json!([pr_only]),
            serde_json::json!({ "update": true }),
        ));
        assert_eq!(ids(&findings), ["IAC-005", "IAC-006"]);
    }

    #[test]
    fn a_ruleset_that_locks_the_gate_out_fails() -> anyhow::Result<()> {
        // The 2026-12-08 stop: `CI` came back requiring a check, no bypass.
        let findings = gate_untouched(&plan("ci-ruleset-no-gate.json")?);
        assert_eq!(ids(&findings), ["IAC-006"]);
        assert!(findings[0].message.contains("required_status_checks"));
        assert!(findings[0].message.contains("jimhillr-gate App"));
        let update_only = ruleset_findings(&ruleset_change(
            serde_json::json!([]),
            serde_json::json!({ "update": true, "deletion": false, "pull_request": [] }),
        ));
        assert_eq!(ids(&update_only), ["IAC-006"]);
        Ok(())
    }

    #[test]
    fn history_rules_need_no_doors_and_the_doors_pass() {
        let history = ruleset_findings(&ruleset_change(
            serde_json::json!([]),
            serde_json::json!({ "deletion": true, "non_fast_forward": true, "update": false }),
        ));
        assert!(history.is_empty(), "{history:?}");
        let main = ruleset_findings(&ruleset_change(
            serde_json::json!([gate_door()]),
            serde_json::json!({ "update": true }),
        ));
        assert!(main.is_empty(), "{main:?}");
    }

    #[test]
    fn an_inactive_ruleset_without_doors_passes() {
        let mut plan = ruleset_change(serde_json::json!([]), serde_json::json!({ "update": true }));
        plan["resource_changes"][0]["change"]["after"]["enforcement"] = Value::from("evaluate");
        assert!(ruleset_findings(&plan).is_empty());
    }

    #[test]
    fn there_is_one_door_the_gate() {
        // A new door is Jim's call (infra decision 0002): change this test in
        // the same PR, and say so in its Attention section.
        assert_eq!(DOORS.len(), 1);
        assert_eq!(DOORS[0].actor_type, "Integration");
        assert_eq!(DOORS[0].actor_id, GATE_APP);
        assert_eq!(DOORS[0].bypass_mode, "always");
    }

    #[test]
    fn touching_the_gate_fails() -> anyhow::Result<()> {
        let findings = gate_untouched(&plan("gate.json")?);
        assert_eq!(ids(&findings), ["IAC-005", "IAC-005"]);
        assert!(
            findings[0]
                .message
                .contains("github_repository_environment.credentials")
        );
        assert!(findings[1].message.contains("isn't a door"));
        Ok(())
    }

    #[test]
    fn management_api_role_and_mfa_action_pass_guards_and_need_second_approval()
    -> anyhow::Result<()> {
        let plan = plan("credential-auth0-manager.json")?;
        let findings = check(&plan, &budgets()?);
        assert!(findings.is_empty(), "{findings:?}");
        let addresses: Vec<String> = credential_changes(&plan)
            .into_iter()
            .map(|c| c.address)
            .collect();
        assert_eq!(
            addresses,
            [
                "auth0_resource_server.cookbook_manage",
                "auth0_resource_server_scope.cookbook_manage",
                "auth0_role.cookbook_manager",
                "auth0_role_permission.cookbook_manager_manage",
                "auth0_action.require_mfa_for_managers",
                "auth0_trigger_action.post_login_require_mfa_for_managers",
            ]
        );
        Ok(())
    }

    #[test]
    fn pane_access_app_and_policies_pass_guards_and_need_second_approval() -> anyhow::Result<()> {
        let plan = plan("credential-cloudflare-access.json")?;
        let findings = check(&plan, &budgets()?);
        assert!(findings.is_empty(), "{findings:?}");
        let addresses: Vec<String> = credential_changes(&plan)
            .into_iter()
            .map(|c| c.address)
            .collect();
        assert_eq!(
            addresses,
            [
                "cloudflare_zero_trust_access_policy.pane_allow",
                "cloudflare_zero_trust_access_policy.pane_bypass",
                "cloudflare_zero_trust_access_application.pane",
                "cloudflare_zero_trust_access_application.pane_bypass",
            ]
        );
        Ok(())
    }
}
