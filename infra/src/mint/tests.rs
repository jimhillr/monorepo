//! `infra mint` against fake Cloudflare, Auth0, GitHub and keytool. The
//! fakes log what they were asked; the GitHub fake keeps each value it was
//! given on stdin, so the tests check every secret reaches the right place,
//! only when due, and never a log.

use super::io::{Http, Keystore, Store};
use super::*;
use crate::declared::{DEFAULT_PATH, Declarations};
use anyhow::Context as _;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// Cloudflare and Auth0, answering the calls the mint makes.
#[derive(Default)]
struct Vendors {
    calls: Vec<String>,
    /// When set, every token reaches every Worker: Cloudflare ignored the
    /// per-Worker resources.
    scoping_ignored: bool,
    /// Permission groups as `(id, name, scopes)`.
    groups: Vec<(&'static str, &'static str, Vec<&'static str>)>,
    /// Existing Cloudflare tokens.
    tokens: Vec<Value>,
    /// Existing Turnstile widgets.
    widgets: Vec<Value>,
    /// Existing Auth0 apps.
    clients: Vec<Value>,
    /// Existing Auth0 grants by client id.
    grants: BTreeMap<String, Value>,
    /// Management API calls (not logins) that answer 429 before any other.
    auth0_limited: u32,
    /// Existing Auth0 Flows vault connections.
    vaults: Vec<Value>,
    /// Auth0's email provider as the API shows it (never the password).
    email_provider: Option<Value>,
    /// The SMTP password Auth0 was last given.
    smtp_pass: Option<String>,
    /// Auth0 answers 400 to a `Name <address>` From.
    refuse_sender_name: bool,
    /// Worker secrets as `(worker, name) -> value`.
    worker_secrets: BTreeMap<(String, String), String>,
    /// The Cloudflare account's members.
    members: Vec<Value>,
    /// Workers no deploy has made yet: their secrets answer 404.
    missing_workers: Vec<String>,
}

const ACCT: &str = "com.cloudflare.api.account";
const ZONE: &str = "com.cloudflare.api.account.zone";
const WORKER: &str = "com.cloudflare.edge.worker.script";

fn groups() -> Vec<(&'static str, &'static str, Vec<&'static str>)> {
    let a = || vec![ACCT];
    let z = || vec![ZONE];
    vec![
        ("p1", "Pages Write", a()),
        ("w1", "Workers Scripts Write", a()),
        ("wr1", "Workers Scripts Read", a()),
        ("d1", "D1 Write", a()),
        ("r2w1", "Workers R2 Storage Write", a()),
        ("d1r1", "D1 Read", a()),
        ("r2r1", "Workers R2 Storage Read", a()),
        ("cw1", "Workers Containers Write", a()),
        ("a1", "Account Analytics Read", a()),
        ("r1", "Account Settings Read", vec![]),
        ("e1", "Account Settings Write", a()),
        ("zone-access-read", "Access: Apps and Policies Read", z()),
        ("acct-access-read", "Access: Apps and Policies Read", a()),
        ("zone-access-write", "Access: Apps and Policies Write", z()),
        ("acct-access-write", "Access: Apps and Policies Write", a()),
        ("b1", "Billing Read", a()),
        ("pr1", "Pages Read", a()),
        ("z1", "Zone Read", z()),
        ("dr1", "DNS Read", z()),
        ("dw1", "DNS Write", z()),
        ("zsr1", "Zone Settings Read", z()),
        ("zsw1", "Zone Settings Write", z()),
        ("rr1", "Dynamic URL Redirects Read", z()),
        ("rw1", "Dynamic URL Redirects Write", z()),
        ("ts1", "Turnstile Sites Write", a()),
        ("wrr1", "Workers Routes Read", z()),
        ("wrw1", "Workers Routes Write", z()),
        ("wafr1", "Zone WAF Read", z()),
        ("wafw1", "Zone WAF Write", z()),
        ("esr1", "Email Sending Read", a()),
        ("esw1", "Email Sending Write", a()),
        ("erar1", "Email Routing Addresses Read", a()),
        ("eraw1", "Email Routing Addresses Write", a()),
        ("errr1", "Email Routing Rules Read", z()),
        ("errw1", "Email Routing Rules Write", z()),
        ("we1", "Workers Editor", vec![ACCT, WORKER]),
    ]
}

fn member(email: &str, status: &str) -> Value {
    json!({"id": "m1", "email": email, "status": status, "user": {"email": email}})
}

impl Vendors {
    fn new() -> Self {
        let mut grants = BTreeMap::new();
        grants.insert("id-read".to_string(), json!({"id": "g-read", "scope": []}));
        // The mint's own bootstrap app, as its runbook makes it.
        grants.insert(
            "boot-id".to_string(),
            json!({"id": "g-boot", "scope": ["read:clients"]}),
        );
        Self {
            groups: groups(),
            tokens: vec![
                json!({"id": "tok-deploy", "name": "jimhillr-deploy", "expires_on": "2027-06-01T00:00:00Z", "policies": []}),
            ],
            grants,
            members: vec![member("owner@example.com", "accepted")],
            clients: vec![json!({"client_id": "id-read", "name": "infra-read"})],
            // As Infra Apply leaves it: made, but empty.
            vaults: vec![
                json!({"id": "ac_verify", "name": "jimhillr-verify-email", "ready": false}),
            ],
            ..Self::default()
        }
    }

    fn log(&self) -> String {
        self.calls.join("\n")
    }
}

fn cf(result: &Value) -> (u16, String) {
    (200, json!({"success": true, "result": result}).to_string())
}

fn ok(body: &Value) -> (u16, String) {
    (200, body.to_string())
}

impl Vendors {
    fn patch_grant(&mut self, client: &str, scope: &Value) {
        if let Some(g) = self.grants.get_mut(client) {
            g["scope"] = scope.clone();
        }
    }

    fn cloudflare(&mut self, method: &str, path: &str, body: &Value) -> Option<(u16, String)> {
        let path = path.strip_prefix("https://cf/accounts/acct")?;
        Some(match (method, path) {
            ("GET", "/tokens/permission_groups") => {
                let all = self.groups.iter();
                let groups: Vec<Value> = all
                    .map(|(id, name, scopes)| json!({"id": id, "name": name, "scopes": scopes}))
                    .collect();
                cf(&Value::Array(groups))
            }
            ("GET", "/tokens") => cf(&Value::Array(self.tokens.clone())),
            ("POST", "/tokens") => {
                let name = body["name"].as_str().unwrap_or_default().to_string();
                let id = format!("tok-{name}");
                let token = json!({"id": id, "name": name, "policies": body["policies"]});
                self.tokens.push(token);
                cf(&json!({"id": id, "value": format!("cf-value-{name}")}))
            }
            ("DELETE", p) if p.starts_with("/tokens/") => {
                let id = json!(p.trim_start_matches("/tokens/"));
                self.tokens.retain(|t| t["id"] != id);
                cf(&json!({}))
            }
            ("GET", "/members") => cf(&Value::Array(self.members.clone())),
            ("GET", "/workers/subdomain") => cf(&json!({"subdomain": "jim"})),
            (method, p) if p.starts_with("/workers/scripts/") && p.contains("/secrets") => {
                return Some(self.worker_secret_call(method, p, body));
            }
            ("DELETE", p) if p.starts_with("/tokens/") => {
                let id = json!(p.trim_start_matches("/tokens/"));
                self.tokens.retain(|t| t["id"] != id);
                cf(&json!({"id": id}))
            }
            ("GET", "/challenges/widgets") => cf(&Value::Array(self.widgets.clone())),
            ("POST", "/challenges/widgets") => {
                let mut w = body.clone();
                w["sitekey"] = json!("0x4AAAsitekey");
                self.widgets.push(w);
                cf(&json!({"sitekey": "0x4AAAsitekey", "secret": "ts-secret-new"}))
            }
            ("POST", p) if p.ends_with("/rotate_secret") => {
                cf(&json!({"sitekey": "0x4AAAsitekey", "secret": "ts-secret-rolled"}))
            }
            ("PUT", p) if p.starts_with("/challenges/widgets/") => cf(&body.clone()),
            ("PUT", p) if p.ends_with("/value") => cf(&json!("cf-rolled-deploy")),
            ("PUT", p) => {
                let id = json!(p.rsplit('/').next().unwrap_or_default());
                let found = self.tokens.iter_mut().filter(|t| t["id"] == id);
                found.for_each(|t| t["policies"] = body["policies"].clone());
                cf(&json!({}))
            }
            _ => return None,
        })
    }

    fn auth0(&mut self, method: &str, url: &str, body: &Value) -> Option<(u16, String)> {
        let path = url
            .split('?')
            .next()
            .unwrap_or(url)
            .strip_prefix("https://a0.example")?;
        if self.auth0_limited > 0 && path.starts_with("/api/v2") {
            self.auth0_limited -= 1;
            return Some((
                429,
                r#"{"error":"Too Many Requests","message":"Global limit has been reached"}"#.into(),
            ));
        }
        Some(match (method, path) {
            ("POST", "/oauth/token") => ok(&json!({"access_token": "mgmt-token"})),
            ("GET", "/api/v2/clients") => ok(&Value::Array(self.clients.clone())),
            ("POST", p) if p.ends_with("/rotate-secret") => {
                let secret = if p.contains("id-read") {
                    "rotated-read"
                } else {
                    "rotated-other"
                };
                ok(&json!({"client_secret": secret}))
            }
            ("POST", "/api/v2/clients") => {
                let name = body["name"].as_str().unwrap_or_default();
                let short = name.trim_start_matches("infra-");
                let id = format!("id-{short}");
                self.clients.push(json!({"client_id": id, "name": name}));
                ok(&json!({"client_id": id, "client_secret": format!("new-{short}")}))
            }
            ("GET", "/api/v2/flows/vault/connections") => {
                ok(&json!({"connections": self.vaults.clone(), "total": self.vaults.len()}))
            }
            ("PATCH", p) if p.starts_with("/api/v2/flows/vault/connections/") => {
                let id = json!(p.rsplit('/').next().unwrap_or_default());
                let found = self.vaults.iter_mut().filter(|v| v["id"] == id);
                found.for_each(|v| v["ready"] = json!(true));
                ok(&json!({}))
            }
            ("GET", "/api/v2/client-grants") => {
                let query = url.split("client_id=").nth(1).unwrap_or_default();
                let client = query.split('&').next().unwrap_or_default();
                ok(&Value::Array(
                    self.grants.get(client).cloned().into_iter().collect(),
                ))
            }
            ("PATCH", "/api/v2/client-grants/g-read") => {
                self.patch_grant("id-read", &body["scope"]);
                ok(&json!({}))
            }
            ("PATCH", "/api/v2/client-grants/g-boot") => {
                self.patch_grant("boot-id", &body["scope"]);
                ok(&json!({}))
            }
            ("GET", "/api/v2/emails/provider") => match &self.email_provider {
                Some(p) => ok(p),
                None => (
                    404,
                    r#"{"error":"Not Found","message":"There is no email provider"}"#.into(),
                ),
            },
            ("POST" | "PATCH", "/api/v2/emails/provider")
                if self.refuse_sender_name
                    && body["default_from_address"]
                        .as_str()
                        .is_some_and(|f| f.contains('<')) =>
            {
                (
                    400,
                    r#"{"error":"Bad Request","message":"Payload validation error"}"#.into(),
                )
            }
            ("POST" | "PATCH", "/api/v2/emails/provider") => {
                let mut shown = body.clone();
                self.smtp_pass = shown["credentials"]["smtp_pass"].as_str().map(String::from);
                if let Some(c) = shown["credentials"].as_object_mut() {
                    c.remove("smtp_pass");
                }
                self.email_provider = Some(shown.clone());
                ok(&shown)
            }
            ("POST", "/api/v2/client-grants") => {
                let client = body["client_id"].as_str().unwrap_or_default().to_string();
                let grant = json!({"id": format!("g-{client}"), "scope": body["scope"]});
                self.grants.insert(client, grant);
                ok(&json!({}))
            }
            _ => return None,
        })
    }
}

impl Vendors {
    /// What a minted token (by its value) may read: a Worker's settings
    /// when a policy names that Worker, a Pages project with Pages Write.
    fn probe(&self, bearer: &str, path: &str) -> Option<(u16, String)> {
        let name = bearer.strip_prefix("cf-value-")?;
        let token = self.tokens.iter().find(|t| t["name"] == json!(name))?;
        let policies = token["policies"].to_string();
        let path = path.strip_prefix("https://cf/accounts/acct")?;
        if path.contains("/secrets") {
            return None;
        }
        let allowed = if let Some(rest) = path.strip_prefix("/workers/scripts/") {
            let worker = rest.trim_end_matches("/settings");
            self.scoping_ignored || policies.contains(&format!("{WORKER}.acct_{worker}\""))
        } else if path.starts_with("/pages/projects/") {
            policies.contains("\"p1\"")
        } else {
            return None;
        };
        Some(if allowed {
            cf(&json!({}))
        } else {
            (403, "{}".into())
        })
    }
}

impl Http for Vendors {
    fn call(
        &mut self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&str>,
    ) -> anyhow::Result<(u16, String)> {
        self.calls
            .push(format!("{method} {url} {}", body.unwrap_or_default()));
        if let Some(answer) = bearer.and_then(|b| self.probe(b, url)) {
            return Ok(answer);
        }
        let body: Value = body
            .and_then(|b| serde_json::from_str(b).ok())
            .unwrap_or(Value::Null);
        let path = url.split('?').next().unwrap_or(url);
        let answer = self
            .cloudflare(method, path, &body)
            .or_else(|| self.auth0(method, url, &body));
        Ok(answer.unwrap_or_else(|| (404, format!("unexpected {method} {url}"))))
    }
}

/// GitHub: values by (target, name), variables, and a log of every call
/// without values.
#[derive(Default)]
struct GitHub {
    /// Environments the `github` stack hasn't made yet; every other
    /// declared place exists.
    absent: Vec<String>,
    secrets: BTreeMap<(String, String), String>,
    variables: BTreeMap<String, String>,
    calls: Vec<String>,
}

impl GitHub {
    fn get(&self, target: &str, name: &str) -> Option<&str> {
        self.secrets
            .get(&(target.to_string(), name.to_string()))
            .map(String::as_str)
    }
    fn sets(&self) -> usize {
        self.calls.iter().filter(|c| c.starts_with("set ")).count()
    }
}

impl Store for GitHub {
    fn environments(&mut self) -> anyhow::Result<Vec<String>> {
        let all = declared().all_targets().into_iter();
        Ok(all.filter(|t| !self.absent.contains(t)).collect())
    }
    fn list_secrets(&mut self, target: &str) -> anyhow::Result<Vec<String>> {
        Ok(self
            .secrets
            .keys()
            .filter(|(t, _)| t == target)
            .map(|(_, n)| n.clone())
            .collect())
    }
    fn set_secret(&mut self, target: &str, name: &str, value: &str) -> anyhow::Result<()> {
        self.calls.push(format!("set {target} {name}"));
        self.secrets
            .insert((target.into(), name.into()), value.into());
        Ok(())
    }
    fn delete_secret(&mut self, target: &str, name: &str) -> anyhow::Result<()> {
        self.calls.push(format!("delete {target} {name}"));
        self.secrets.remove(&(target.into(), name.into()));
        Ok(())
    }
    fn list_variables(&mut self) -> anyhow::Result<Vec<String>> {
        Ok(self.variables.keys().cloned().collect())
    }
    fn set_variable(&mut self, name: &str, value: &str) -> anyhow::Result<()> {
        self.variables.insert(name.into(), value.into());
        Ok(())
    }
}

struct FakeKeytool;
impl Keystore for FakeKeytool {
    fn make(&mut self, password: &str) -> anyhow::Result<Vec<u8>> {
        Ok(format!("keystore with {password}").into_bytes())
    }
}

fn settings() -> Settings {
    Settings {
        cf_api: "https://cf".into(),
        cf_account: "acct".into(),
        cf_token: "boot-cf".into(),
        auth0_scheme: "https".into(),
        auth0_domain: "a0.example".into(),
        auth0_client_id: "boot-id".into(),
        auth0_client_secret: "boot-secret".into(),
        deploy_token: None,
        copies: COPIES
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
    }
}

/// What the workflow hands the `copy` credentials.
const COPIES: [(&str, &str); 3] = [
    ("TOFU_STATE_PASSPHRASE", "the-passphrase-in-github"),
    ("GH_INFRA_READ_APP_KEY", "pem-line-1\npem-line-2"),
    ("GH_INFRA_READ_APP_ID", "app-id-7"),
];

/// The names in an outcome's rows, without the copies every run writes.
fn made(outcome: &Outcome) -> Vec<&str> {
    let names = outcome.rows.iter().map(|(name, _)| name.as_str());
    names
        .filter(|name| !COPIES.iter().any(|(copy, _)| copy == name))
        .collect()
}

fn declared() -> Declarations {
    Declarations::load(Path::new(DEFAULT_PATH)).unwrap_or_default()
}

/// One run; answers the outcome and the job log.
fn mint(
    vendors: &mut Vendors,
    github: &mut GitHub,
    declared: &Declarations,
    remake: &[&str],
) -> anyhow::Result<(Outcome, String)> {
    let mut log = Vec::new();
    let mut keytool = FakeKeytool;
    let mut minter = Minter::new(vendors, github, &mut keytool, &mut log, settings());
    minter.backoff = std::time::Duration::ZERO;
    let outcome = minter.run(declared, remake.iter().map(ToString::to_string).collect())?;
    Ok((outcome, String::from_utf8_lossy(&log).into_owned()))
}

fn ids(log: &str, token: &str) -> String {
    log.lines()
        .find(|l| {
            l.starts_with("POST https://cf/accounts/acct/tokens ")
                && l.contains(&format!("\"name\":\"{token}\""))
        })
        .unwrap_or_default()
        .to_string()
}

fn policy_ids(line: &str) -> Vec<Vec<String>> {
    let body: Value = line
        .split_once(' ')
        .and_then(|(_, r)| r.split_once(' '))
        .and_then(|(_, b)| serde_json::from_str(b).ok())
        .unwrap_or(Value::Null);
    body["policies"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            p["permission_groups"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|g| g["id"].as_str().map(String::from))
                .collect()
        })
        .collect()
}

#[test]
fn ready_names_the_missing_bootstrap_credentials() {
    let missing = missing_bootstrap(&|n| (n == "GH_TOKEN").then(|| "x".to_string()));
    assert!(missing.contains(&"CLOUDFLARE_INFRA_CREDENTIALS_TOKEN"));
    assert!(missing.contains(&"AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET"));
    assert!(!missing.contains(&"GH_TOKEN"));
}

/// A first run against empty GitHub secrets.
struct FirstRun {
    gh: GitHub,
    calls: String,
    outcome: Outcome,
    log: String,
}

fn first_run() -> anyhow::Result<FirstRun> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let (outcome, log) = mint(&mut v, &mut gh, &declared(), &[])?;
    Ok(FirstRun {
        gh,
        calls: v.log(),
        outcome,
        log,
    })
}

#[test]
fn a_first_run_puts_the_state_passwords_in_their_places() -> anyhow::Result<()> {
    let FirstRun { gh, outcome, .. } = first_run()?;
    let write = gh
        .get("infra", "TOFU_STATE_WRITE_PASSWORD")
        .unwrap_or_default();
    assert!(write.len() >= 40);
    assert_eq!(
        gh.get("infra-credentials", "TOFU_STATE_WRITE_PASSWORD"),
        Some(write)
    );
    assert_eq!(
        gh.get("repo", "TOFU_STATE_WRITE_PASSWORD"),
        None,
        "never a repository secret"
    );
    assert!(gh.get("repo", "TOFU_STATE_PASSPHRASE").is_some());
    assert_ne!(gh.get("repo", "TOFU_STATE_READ_PASSWORD"), Some(write));
    assert_eq!(
        gh.variables.get("TOFU_STATE_ORIGIN").map(String::as_str),
        Some("https://jimhillr-tofu-state.jim.workers.dev")
    );
    assert!(outcome.redeploy_state);
    Ok(())
}

#[test]
fn a_first_run_gives_each_cloudflare_token_its_declared_groups() -> anyhow::Result<()> {
    let FirstRun { gh, calls, .. } = first_run()?;
    assert_eq!(
        gh.get("repo", "CLOUDFLARE_INFRA_READ_TOKEN"),
        Some("cf-value-jimhillr-infra-read")
    );
    assert_eq!(
        gh.get("infra", "CLOUDFLARE_INFRA_APPLY_TOKEN"),
        Some("cf-value-jimhillr-infra-apply")
    );
    let read = ids(&calls, "jimhillr-infra-read");
    assert_eq!(
        policy_ids(&read),
        vec![
            vec![
                "r1",
                "acct-access-read",
                "pr1",
                "wr1",
                "esr1",
                "erar1",
                "r2r1"
            ],
            vec!["z1", "dr1", "zsr1", "rr1", "wrr1", "wafr1", "errr1"]
        ]
    );
    assert!(read.contains(r#""com.cloudflare.api.account.zone.*":"*""#));
    assert_eq!(
        policy_ids(&ids(&calls, "jimhillr-infra-apply")),
        vec![
            vec![
                "e1",
                "acct-access-write",
                "p1",
                "w1",
                "esw1",
                "eraw1",
                "r2w1"
            ],
            vec!["z1", "dw1", "zsw1", "rw1", "wrw1", "wafw1", "errw1"]
        ]
    );
    assert_eq!(
        policy_ids(&ids(&calls, "jimhillr-billing-read")),
        vec![vec!["b1"]]
    );
    assert_eq!(
        gh.get("infra", "CLOUDFLARE_BILLING_READ_TOKEN"),
        Some("cf-value-jimhillr-billing-read")
    );
    assert!(
        !calls.contains("zone-access-"),
        "never a zone-scoped Access group"
    );
    Ok(())
}

#[test]
fn an_existing_deploy_token_is_rolled_not_duplicated() -> anyhow::Result<()> {
    let FirstRun { gh, calls, .. } = first_run()?;
    let put = "PUT https://cf/accounts/acct/tokens/tok-deploy ";
    let deploy_put = calls
        .lines()
        .find(|l| l.starts_with(put))
        .unwrap_or_default();
    assert_eq!(
        policy_ids(deploy_put),
        vec![vec![
            "p1",
            "w1",
            "d1",
            "r2w1",
            "a1",
            "acct-access-read",
            "cw1"
        ]]
    );
    assert!(
        deploy_put.contains(r#""expires_on":"20"#),
        "minted tokens expire"
    );
    assert_eq!(
        gh.get("production", "CLOUDFLARE_API_TOKEN"),
        Some("cf-rolled-deploy")
    );
    assert_eq!(
        gh.get("infra", "CLOUDFLARE_API_TOKEN"),
        Some("cf-rolled-deploy")
    );
    assert_eq!(gh.get("repo", "CLOUDFLARE_API_TOKEN"), None);
    Ok(())
}

#[test]
fn a_first_run_makes_the_auth0_apps_with_exactly_their_scopes() -> anyhow::Result<()> {
    let FirstRun { gh, calls, .. } = first_run()?;
    assert_eq!(
        gh.get("repo", "AUTH0_INFRA_READ_CLIENT_SECRET"),
        Some("rotated-read")
    );
    assert_eq!(
        gh.get("repo", "AUTH0_INFRA_READ_CLIENT_ID"),
        Some("id-read")
    );
    assert_eq!(
        gh.get("infra", "AUTH0_INFRA_APPLY_CLIENT_SECRET"),
        Some("new-apply")
    );
    assert_eq!(
        gh.get("infra", "AUTH0_INFRA_APPLY_DOMAIN"),
        Some("a0.example")
    );
    assert_eq!(gh.get("repo", "AUTH0_INFRA_APPLY_CLIENT_SECRET"), None);
    assert!(calls.contains(r#"PATCH https://a0.example/api/v2/client-grants/g-read {"scope":["read:clients","read:resource_servers","read:roles","read:actions","read:branding","read:custom_domains","read:tenant_settings","read:guardian_factors","read:mfa_policies","read:forms","read:flows","read:flows_vault_connections","read:connections","read:prompts"]}"#));
    assert!(calls.contains(r#""scope":["read:clients","update:clients"]"#));
    Ok(())
}

#[test]
fn the_android_key_matches_its_password_and_app_keys_are_never_minted() -> anyhow::Result<()> {
    let FirstRun { gh, .. } = first_run()?;
    let password = gh
        .get("repo", "ANDROID_KEYSTORE_PASSWORD")
        .unwrap_or_default();
    let keystore = local::base64(format!("keystore with {password}").as_bytes());
    assert_eq!(
        gh.get("repo", "ANDROID_KEYSTORE_BASE64"),
        Some(keystore.as_str())
    );
    assert!(
        gh.get("repo", "GH_INFRA_READ_APP_KEY").is_none(),
        "a hand-made App key is never minted"
    );
    Ok(())
}

#[test]
fn values_are_masked_and_never_logged() -> anyhow::Result<()> {
    let FirstRun {
        gh,
        calls,
        outcome,
        log,
    } = first_run()?;
    let write = gh
        .get("infra", "TOFU_STATE_WRITE_PASSWORD")
        .unwrap_or_default();
    let summary = summary(&outcome);
    assert!(summary.contains("| `TOFU_STATE_WRITE_PASSWORD` | infra |"));
    assert!(summary.contains("| `TOFU_STATE_WRITE_PASSWORD` | infra-credentials |"));
    assert!(
        log.contains(&format!("::add-mask::{write}")),
        "values are masked"
    );
    let without_masks: String = log
        .lines()
        .filter(|l| !l.starts_with("::add-mask::"))
        .collect();
    for text in [
        without_masks.as_str(),
        calls.as_str(),
        summary.as_str(),
        &gh.calls.join("\n"),
    ] {
        assert!(!text.contains(write), "a value leaked: {text}");
    }
    Ok(())
}

#[test]
fn a_repeat_run_writes_nothing() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let d = declared();
    mint(&mut v, &mut gh, &d, &[])?;
    let before = gh.secrets.clone();
    gh.calls.clear();
    v.calls.clear();
    let (outcome, _) = mint(&mut v, &mut gh, &d, &[])?;
    assert_eq!(gh.secrets, before);
    assert_eq!(gh.sets(), 0);
    assert!(!outcome.redeploy_state);
    // A copy follows its source, so it is written on every run.
    assert_eq!(outcome.rows.len(), COPIES.len());
    let made = made(&outcome);
    assert!(made.is_empty(), "{made:?}");
    assert!(!outcome.rerun_infra);
    let writes: Vec<&str> = v
        .calls
        .iter()
        .map(String::as_str)
        .filter(|c| !c.starts_with("GET") && !c.contains("/oauth/token"))
        // The short-lived token for reading the job Worker's secret names
        // is made and deleted on every run; nothing else is written.
        .filter(|c| !c.contains(MINT_TOKEN))
        .filter(|c| !COPIES.iter().any(|(name, _)| c.contains(name)))
        .collect();
    assert!(writes.is_empty(), "{writes:?}");
    Ok(())
}

/// Today's fix: a scope added in a PR reaches the live token on the next
/// run, in place, with no new value and nothing typed.
#[test]
fn a_declared_scope_change_updates_the_live_token_in_place() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let mut d = declared();
    for c in &mut d.credential {
        c.scopes.account.retain(|p| p != "Workers Scripts Read");
        c.scopes.auth0.retain(|p| p != "read:custom_domains");
    }
    mint(&mut v, &mut gh, &d, &[])?;
    let before = gh.secrets.clone();
    gh.calls.clear();
    v.calls.clear();

    let (outcome, _) = mint(&mut v, &mut gh, &declared(), &[])?;
    assert_eq!(gh.secrets, before, "no new values");
    let calls = v.log();
    let put = calls
        .lines()
        .find(|l| l.starts_with("PUT https://cf/accounts/acct/tokens/tok-jimhillr-infra-read "))
        .unwrap_or_default();
    assert_eq!(
        policy_ids(put)[0],
        vec![
            "r1",
            "acct-access-read",
            "pr1",
            "wr1",
            "esr1",
            "erar1",
            "r2r1"
        ]
    );
    assert!(!calls.contains("/value"), "the token isn't rolled");
    assert!(calls.contains("PATCH https://a0.example/api/v2/client-grants/g-read"));
    assert!(!calls.contains("rotate-secret"));
    assert_eq!(
        made(&outcome),
        vec![
            "CLOUDFLARE_INFRA_READ_TOKEN",
            "CLOUDFLARE_USAGE_READ_TOKEN",
            "CLOUDFLARE_SURFACES_READ_TOKEN",
            "CLOUDFLARE_INFRA_DRIFT_READ_TOKEN",
            "AUTH0_INFRA_READ_CLIENT_SECRET"
        ]
    );
    assert!(
        outcome.rerun_infra,
        "plans that failed for the scope run again"
    );
    assert!(!outcome.redeploy_state);
    Ok(())
}

#[test]
fn a_secret_missing_from_one_target_is_remade_for_every_target() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let d = declared();
    mint(&mut v, &mut gh, &d, &[])?;
    let old = gh
        .get("infra", "TOFU_STATE_WRITE_PASSWORD")
        .unwrap_or_default()
        .to_string();
    gh.secrets.remove(&(
        "infra-credentials".into(),
        "TOFU_STATE_WRITE_PASSWORD".into(),
    ));
    let (outcome, _) = mint(&mut v, &mut gh, &d, &[])?;
    let new = gh
        .get("infra", "TOFU_STATE_WRITE_PASSWORD")
        .unwrap_or_default();
    assert_ne!(new, old);
    assert_eq!(
        gh.get("infra-credentials", "TOFU_STATE_WRITE_PASSWORD"),
        Some(new)
    );
    assert!(outcome.redeploy_state);
    Ok(())
}

#[test]
fn a_raised_generation_remakes_only_that_credential() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let before = declared();
    mint(&mut v, &mut gh, &before, &[])?;
    let read = gh
        .get("repo", "TOFU_STATE_READ_PASSWORD")
        .unwrap_or_default()
        .to_string();
    let write = gh
        .get("infra", "TOFU_STATE_WRITE_PASSWORD")
        .unwrap_or_default()
        .to_string();

    let mut after = declared();
    for c in after
        .credential
        .iter_mut()
        .filter(|c| c.id == "state-write-password")
    {
        c.generation += 1;
    }
    let due = to_remake(&after, Some(&before), false)?;
    assert_eq!(
        due.into_iter().collect::<Vec<_>>(),
        vec!["state-write-password"]
    );
    mint(&mut v, &mut gh, &after, &["state-write-password"])?;
    assert_eq!(
        gh.get("repo", "TOFU_STATE_READ_PASSWORD"),
        Some(read.as_str())
    );
    let new = gh
        .get("infra", "TOFU_STATE_WRITE_PASSWORD")
        .unwrap_or_default();
    assert_ne!(new, write);
    assert_eq!(
        gh.get("infra-credentials", "TOFU_STATE_WRITE_PASSWORD"),
        Some(new)
    );
    Ok(())
}

#[test]
fn what_must_stay_is_never_remade() {
    let before = declared();
    for id in ["state-passphrase", "github-infra-read"] {
        let mut after = declared();
        for c in after.credential.iter_mut().filter(|c| c.id == id) {
            c.generation += 1;
        }
        assert!(to_remake(&after, Some(&before), false).is_err(), "{id}");
    }
}

#[test]
fn the_schedule_remakes_the_quarterly_set_and_keeps_the_rest() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let d = declared();
    mint(&mut v, &mut gh, &d, &[])?;
    let passphrase = gh.get("repo", "TOFU_STATE_PASSPHRASE").map(String::from);
    let key = gh.get("repo", "ANDROID_KEYSTORE_BASE64").map(String::from);
    let write = gh
        .get("infra", "TOFU_STATE_WRITE_PASSWORD")
        .map(String::from);
    let due = to_remake(&d, Some(&d), true)?;
    for id in [
        "state-passphrase",
        "android-release-key",
        "github-infra-read",
        "state-origin",
    ] {
        assert!(!due.contains(id), "{id}");
    }
    v.calls.clear();
    let due: Vec<String> = due.into_iter().collect();
    let due: Vec<&str> = due.iter().map(String::as_str).collect();
    let (outcome, _) = mint(&mut v, &mut gh, &d, &due)?;
    assert_ne!(
        gh.get("infra", "TOFU_STATE_WRITE_PASSWORD")
            .map(String::from),
        write
    );
    assert_eq!(
        gh.get("repo", "TOFU_STATE_PASSPHRASE").map(String::from),
        passphrase
    );
    assert_eq!(
        gh.get("repo", "ANDROID_KEYSTORE_BASE64").map(String::from),
        key
    );
    assert!(
        v.log()
            .contains("PUT https://cf/accounts/acct/tokens/tok-deploy/value")
    );
    assert!(v.log().contains("rotate-secret"));
    assert!(outcome.redeploy_state);
    Ok(())
}

#[test]
fn a_moved_secret_loses_its_old_copy_once_every_new_place_has_it() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let d = declared();
    mint(&mut v, &mut gh, &d, &[])?;
    // A repository copy left from before, while infra doesn't have it yet.
    gh.secrets
        .insert(("repo".into(), "CLOUDFLARE_API_TOKEN".into()), "old".into());
    gh.secrets
        .remove(&("infra".into(), "CLOUDFLARE_API_TOKEN".into()));
    let (outcome, log) = mint(&mut v, &mut gh, &d, &[])?;
    assert_eq!(gh.get("repo", "CLOUDFLARE_API_TOKEN"), None);
    assert_eq!(
        gh.get("infra", "CLOUDFLARE_API_TOKEN"),
        Some("cf-rolled-deploy")
    );
    assert!(
        gh.calls
            .contains(&"delete repo CLOUDFLARE_API_TOKEN".to_string())
    );
    assert!(log.contains("deleted the repository copy of CLOUDFLARE_API_TOKEN"));
    assert!(summary(&outcome).contains("| `CLOUDFLARE_API_TOKEN` | deleted the repository copy |"));
    Ok(())
}

#[test]
fn a_renamed_permission_group_fails_with_close_matches() {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    v.groups.retain(|(id, _, _)| *id != "r1");
    let err =
        mint(&mut v, &mut gh, &declared(), &[]).map_or_else(|e| e.to_string(), |_| String::new());
    assert!(
        err.contains("no Cloudflare permission group 'Account Settings Read'"),
        "{err}"
    );
    assert!(
        err.contains("groups like it: ") && err.contains("Account Analytics Read"),
        "{err}"
    );
}

#[test]
fn a_first_run_makes_each_authz_key_and_shows_only_its_recipient() -> anyhow::Result<()> {
    use auth_sdk_authz::seal::OpeningKey;
    let FirstRun {
        gh, outcome, log, ..
    } = first_run()?;
    let text = gh
        .get("production", "SPARKHILL_AUTHZ_OPEN_KEY")
        .unwrap_or_default();
    let key = OpeningKey::parse(text)?;
    assert_eq!(key.product(), "sparkhill");
    assert_eq!(gh.get("repo", "SPARKHILL_AUTHZ_OPEN_KEY"), None);
    let recipient = key.recipient().to_text();
    assert!(
        outcome
            .recipients
            .iter()
            .any(|(p, r)| p == "sparkhill" && *r == recipient)
    );
    let summary = summary(&outcome);
    assert!(summary.contains("sparkhill/authz/recipient.pub"));
    assert!(summary.contains(&recipient));
    let body = text.lines().nth(1).unwrap_or_default();
    assert!(!body.is_empty());
    assert!(log.contains(&format!("::add-mask::{body}")));
    let without_masks: String = log
        .lines()
        .filter(|l| !l.starts_with("::add-mask::"))
        .collect();
    assert!(!without_masks.contains(body), "the key leaked into the log");
    assert!(!summary.contains(body), "the key leaked into the summary");
    Ok(())
}

#[test]
fn each_project_deploy_token_reaches_only_its_own_workers() -> anyhow::Result<()> {
    let FirstRun { gh, calls, .. } = first_run()?;
    assert_eq!(
        gh.get("deploy-cookbook", "CLOUDFLARE_API_TOKEN"),
        Some("cf-value-jimhillr-deploy-cookbook")
    );
    let cookbook = ids(&calls, "jimhillr-deploy-cookbook");
    assert_eq!(policy_ids(&cookbook), vec![vec!["p1"], vec!["we1"]]);
    assert!(cookbook.contains(&format!("\"{WORKER}.acct_jimhillr-cookbook-manage\":\"*\"")));
    assert!(
        !cookbook.contains("\"w1\""),
        "never the legacy Workers Scripts group"
    );
    let forge = ids(&calls, "jimhillr-deploy-forge");
    assert_eq!(policy_ids(&forge), vec![vec!["we1"], vec!["we1"]]);
    assert!(
        !forge.contains(&format!("\"{ACCT}.acct\":\"*\"")),
        "nothing account-wide"
    );
    assert_eq!(
        gh.get("production", "CLOUDFLARE_API_TOKEN"),
        Some("cf-rolled-deploy")
    );
    assert!(
        calls.contains(
            "GET https://cf/accounts/acct/workers/scripts/jimhillr-forge-merger/settings"
        ),
        "the mint checks each token reaches its own Workers"
    );
    Ok(())
}

#[test]
fn a_token_that_reaches_other_workers_is_deleted_not_stored() {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    v.scoping_ignored = true;
    let err = match mint(&mut v, &mut gh, &declared(), &[]) {
        Ok(_) => String::new(),
        Err(e) => format!("{e:#}"),
    };
    assert!(err.contains("a Worker another project deploys"), "{err}");
    assert!(
        v.log()
            .contains("DELETE https://cf/accounts/acct/tokens/tok-jimhillr-deploy-")
    );
    let stored = gh.secrets.keys().any(|(t, _)| t.starts_with("deploy-"));
    assert!(!stored, "no project token stored");
}

#[test]
fn a_worker_scope_cloudflare_does_not_offer_skips_only_those_tokens() -> anyhow::Result<()> {
    // Cloudflare's token API in December 2026: Workers Editor has only the
    // account scope, so no token can name one Worker.
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    for g in &mut v.groups {
        if g.1 == "Workers Editor" {
            g.2 = vec![ACCT];
        }
    }
    let (outcome, log) = mint(&mut v, &mut gh, &declared(), &[])?;
    assert!(log.contains(
        "skipped cloudflare-deploy-cookbook: Cloudflare can't grant 'Workers Editor' on one Worker"
    ));
    assert!(
        !v.log().contains("jimhillr-deploy-cookbook"),
        "never widened"
    );
    assert!(!v.log().contains("jimhillr-deploy-forge"));
    assert_eq!(
        gh.get("production", "CLOUDFLARE_API_TOKEN"),
        Some("cf-rolled-deploy"),
        "every other credential is still made"
    );
    assert!(
        gh.get("deploy-me", "CLOUDFLARE_API_TOKEN").is_some(),
        "a Pages-only project token is still made"
    );
    assert!(
        outcome
            .rows
            .iter()
            .any(|(id, row)| id == "cloudflare-deploy-cookbook" && row.starts_with("skipped"))
    );
    Ok(())
}

#[test]
fn a_deploy_environment_not_made_yet_is_skipped() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    gh.absent = vec!["deploy-pane".into()];
    let (outcome, log) = mint(&mut v, &mut gh, &declared(), &[])?;
    assert!(log.contains("skipped cloudflare-deploy-pane: no environment deploy-pane yet"));
    assert!(!v.log().contains("jimhillr-deploy-pane"));
    assert!(
        outcome
            .rows
            .iter()
            .any(|(n, _)| n == "cloudflare-deploy-pane")
    );
    assert!(gh.get("deploy-sponsor", "CLOUDFLARE_API_TOKEN").is_some());
    Ok(())
}

/// The declarations plus a data key for sparkhill. No product declares
/// one since secrets decision 0005, so the tests bring their own.
fn with_data_key() -> anyhow::Result<Declarations> {
    let mut d = declared();
    let extra = Declarations::parse(
        r#"
[[credential]]
id = "sparkhill-data-key"
mint = "data-key"
project = "sparkhill"
level = "deploy"
targets = ["production"]
secrets = ["SPARKHILL_DATA_OPEN_KEY"]
rotation = "never"
why = "w"
generation = 1
runbook = "standards/docs/runbooks/data-keys.md"
"#,
    )?;
    d.credential.extend(extra.credential);
    Ok(d)
}

#[test]
fn a_first_run_makes_the_data_key_apart_from_the_authz_key() -> anyhow::Result<()> {
    use auth_sdk_authz::seal::OpeningKey;
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let (outcome, log) = mint(&mut v, &mut gh, &with_data_key()?, &[])?;
    let text = gh
        .get("production", "SPARKHILL_DATA_OPEN_KEY")
        .unwrap_or_default();
    let key = OpeningKey::parse(text)?;
    assert_eq!(key.product(), "sparkhill/data");
    assert_eq!(gh.get("repo", "SPARKHILL_DATA_OPEN_KEY"), None);
    let authz = OpeningKey::parse(
        gh.get("production", "SPARKHILL_AUTHZ_OPEN_KEY")
            .unwrap_or_default(),
    )?;
    let recipient = key.recipient().to_text();
    assert_ne!(recipient, authz.recipient().to_text());
    assert!(
        outcome
            .data_recipients
            .iter()
            .any(|(p, r)| p == "sparkhill" && *r == recipient)
    );
    assert!(!outcome.recipients.iter().any(|(_, r)| *r == recipient));
    let summary = summary(&outcome);
    assert!(summary.contains("sparkhill/authz/data.pub"));
    assert!(summary.contains(&recipient));
    let body = text.lines().nth(1).unwrap_or_default();
    assert!(!body.is_empty());
    assert!(log.contains(&format!("::add-mask::{body}")));
    let without_masks: String = log
        .lines()
        .filter(|l| !l.starts_with("::add-mask::"))
        .collect();
    assert!(!without_masks.contains(body), "the key leaked into the log");
    assert!(!summary.contains(body), "the key leaked into the summary");
    Ok(())
}

/// The gate's signing key goes only into the merger Worker, and only its
/// public half is shown. A second run leaves it alone.
#[test]
fn the_gates_signing_key_goes_only_into_the_merger() -> anyhow::Result<()> {
    use forge_commit::sign::Signer;
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let (outcome, log) = mint(&mut v, &mut gh, &declared(), &[])?;
    let held: Vec<_> = v
        .worker_secrets
        .iter()
        .filter(|((_, name), _)| name == "GATE_COMMIT_SIGNING_KEY")
        .map(|((worker, _), value)| (worker.clone(), value.clone()))
        .collect();
    let [(worker, secret)] = held.as_slice() else {
        anyhow::bail!("the key is in {} Workers", held.len());
    };
    assert_eq!(worker, "jimhillr-forge-merger");
    let key = Signer::from_secret(secret).context("the stored key doesn't parse")?;
    let made = [("gate-commit-signing-key".to_string(), key.public_key())];
    assert_eq!(outcome.signing_keys, made);
    let summary = summary(&outcome);
    assert!(summary.contains(&key.public_key()));
    assert!(!summary.contains(secret), "the key leaked into the summary");
    let shown: String = log
        .lines()
        .filter(|l| !l.starts_with("::add-mask::"))
        .collect();
    assert!(!shown.contains(secret), "the key leaked into the log");
    let (again, _) = mint(&mut v, &mut gh, &declared(), &[])?;
    assert!(again.signing_keys.is_empty());
    Ok(())
}

#[test]
fn a_data_key_is_never_remade_by_a_raised_generation() -> anyhow::Result<()> {
    let old = with_data_key()?;
    let mut new = old.clone();
    for c in &mut new.credential {
        if c.id == "sparkhill-data-key" {
            c.generation += 1;
        }
    }
    let err = to_remake(&new, Some(&old), false)
        .err()
        .map(|e| e.to_string());
    assert!(err.is_some_and(|e| e.contains("sparkhill-data-key")));
    Ok(())
}

#[test]
fn an_authz_key_is_never_remade_by_a_raised_generation() {
    let old = declared();
    let mut new = old.clone();
    for c in &mut new.credential {
        if c.id == "sparkhill-authz-key" {
            c.generation += 1;
        }
    }
    let err = to_remake(&new, Some(&old), false)
        .err()
        .map(|e| e.to_string());
    assert!(err.is_some_and(|e| e.contains("sparkhill-authz-key")));
}

#[test]
fn a_first_run_makes_the_turnstile_widget_with_a_token_it_then_deletes() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    let (outcome, log) = mint(&mut vendors, &mut gh, &declared(), &[])?;
    assert_eq!(
        gh.get("production", "BEAR_DOWN_TURNSTILE_SECRET_KEY"),
        Some("ts-secret-new")
    );
    assert_eq!(gh.get("repo", "BEAR_DOWN_TURNSTILE_SECRET_KEY"), None);
    // The short-lived token holds only Turnstile Sites Write, and is gone.
    let line = ids(&vendors.log(), "jimhillr-bear-down-mint");
    assert_eq!(policy_ids(&line), vec![vec!["ts1".to_string()]]);
    assert!(
        vendors
            .log()
            .contains("DELETE https://cf/accounts/acct/tokens/tok-jimhillr-bear-down-mint")
    );
    assert!(
        !vendors
            .tokens
            .iter()
            .any(|t| t["name"] == "jimhillr-bear-down-mint")
    );
    // Invisible, for the site's host, no ephemeral ids.
    let w = &vendors.widgets[0];
    assert_eq!(w["name"], "jimhillr-bear-down");
    assert_eq!(w["domains"], json!(["bear-down.jimhillr.com"]));
    assert_eq!(w["mode"], "invisible");
    assert_eq!(w["ephemeral_id"], false);
    // The sitekey is public and in the summary; the secret is not.
    let summary = summary(&outcome);
    assert!(summary.contains("0x4AAAsitekey"));
    assert!(!summary.contains("ts-secret-new"));
    assert!(log.contains("::add-mask::ts-secret-new"));
    assert!(log.contains("::add-mask::cf-value-jimhillr-bear-down-mint"));
    assert_eq!(
        outcome.redeploy_projects,
        vec!["auth_sdk/account_worker", "bear_down/live"]
    );
    Ok(())
}

#[test]
fn a_raised_generation_rolls_the_turnstile_secret_in_place() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    mint(&mut vendors, &mut gh, &declared(), &[])?;
    let old = declared();
    let mut new = old.clone();
    for c in &mut new.credential {
        if c.id == "bear-down-turnstile" {
            c.generation += 1;
        }
    }
    let remake = to_remake(&new, Some(&old), false)?;
    let remake: Vec<&str> = remake.iter().map(String::as_str).collect();
    assert_eq!(remake, vec!["bear-down-turnstile"]);
    mint(&mut vendors, &mut gh, &new, &remake)?;
    assert_eq!(vendors.widgets.len(), 1, "updated, not duplicated");
    assert_eq!(
        gh.get("production", "BEAR_DOWN_TURNSTILE_SECRET_KEY"),
        Some("ts-secret-rolled")
    );
    assert!(vendors.log().contains("\"invalidate_immediately\":false"));
    Ok(())
}

fn vault_fills(calls: &str) -> Vec<&str> {
    calls
        .lines()
        .filter(|l| l.starts_with("PATCH https://a0.example/api/v2/flows/vault/connections/"))
        .collect()
}

#[test]
fn a_first_run_fills_the_verify_email_vault_connection_and_no_github_secret() -> anyhow::Result<()>
{
    let run = first_run()?;
    let fills = vault_fills(&run.calls);
    assert_eq!(fills.len(), 1, "{fills:?}");
    assert!(
        fills[0].starts_with("PATCH https://a0.example/api/v2/flows/vault/connections/ac_verify ")
    );
    for part in [
        r#""type":"OAUTH_APP""#,
        r#""client_id":"id-jimhillr-verify-email""#,
        r#""client_secret":"new-jimhillr-verify-email""#,
        r#""domain":"a0.example""#,
    ] {
        assert!(fills[0].contains(part), "{part} missing from {}", fills[0]);
    }
    assert!(
        run.calls
            .contains(r#""client_id":"id-jimhillr-verify-email","scope":["update:users"]"#)
    );
    assert!(run.log.contains("::add-mask::new-jimhillr-verify-email"));
    assert!(
        !run.log
            .replace("::add-mask::new-jimhillr-verify-email", "")
            .contains("new-jimhillr-verify-email")
    );
    assert!(
        !run.gh
            .secrets
            .values()
            .any(|v| v == "new-jimhillr-verify-email"),
        "the vault secret reached GitHub"
    );
    Ok(())
}

#[test]
fn the_verify_email_app_waits_for_its_vault_connection() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    v.vaults.clear();
    let (outcome, _) = mint(&mut v, &mut gh, &declared(), &[])?;
    assert!(vault_fills(&v.log()).is_empty());
    assert!(
        !v.clients
            .iter()
            .any(|c| c["name"] == "jimhillr-verify-email")
    );
    let row = outcome.rows.iter().find(|(n, _)| n == "auth0-verify-email");
    assert!(row.is_some_and(|(_, r)| r.contains("run Infra Mint again after Infra Apply")));
    Ok(())
}

#[test]
fn a_remade_verify_email_app_rotates_its_secret_into_the_vault() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let d = declared();
    mint(&mut v, &mut gh, &d, &[])?;
    v.calls.clear();
    gh.calls.clear();
    let (outcome, _) = mint(&mut v, &mut gh, &d, &["auth0-verify-email"])?;
    let log = v.log();
    assert!(
        log.contains(
            "POST https://a0.example/api/v2/clients/id-jimhillr-verify-email/rotate-secret"
        )
    );
    let fills = vault_fills(&log);
    assert_eq!(fills.len(), 1, "{fills:?}");
    assert!(fills[0].contains(r#""client_secret":"rotated-other""#));
    assert_eq!(gh.sets(), 0, "{:?}", gh.calls);
    assert_eq!(made(&outcome), ["auth0-verify-email"]);
    Ok(())
}

#[test]
fn the_shared_token_in_production_is_not_pruned_as_a_project_copy() -> anyhow::Result<()> {
    let FirstRun { gh, .. } = first_run()?;
    assert!(
        !gh.calls.iter().any(|c| c.starts_with("delete ")),
        "{:?}",
        gh.calls
    );
    Ok(())
}

#[test]
fn an_auth0_rate_limit_is_waited_out() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    v.auth0_limited = 3;
    mint(&mut v, &mut gh, &declared(), &[])?;
    assert_eq!(v.auth0_limited, 0, "every 429 was retried");
    Ok(())
}

/// Jim, 2026-12-15: Auth0 sends sign-in email through Cloudflare Email
/// Service. The first run makes a token holding only Email Sending Write
/// and hands it to Auth0 as the SMTP password, never to GitHub.
#[test]
fn a_first_run_sets_auth0_email_to_cloudflare_smtp_and_no_github_secret() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let (outcome, log) = mint(&mut v, &mut gh, &declared(), &[])?;
    let provider = v.email_provider.clone().unwrap_or_default();
    assert_eq!(provider["name"], "smtp");
    assert_eq!(provider["enabled"], true);
    assert_eq!(
        provider["default_from_address"],
        "jimhillr account <sign-in@jimhillr.com>"
    );
    assert_eq!(
        provider["credentials"]["smtp_host"],
        "smtp.mx.cloudflare.net"
    );
    assert_eq!(provider["credentials"]["smtp_port"], 465);
    assert_eq!(provider["credentials"]["smtp_user"], "api_token");
    assert_eq!(
        v.smtp_pass.as_deref(),
        Some("cf-value-jimhillr-auth0-email")
    );
    // The token holds Email Sending Write on the account and nothing else.
    let token = v
        .tokens
        .iter()
        .find(|t| t["name"] == "jimhillr-auth0-email")
        .cloned()
        .unwrap_or_default();
    let line = format!(
        "POST https://cf/accounts/acct/tokens {}",
        json!({"policies": token["policies"]})
    );
    assert_eq!(policy_ids(&line), vec![vec!["esw1"]]);
    // The mint's own app got the email provider scopes first.
    let boot = v.grants.get("boot-id").cloned().unwrap_or_default();
    for s in [
        "read:email_provider",
        "create:email_provider",
        "update:email_provider",
    ] {
        assert!(
            boot["scope"]
                .as_array()
                .is_some_and(|a| a.contains(&json!(s))),
            "{s}"
        );
    }
    assert!(
        gh.secrets
            .values()
            .all(|value| !value.contains("jimhillr-auth0-email"))
    );
    assert!(log.contains("::add-mask::cf-value-jimhillr-auth0-email"));
    assert!(outcome.rows.iter().any(|(id, _)| id == "auth0-email-smtp"));
    Ok(())
}

/// A provider someone changed by hand (or Auth0's built-in) is put back,
/// with a new token value, without waiting for the quarterly run.
#[test]
fn a_changed_email_provider_is_put_back_with_a_rolled_token() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    let d = declared();
    mint(&mut v, &mut gh, &d, &[])?;
    v.email_provider = Some(json!({"name": "sendgrid", "enabled": true}));
    v.smtp_pass = None;
    mint(&mut v, &mut gh, &d, &[])?;
    let provider = v.email_provider.clone().unwrap_or_default();
    assert_eq!(provider["name"], "smtp");
    assert_eq!(v.smtp_pass.as_deref(), Some("cf-rolled-deploy"));
    assert!(
        v.calls
            .iter()
            .any(|c| c.starts_with("PATCH https://a0.example/api/v2/emails/provider"))
    );
    Ok(())
}

/// Auth0 documents only a bare From address on the provider. If it
/// refuses the sender name, mail still goes out from the bare address,
/// and the next run counts that as ours instead of rolling the token.
#[test]
fn a_refused_sender_name_falls_back_to_the_bare_address() -> anyhow::Result<()> {
    let (mut v, mut gh) = (Vendors::new(), GitHub::default());
    v.refuse_sender_name = true;
    let d = declared();
    let (_, log) = mint(&mut v, &mut gh, &d, &[])?;
    let provider = v.email_provider.clone().unwrap_or_default();
    assert_eq!(provider["default_from_address"], "sign-in@jimhillr.com");
    assert!(log.contains("refused the sender name"), "{log}");
    let first = v.smtp_pass.clone();
    v.calls.clear();
    mint(&mut v, &mut gh, &d, &[])?;
    assert_eq!(v.smtp_pass, first, "an unchanged provider keeps its token");
    assert!(
        !v.calls
            .iter()
            .any(|c| c.contains("/api/v2/emails/provider") && !c.starts_with("GET")),
        "{:?}",
        v.calls
    );
    Ok(())
}

impl Vendors {
    /// A Worker's secrets API: list names, put one, delete one. Only the
    /// mint's short-lived token may call it.
    fn worker_secret_call(&mut self, method: &str, path: &str, body: &Value) -> (u16, String) {
        let rest = path.trim_start_matches("/workers/scripts/");
        let (worker, tail) = rest.split_once("/secrets").unwrap_or((rest, ""));
        let worker = worker.to_string();
        if self.missing_workers.contains(&worker) {
            return (
                404,
                json!({"success": false, "errors": [{"code": 10007}]}).to_string(),
            );
        }
        match (method, tail.trim_start_matches('/')) {
            ("GET", "") => {
                let names: Vec<Value> = self
                    .worker_secrets
                    .keys()
                    .filter(|(w, _)| *w == worker)
                    .map(|(_, n)| json!({"name": n, "type": "secret_text"}))
                    .collect();
                cf(&Value::Array(names))
            }
            ("PUT", "") => {
                let name = body["name"].as_str().unwrap_or_default().to_string();
                let text = body["text"].as_str().unwrap_or_default().to_string();
                assert_eq!(body["type"], "secret_text");
                self.worker_secrets.insert((worker, name.clone()), text);
                cf(&json!({"name": name, "type": "secret_text"}))
            }
            ("DELETE", name) => {
                self.worker_secrets.remove(&(worker, name.to_string()));
                cf(&json!({}))
            }
            _ => (404, "{}".into()),
        }
    }

    fn worker_secret(&self, worker: &str, name: &str) -> Option<&str> {
        self.worker_secrets
            .get(&(worker.to_string(), name.to_string()))
            .map(String::as_str)
    }
}

const JOBS: &str = "jimhillr-operate-jobs";
const MINT_TOKEN: &str = "jimhillr-mint-worker-secrets";

/// The job engine's tokens and their permission groups, as declared.
fn job_tokens() -> [(&'static str, &'static str, Vec<&'static str>); 4] {
    [
        (
            "CLOUDFLARE_USAGE_READ_TOKEN",
            "jimhillr-operate-jobs-free-tier-usage",
            vec!["r1", "pr1", "wr1", "d1r1", "r2r1", "a1"],
        ),
        (
            "CLOUDFLARE_BILLING_READ_TOKEN",
            "jimhillr-operate-jobs-billing-check",
            vec!["r1", "b1"],
        ),
        (
            "CLOUDFLARE_SURFACES_READ_TOKEN",
            "jimhillr-operate-jobs-public-surfaces",
            vec!["r1", "wr1", "pr1", "acct-access-read"],
        ),
        (
            "CLOUDFLARE_RETIRE_TOKEN",
            "jimhillr-operate-jobs-retire-resources",
            vec!["r1", "p1"],
        ),
    ]
}

#[test]
fn a_first_run_puts_each_job_token_only_in_the_job_worker() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    let (outcome, log) = mint(&mut vendors, &mut gh, &declared(), &[])?;
    for (slot, vendor_name, groups) in job_tokens() {
        assert_eq!(
            vendors.worker_secret(JOBS, slot),
            Some(format!("cf-value-{vendor_name}").as_str()),
            "{slot}"
        );
        assert_eq!(
            policy_ids(&ids(&vendors.log(), vendor_name)),
            vec![groups],
            "{vendor_name}"
        );
        assert!(log.contains(&format!("::add-mask::cf-value-{vendor_name}")));
        let row = (slot.to_string(), format!("Worker `{JOBS}`"));
        assert!(outcome.rows.contains(&row), "{row:?}");
    }
    // Never in a GitHub secret: only the old workflow's billing token is.
    let in_github: Vec<_> = gh
        .secrets
        .keys()
        .filter(|(_, n)| job_tokens().iter().any(|(slot, ..)| slot == n))
        .collect();
    assert_eq!(
        in_github,
        vec![&(
            "infra".to_string(),
            "CLOUDFLARE_BILLING_READ_TOKEN".to_string()
        )]
    );
    assert_eq!(
        gh.get("infra", "CLOUDFLARE_BILLING_READ_TOKEN"),
        Some("cf-value-jimhillr-billing-read"),
        "the workflow's token is its own, not the job's"
    );
    // The short-lived token held only Workers Scripts Write and is gone.
    assert_eq!(
        policy_ids(&ids(&vendors.log(), MINT_TOKEN)),
        vec![vec!["w1".to_string()]]
    );
    assert!(!vendors.tokens.iter().any(|t| t["name"] == MINT_TOKEN));
    assert!(log.contains(&format!("::add-mask::cf-value-{MINT_TOKEN}")));
    assert!(
        outcome
            .redeploy_projects
            .iter()
            .all(|p| !p.contains("operate")),
        "the running Worker has it: no redeploy"
    );
    Ok(())
}

#[test]
fn a_repeat_run_leaves_the_job_worker_alone() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    let d = declared();
    mint(&mut vendors, &mut gh, &d, &[])?;
    let before = vendors.worker_secrets.clone();
    vendors.calls.clear();
    mint(&mut vendors, &mut gh, &d, &[])?;
    assert_eq!(vendors.worker_secrets, before);
    let puts: Vec<&String> = vendors
        .calls
        .iter()
        .filter(|c| c.starts_with("PUT") && c.contains("/secrets"))
        .filter(|c| !COPIES.iter().any(|(name, _)| c.contains(name)))
        .collect();
    assert!(puts.is_empty(), "{puts:?}");
    assert!(!vendors.tokens.iter().any(|t| t["name"] == MINT_TOKEN));
    Ok(())
}

#[test]
fn a_job_worker_not_deployed_yet_is_skipped_and_the_rest_is_made() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    vendors.missing_workers.push(JOBS.to_string());
    let (outcome, log) = mint(&mut vendors, &mut gh, &declared(), &[])?;
    let to_jobs = vendors.worker_secrets.keys().any(|(w, _)| w == JOBS);
    assert!(!to_jobs, "a secret went to a Worker that doesn't exist");
    assert!(
        log.contains("skipped operate-jobs-retire-resources: no Worker jimhillr-operate-jobs yet")
    );
    let row = (
        "operate-jobs-retire-resources".to_string(),
        format!("skipped: Worker {JOBS} doesn't exist yet"),
    );
    assert!(outcome.rows.contains(&row), "{:?}", outcome.rows);
    // No job token was made at Cloudflare for a Worker that can't hold it.
    assert!(
        !vendors
            .tokens
            .iter()
            .any(|t| t["name"] == "jimhillr-operate-jobs-retire-resources")
    );
    assert!(gh.get("infra", "TOFU_STATE_WRITE_PASSWORD").is_some());
    assert!(!vendors.tokens.iter().any(|t| t["name"] == MINT_TOKEN));
    Ok(())
}

#[test]
fn a_raised_generation_rolls_a_job_token_in_the_worker() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    mint(&mut vendors, &mut gh, &declared(), &[])?;
    let old = declared();
    let mut new = old.clone();
    for c in &mut new.credential {
        if c.id == "operate-jobs-retire-resources" {
            c.generation += 1;
        }
    }
    let remake = to_remake(&new, Some(&old), false)?;
    let remake: Vec<&str> = remake.iter().map(String::as_str).collect();
    assert_eq!(remake, vec!["operate-jobs-retire-resources"]);
    vendors.calls.clear();
    mint(&mut vendors, &mut gh, &new, &remake)?;
    assert_eq!(
        vendors.worker_secret(JOBS, "CLOUDFLARE_RETIRE_TOKEN"),
        Some("cf-rolled-deploy"),
        "the rolled value, from PUT /tokens/{{id}}/value"
    );
    let puts = vendors
        .calls
        .iter()
        .filter(|c| c.starts_with("PUT") && c.contains(&format!("/workers/scripts/{JOBS}/secrets")))
        .count();
    assert_eq!(puts, 1, "only the rolled token is written");
    Ok(())
}

/// The job runner Worker, which runs the weekly drift check.
const RUNNER: &str = "jhr-sv-p1-7fmhtn6d";
const SECRETS: &str = "jimhillr-secrets";

#[test]
fn the_drift_job_gets_its_own_token_and_the_plans_auth0_app() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    mint(&mut vendors, &mut gh, &declared(), &[])?;
    assert_eq!(
        vendors.worker_secret(RUNNER, "CLOUDFLARE_INFRA_DRIFT_READ_TOKEN"),
        Some(format!("cf-value-{RUNNER}").as_str())
    );
    for name in [
        "AUTH0_INFRA_READ_DOMAIN",
        "AUTH0_INFRA_READ_CLIENT_ID",
        "AUTH0_INFRA_READ_CLIENT_SECRET",
    ] {
        assert!(gh.get("repo", name).is_some(), "{name}");
        assert_eq!(vendors.worker_secret(RUNNER, name), gh.get("repo", name));
    }
    // Only what the check reads with, and no way to write.
    let held: Vec<&str> = vendors
        .worker_secrets
        .keys()
        .filter(|(w, _)| w == RUNNER)
        .map(|(_, n)| n.as_str())
        .collect();
    assert_eq!(
        held,
        [
            "AUTH0_INFRA_READ_CLIENT_ID",
            "AUTH0_INFRA_READ_CLIENT_SECRET",
            "AUTH0_INFRA_READ_DOMAIN",
            "CLOUDFLARE_INFRA_DRIFT_READ_TOKEN",
            "TOFU_STATE_PASSPHRASE",
        ]
    );
    Ok(())
}

#[test]
fn a_copy_is_the_value_given_and_its_source_stays() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    for name in ["TOFU_STATE_PASSPHRASE", "GH_INFRA_READ_APP_KEY"] {
        gh.secrets
            .insert(("repo".into(), name.into()), "in-github".into());
    }
    let (_, log) = mint(&mut vendors, &mut gh, &declared(), &[])?;
    for (worker, (name, value)) in [RUNNER, SECRETS, SECRETS].into_iter().zip(COPIES) {
        assert_eq!(vendors.worker_secret(worker, name), Some(value), "{name}");
        for line in value.lines() {
            assert!(log.contains(&format!("::add-mask::{line}")));
        }
    }
    // The state opens with one passphrase: a new Worker never makes another.
    assert_eq!(gh.get("repo", "TOFU_STATE_PASSPHRASE"), Some("in-github"));
    assert_eq!(gh.get("repo", "GH_INFRA_READ_APP_KEY"), Some("in-github"));
    assert_eq!(
        vendors.worker_secret(RUNNER, "GH_INFRA_READ_APP_KEY"),
        None,
        "the runner never holds the App key"
    );
    Ok(())
}

#[test]
fn a_copy_the_workflow_was_not_given_is_left_alone() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    mint(&mut vendors, &mut gh, &declared(), &[])?;
    let before = vendors.worker_secrets.clone();
    let mut given = settings();
    given.copies.remove("TOFU_STATE_PASSPHRASE");
    given.copies.remove("GH_INFRA_READ_APP_ID");
    let mut log = Vec::new();
    let mut keytool = FakeKeytool;
    let mut minter = Minter::new(&mut vendors, &mut gh, &mut keytool, &mut log, given);
    minter.backoff = std::time::Duration::ZERO;
    let outcome = minter.run(&declared(), BTreeSet::new())?;
    assert_eq!(vendors.worker_secrets, before);
    for (id, name) in [
        ("job-runner-state-passphrase", "TOFU_STATE_PASSPHRASE"),
        ("secrets-github-infra-read", "GH_INFRA_READ_APP_ID"),
    ] {
        let row = format!("skipped: the workflow wasn't given {name}");
        assert!(outcome.rows.contains(&(id.to_string(), row)), "{id}");
    }
    Ok(())
}

#[test]
fn copies_come_from_the_environment_and_an_empty_one_is_not_a_value() {
    let given = copy::values(&declared(), &|name| match name {
        "TOFU_STATE_PASSPHRASE" => Some("p".into()),
        "GH_INFRA_READ_APP_KEY" => Some(String::new()),
        _ => None,
    });
    assert_eq!(given.len(), 1);
    assert_eq!(
        given.get("TOFU_STATE_PASSPHRASE").map(String::as_str),
        Some("p")
    );
}

const FIRST_ADMIN: &str = "AUTHZ_BOOTSTRAP_ADMIN";

#[test]
fn a_first_run_saves_the_owners_email_once_and_shows_it_nowhere() -> anyhow::Result<()> {
    let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
    // Someone invited who hasn't accepted isn't a member yet.
    vendors
        .members
        .insert(0, member("invited@example.com", "pending"));
    let (outcome, log) = mint(&mut vendors, &mut gh, &declared(), &[])?;
    let owner = Some("owner@example.com");
    assert_eq!(gh.get("production", FIRST_ADMIN), owner);
    assert_eq!(gh.get("repo", FIRST_ADMIN), None);

    // The token that read it holds only Account Settings Read, and is gone.
    let line = ids(&vendors.log(), "jimhillr-first-admin-mint");
    assert_eq!(policy_ids(&line), vec![vec!["r1".to_string()]]);
    assert!(
        !vendors
            .tokens
            .iter()
            .any(|t| t["name"] == "jimhillr-first-admin-mint")
    );
    let shown: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("example.com") && !l.starts_with("::add-mask::"))
        .collect();
    assert!(shown.is_empty(), "{shown:?}");
    assert!(!summary(&outcome).contains("example.com"));

    // One saved by hand stays, whoever the account's member is.
    let place = ("production".to_string(), FIRST_ADMIN.to_string());
    gh.secrets.insert(place, "other@example.com".to_string());
    vendors.calls.clear();
    mint(&mut vendors, &mut gh, &declared(), &[])?;
    assert_eq!(gh.get("production", FIRST_ADMIN), Some("other@example.com"));
    assert!(!vendors.log().contains("/members"));
    Ok(())
}

#[test]
fn with_no_one_clear_owner_no_email_is_saved() -> anyhow::Result<()> {
    let two = vec![
        member("owner@example.com", "accepted"),
        member("second@example.com", "accepted"),
    ];
    for members in [two, vec![], vec![member("owner@example.com", "pending")]] {
        let (mut vendors, mut gh) = (Vendors::new(), GitHub::default());
        vendors.members = members;
        let (outcome, _) = mint(&mut vendors, &mut gh, &declared(), &[])?;
        assert_eq!(gh.get("production", FIRST_ADMIN), None);
        let row = outcome.rows.iter().find(|(id, _)| id == "apps-first-admin");
        assert!(row.is_some_and(|(_, why)| why.contains("exactly one member")));
        assert!(
            gh.get("production", "BEAR_DOWN_TURNSTILE_SECRET_KEY")
                .is_some(),
            "every other credential is still made"
        );
    }
    Ok(())
}
