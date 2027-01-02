//! DNS zones in the `cloudflare` stack: each zone's records, the Pages and
//! Workers custom domains they serve, its redirect rules and its TLS
//! settings (jimhillr.com phase 3, standards/docs/plans/2026-11-jimhillr-com.md).
//!
//! Jim, 2026-12-09: "We should do this all as IaC. I don't want to do
//! manual steps." A Pages or redirect host is a proxied `CNAME`, so the
//! zone's TLS settings and redirect rules apply to it; a host that serves a
//! Pages project is also that project's custom domain, and a host that
//! redirects gets a 301 in the zone's `http_request_dynamic_redirect`
//! ruleset. A host that serves a Worker is a Workers custom domain, which
//! makes its own proxied record, so it has no `CNAME` here
//! (infra/docs/plans/2026-12-workers-dev-off.md).

use crate::synth::Synth;
use crate::tfschema::cloudflare::{
    BuildDnsRecord, BuildPagesDomain, BuildR2Bucket, BuildR2BucketLifecycle,
    BuildR2BucketLifecycle_Rules, BuildR2BucketLifecycle_Rules_AbortMultipartUploadsTransition,
    BuildR2BucketLifecycle_Rules_AbortMultipartUploadsTransition_Condition,
    BuildR2BucketLifecycle_Rules_Conditions, BuildR2BucketLifecycle_Rules_DeleteObjectsTransition,
    BuildR2BucketLifecycle_Rules_DeleteObjectsTransition_Condition, BuildR2CustomDomain,
    BuildRuleset, BuildRuleset_Rules, BuildRuleset_Rules_ActionParameters,
    BuildRuleset_Rules_ActionParameters_FromValue,
    BuildRuleset_Rules_ActionParameters_FromValue_TargetUrl, BuildWebAnalyticsSite,
    BuildWorkersCustomDomain, BuildWorkersRoute, BuildZoneSetting,
};
use serde_json::json;
use terrars::{Referable, Variable};

/// What a host does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Serve the Pages project of this monorepo project's web app (its
    /// resource ID, or its old `jimhillr-` name) as a custom domain.
    Pages(&'static str),
    /// Answer every request with a 301 to the same path and query on this
    /// other host of the zone (its label, `@` for the apex).
    Redirect(&'static str),
    /// Serve this Worker (its name without `jimhillr-`) as a Workers custom
    /// domain. Its `workers.dev` address keeps working until the Worker
    /// turns it off.
    Worker(&'static str),
    /// Serve this Worker (its name without `jimhillr-`) through a Workers
    /// route on `<host>/*`, with no Pages project behind it. A route needs a
    /// proxied record to match, so the host keeps a `CNAME` to the zone's
    /// apex, which no request follows. What a [`Target::Pages`] host becomes
    /// when a Worker takes it over: the record only changes where it points,
    /// so the host never stops answering, as it would while a Workers custom
    /// domain replaced the record.
    WorkerRoute(&'static str),
    /// A DNS-only (not proxied) `CNAME` to a name outside the zone, for a
    /// vendor that serves the host with its own certificate and must see
    /// the record itself, such as Auth0's managed certificates for the
    /// sign-in domain.
    DnsOnly(&'static str),
    /// Serve this R2 bucket (its name without `jimhillr-`) read-only as an
    /// R2 custom domain: anyone may `GET` any object in it, so only public
    /// files go in such a bucket (standards decision 0047). Cloudflare makes
    /// the proxied record and certificate, so it has no `CNAME` here, and the
    /// bucket's `r2.dev` address stays off.
    Bucket(&'static str),
}

/// An Access application that covers a host, so a Worker host waits for
/// it: the custom domain `depends_on` the application, and the host never
/// answers before Access guards it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guard {
    pub host: String,
    /// The application's `OpenTofu` address.
    pub resource: String,
}

impl Guard {
    pub fn new(host: &str, resource: &str) -> Self {
        Self {
            host: host.to_string(),
            resource: resource.to_string(),
        }
    }
}

impl Referable for Guard {
    fn extract_ref(&self) -> String {
        self.resource.clone()
    }
}

/// One name in a zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    /// The label: `@` for the apex, else the part before the zone name.
    pub label: &'static str,
    pub target: Target,
    /// The ID of a record made by hand before the zone was code, imported
    /// so OpenTofu updates it instead of failing on a duplicate name.
    pub existing_record: Option<&'static str>,
}

/// A Cloudflare zone this stack owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    pub name: &'static str,
    /// The zone ID (not a secret: it is in every API URL for the zone).
    pub id: &'static str,
    pub hosts: Vec<Host>,
    /// The site tag of the zone's Cloudflare Web Analytics site, made
    /// outside IaC, adopted so its beacon stays off (`enabled = false`):
    /// an automatic site injects Cloudflare's beacon into every proxied host,
    /// including Blue Eel, which must load no analytics (SPRK-006).
    pub web_analytics_site: Option<&'static str>,
    /// `TXT` records a vendor checks to prove we own the zone.
    pub verifications: Vec<Verification>,
}

/// A `TXT` record that proves we own a name to a vendor, such as Google
/// Search Console. One made outside IaC is adopted: OpenTofu looks it up
/// by name, type and a piece of its content, then imports it, so the next
/// apply neither fails on a duplicate nor deletes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verification {
    /// The label: `@` for the apex.
    pub label: &'static str,
    /// The ID of this record in `OpenTofu` addresses.
    pub id: &'static str,
    /// The record's whole text, without the quotes DNS adds.
    pub content: &'static str,
    /// A piece of `content` that only this record of its name has, to
    /// find the one made by hand.
    pub finds_by: &'static str,
}

/// Every zone the stack owns.
pub fn zones() -> Vec<Zone> {
    vec![Zone {
        name: "jimhillr.com",
        id: "45326438cef725f2b5eb0e816b5504a8",
        // Made by Cloudflare on 2026-12-09 when the zone moved here, with
        // automatic setup on every host; found on blue-eel.jimhillr.com
        // by its privacy smoke test on 2026-12-13.
        web_analytics_site: Some("757eb553e501446880aa4e889f60d3cc"),
        // Jim, 2026-12-20: Chrome warned of phishing on pane.jimhillr.com,
        // and Safe Browsing lists jimhillr.com as having unsafe pages. Search
        // Console names the pages and takes the review request; Google added
        // this record through Cloudflare when Jim verified the domain, and
        // Jim asked for it in IaC.
        verifications: vec![Verification {
            label: "@",
            id: "google_search_console",
            content: "google-site-verification=QpNywRoACxAzLbt2wsphNlqXReQgjrAys37qtCQ2nwo",
            finds_by: "google-site-verification=",
        }],
        hosts: vec![
            // Jim, 2026-12-09: "jimhillr.com should permanently redirect to
            // www.jimhillr.com".
            Host {
                label: "@",
                target: Target::Redirect("www"),
                existing_record: Some("43f0eb8feeb231e16fa10d231c391161"),
            },
            // The public jimhillr site: jimhillr/www prerenders it and the
            // jimhillr-www Worker (jimhillr/www_worker) serves it, with
            // edge flags (standards decision 0018, amendment of 2026-12-12). Its old Pages
            // project is retired (standards/resources.toml).
            Host {
                label: "www",
                target: Target::WorkerRoute("www"),
                existing_record: Some("dedbc63219a10e115255fd375e7a7e67"),
            },
            // Jim, 2026-12-12: me and app "can point to our new 'me'
            // project"; app 301s to me so the site has one address.
            Host {
                label: "me",
                target: Target::Pages("me"),
                existing_record: Some("3a4de5ee1b2a8e403adc189a03ab4202"),
            },
            Host {
                label: "app",
                target: Target::Redirect("me"),
                existing_record: Some("0bc4c3d292bb84179cd5bb696295b81d"),
            },
            // sparkhill's two Pages sites (SUB-001), asked by Jim on
            // 2026-12-13: "move everything". The pages.dev addresses keep
            // working.
            Host {
                label: "sparkhill",
                target: Target::Pages("sparkhill"),
                existing_record: None,
            },
            // Blue Eel's API Worker serves its pages too (user feedback
            // phase 6), so Send feedback and Ask for help post to the
            // page's own origin. Its old Pages project is retired
            // (standards/resources.toml).
            Host {
                label: "blue-eel",
                target: Target::WorkerRoute("blue-eel-api"),
                existing_record: None,
            },
            // Blue Eel's API Worker (SUB-002, cost decision 0005), which
            // replaced its management app's hosts when every page moved
            // into Blue Eel (standards decision 0044 item 6).
            nested_worker_host("api.blue-eel", "blue-eel-api"),
            // Every live Worker on its own host (Jim, 2026-12-12: move the
            // Workers to jimhillr.com, then turn workers.dev off;
            // infra/docs/plans/2026-12-workers-dev-off.md). Both addresses
            // work until each project moves its holders over.
            worker_host("secrets"),
            worker_host("forge-merger"),
            worker_host("forge-reviewer"),
            // forge's Git LFS store (forge/lfs_worker, forge decision 0021):
            // one LFS store for both forges. Its Worker is a resource ID
            // (NAM-202), so the label is the project's name (SUB-002).
            Host {
                label: "forge-lfs",
                target: Target::Worker(FORGE_LFS_WORKER),
                existing_record: None,
            },
            // The deploy service (deploy/service, deploy decision 0001),
            // where Push Main's job hands over what it built. Its Worker is
            // a resource ID (NAM-202) too.
            Host {
                label: "deploy",
                target: Target::Worker(DEPLOY_WORKER),
                existing_record: None,
            },
            worker_host("tofu-state"),
            worker_host("pane"),
            // cookbook's public site (SUB-001), Jim 2026-12-13: "move
            // everything" off pages.dev and workers.dev.
            // jimhillr-cookbook.pages.dev keeps answering too.
            Host {
                label: "cookbook",
                target: Target::Pages("cookbook"),
                existing_record: None,
            },
            worker_host("telemetry"),
            worker_host("sponsor"),
            // Cahokia's site (SUB-001), Jim 2026-12-13: "move everything"
            // off pages.dev. jimhillr-cahokia.pages.dev keeps answering too.
            Host {
                label: "cahokia",
                target: Target::Pages("cahokia"),
                existing_record: None,
            },
            worker_host("cookbook-manage"),
            // Cued (SUB-001): its Worker serves the app and its API on one
            // address (cued/docs/product.toml). Jim, 2026-12-31: build the
            // plan that opens it here.
            Host {
                label: "cued",
                target: Target::Worker(CUED_WORKER),
                existing_record: None,
            },
            // Bear Down (standards decision 0031, jimhillr.com phase 4;
            // Jim, 2026-12-13: "Lets move everything"). Its pages.dev
            // address keeps serving the same deployment.
            Host {
                label: "bear-down",
                target: Target::Pages("bear_down"),
                existing_record: None,
            },
            // Bear Down's API Worker (bear_down/live, decision 0015): live
            // scores and site passes on its API host (SUB-002, cost decision
            // 0005 point 9). Its name is a resource ID (NAM-202).
            nested_worker_host("api.bear-down", BEAR_DOWN_LIVE_WORKER),
            // Controlled Chaos (SUB-001), Jim 2026-12-13: "move everything"
            // off pages.dev. jimhillr-controlled-chaos.pages.dev keeps
            // answering too.
            Host {
                label: "controlled-chaos",
                target: Target::Pages("controlled_chaos"),
                existing_record: None,
            },
            // The Psy-Ents, every book as a flip book (SUB-001). Jim,
            // 2026-12-28: "Can we make a website for psy ents and link to it
            // from my personal page?"
            Host {
                label: "psy-ents",
                target: Target::Pages("psy_ents"),
                existing_record: None,
            },
            // Game downloads (standards decision 0047, forge phase 1): the
            // jimhillr-artifacts bucket, read-only, so players and the
            // CHAOS-008 evals never need GitHub Releases once the repository
            // is private. `standards/scripts/downloads.sh` writes it.
            Host {
                label: "artifacts",
                target: Target::Bucket("artifacts"),
                existing_record: None,
            },
            // Where people sign in to every jimhillr app (Auth0 custom domain,
            // auth0 decision 0005). DNS-only: Auth0 issues the certificate and
            // must see its own origin, which the auth0 stack prints as
            // `sign_in_origin` (Jim, 2026-12-15: "Can't you update the DNS?").
            Host {
                label: "account",
                target: Target::DnsOnly(SIGN_IN_ORIGIN),
                existing_record: None,
            },
        ],
    }]
}

/// The host Auth0 serves `account.jimhillr.com` from, as the auth0 stack's
/// `sign_in_origin` output prints it. Auth0 picked it when it made the
/// custom domain (`cd_qogDZwUQUL50LlXK`); if that output changes, this
/// must follow it.
pub const SIGN_IN_ORIGIN: &str =
    "dev-jdadpn4pckxevrv5-cd-qogdzwuqul50llxk.edge.tenants.us.auth0.com";

/// A host named after the Worker it serves (SUB-002): `pane` serves
/// `jimhillr-pane`.
const fn worker_host(name: &'static str) -> Host {
    Host {
        label: name,
        target: Target::Worker(name),
        existing_record: None,
    }
}

/// Bear Down's live Worker, a resource ID (NAM-202,
/// bear_down/docs/resources/), served on `api.bear-down`.
const BEAR_DOWN_LIVE_WORKER: &str = "jhr-sv-p1-q190wfq5";

/// Cued's Worker, a resource ID (NAM-202, cued/docs/resources/), served on
/// `cued`.
const CUED_WORKER: &str = "jhr-sv-p1-tf0wmm6e";

/// forge's Git LFS store Worker, a resource ID (NAM-202,
/// forge/docs/resources/), served on `forge-lfs`.
const FORGE_LFS_WORKER: &str = "jhr-sv-p1-9f4h12dt";

/// The deploy service's Worker, a resource ID (NAM-202,
/// deploy/docs/resources/), served on `deploy`.
const DEPLOY_WORKER: &str = "jhr-sv-p1-j3a4ysq6";

/// A Worker on a second-level host `<role>.<site>` (SUB-002, sparkhill
/// decision 0003): `api.blue-eel` serves `jimhillr-blue-eel-api`, and
/// `api.bear-down` serves the resource ID `jhr-sv-p1-q190wfq5`. A
/// Workers custom domain brings its own certificate, so it may nest where
/// a Pages or redirect host may not.
const fn nested_worker_host(label: &'static str, worker: &'static str) -> Host {
    Host {
        label,
        target: Target::Worker(worker),
        existing_record: None,
    }
}

/// The Worker a [`Target::Worker`] names: a resource ID (NAM-202) as it
/// is, or `jimhillr-<name>` for a Worker named before that rule (NAM-207).
pub fn worker_service(name: &str) -> String {
    if crate::constructs::is_resource_id(name, "sv") {
        name.to_string()
    } else {
        format!("jimhillr-{name}")
    }
}

/// Every zone's TLS settings (infra/issues/zone-tls-settings-in-iac.md):
/// HTTPS only, TLS 1.2 or newer, and origins checked against a valid
/// certificate. Zone HSTS waits until every host is known to serve HTTPS.
pub const TLS_SETTINGS: &[(&str, &str)] = &[
    ("always_use_https", "on"),
    ("automatic_https_rewrites", "on"),
    ("min_tls_version", "1.2"),
    ("ssl", "strict"),
    ("tls_1_3", "on"),
];

impl Zone {
    /// The full name of a label in this zone.
    pub fn fqdn(&self, label: &str) -> String {
        if label == "@" {
            self.name.to_string()
        } else {
            format!("{label}.{}", self.name)
        }
    }

    /// A name for OpenTofu addresses: `jimhillr.com` is `jimhillr_com`.
    pub fn tf_name(&self) -> String {
        self.name.replace(['.', '-'], "_")
    }

    /// Where a host's `CNAME` points: a Pages project's own `pages.dev`
    /// name, or for a redirect the host it redirects to (the record only
    /// has to be proxied for the rule to run), or for a Worker's route the
    /// zone's apex (likewise). A Worker or bucket host has none: its custom
    /// domain makes its own record.
    pub fn cname_target(&self, host: &Host) -> Option<String> {
        match host.target {
            Target::Pages(project) => Some(format!("{}.pages.dev", super::pages_project(project))),
            Target::Redirect(to) => Some(self.fqdn(to)),
            Target::WorkerRoute(_) => Some(self.fqdn("@")),
            Target::DnsOnly(to) => Some(to.to_string()),
            Target::Worker(_) | Target::Bucket(_) => None,
        }
    }
}

/// The part of an `OpenTofu` address a label gives: `apex` for `@`, and
/// `forge_merger` for `forge-merger`, and `api_blue_eel` for
/// `api.blue-eel`.
fn label_id(label: &str) -> String {
    if label == "@" {
        "apex".to_string()
    } else {
        label.replace(['-', '.'], "_")
    }
}

/// Add every zone's records, Pages and Workers domains, redirects, rate
/// limits and TLS settings. A Worker host depends on each Access
/// application in `guards` that covers it.
pub fn add_all(
    stack: &mut terrars::Stack,
    synth: &mut Synth,
    account_id: &Variable<String>,
    guards: &[Guard],
) {
    for zone in zones() {
        add_zone(stack, synth, account_id, &zone, guards);
    }
}

fn add_zone(
    stack: &mut terrars::Stack,
    synth: &mut Synth,
    account_id: &Variable<String>,
    zone: &Zone,
    guards: &[Guard],
) {
    let zone_tf = zone.tf_name();
    for host in &zone.hosts {
        let tf_id = format!("{zone_tf}_{}", label_id(host.label));
        let Some(content) = zone.cname_target(host) else {
            if let Target::Worker(name) = host.target {
                add_worker_domain(stack, account_id, zone, host, name, tf_id, guards);
            } else if let Target::Bucket(name) = host.target {
                add_bucket_domain(stack, account_id, zone, host, name, tf_id);
            }
            continue;
        };
        BuildDnsRecord {
            tf_id: tf_id.clone(),
            name: zone.fqdn(host.label).into(),
            // 1 is "automatic", the only TTL a proxied record has, and a
            // fine one for a DNS-only record.
            ttl: 1.0.into(),
            type_: "CNAME".into(),
            zone_id: zone.id.into(),
        }
        .build(stack)
        .set_content(content)
        .set_proxied(!matches!(host.target, Target::DnsOnly(_)))
        .set_comment("Managed by infra (cloudflare stack)")
        .set_prevent_destroy(true);
        if let Some(record) = host.existing_record {
            synth.import(
                format!("cloudflare_dns_record.{tf_id}"),
                &format!("{}/{record}", zone.id),
            );
        }
        if let Target::WorkerRoute(name) = host.target {
            add_worker_route(stack, zone, host, name, &tf_id, guards);
        }
        if let Target::Pages(project) = host.target {
            BuildPagesDomain {
                tf_id,
                account_id: account_id.into(),
                name: zone.fqdn(host.label).into(),
                project_name: super::pages_project(project).into(),
            }
            .build(stack)
            .set_prevent_destroy(true);
        }
    }
    add_verifications(stack, synth, zone);
    add_redirects(stack, zone);
    super::rate_limit::add(stack, zone);
    super::worker_paths::add(stack, zone);
    add_web_analytics_off(stack, synth, account_id, zone);
    for (setting, value) in TLS_SETTINGS {
        BuildZoneSetting {
            tf_id: format!("{zone_tf}_{setting}"),
            setting_id: (*setting).into(),
            value: json!(value).into(),
            zone_id: zone.id.into(),
        }
        .build(stack)
        .set_prevent_destroy(true);
    }
}

/// Each ownership `TXT` record of the zone, adopted if it was made by hand:
/// a `cloudflare_dns_records` lookup finds it during the plan, and the
/// import takes its ID from there.
fn add_verifications(stack: &mut terrars::Stack, synth: &mut Synth, zone: &Zone) {
    for record in &zone.verifications {
        let tf_id = format!("{}_{}", zone.tf_name(), record.id);
        BuildDnsRecord {
            tf_id: tf_id.clone(),
            name: zone.fqdn(record.label).into(),
            ttl: 1.0.into(),
            type_: "TXT".into(),
            zone_id: zone.id.into(),
        }
        .build(stack)
        // Quoted, as Cloudflare keeps a `TXT` record's content.
        .set_content(format!("\"{}\"", record.content))
        .set_proxied(false)
        .set_comment("Managed by infra (cloudflare stack)")
        // Deleting it would un-verify the domain with the vendor.
        .set_prevent_destroy(true);
        synth.data(
            "cloudflare_dns_records",
            &tf_id,
            json!({
                "zone_id": zone.id,
                "type": "TXT",
                "name": { "exact": zone.fqdn(record.label) },
                "content": { "contains": record.finds_by },
                "max_items": 1,
            }),
        );
        synth.import(
            format!("cloudflare_dns_record.{tf_id}"),
            &format!(
                "{}/${{data.cloudflare_dns_records.{tf_id}.result[0].id}}",
                zone.id
            ),
        );
    }
}

/// A Workers custom domain: Cloudflare makes its proxied record and
/// certificate. It waits for every Access application covering the host.
fn add_worker_domain(
    stack: &mut terrars::Stack,
    account_id: &Variable<String>,
    zone: &Zone,
    host: &Host,
    name: &str,
    tf_id: String,
    guards: &[Guard],
) {
    let hostname = zone.fqdn(host.label);
    let mut domain = BuildWorkersCustomDomain {
        tf_id,
        account_id: account_id.into(),
        hostname: hostname.as_str().into(),
        service: worker_service(name).into(),
    }
    .build(stack)
    .set_zone_id(zone.id)
    .set_prevent_destroy(true);
    for guard in guards.iter().filter(|g| g.host == hostname) {
        domain = domain.depends_on(guard);
    }
}

/// How long an object stays in a bucket a host serves before R2 deletes
/// it (standards decision 0047: 30 days for game builds and tools, which
/// are uploaded again every week), and how long an unfinished multipart
/// upload may linger (1 day, every bucket).
pub const BUCKET_RETENTION_DAYS: u32 = 30;
const MULTIPART_ABORT_SECONDS: f64 = 86_400.0;

/// The bucket `jimhillr-<name>`, its retention rules and an R2 custom
/// domain serving it read-only. The bucket comes first, so one apply makes
/// all three (Jim, 2026-12-15: "ALWAYS fix the IaC"); the plan guard counts
/// it against the `r2_buckets` budget, as `free-tiers.sh r2-bucket` did.
/// Cloudflare makes the domain's proxied record and certificate, and the
/// zone's TLS settings apply. Objects are cached at the edge as long as
/// their own `Cache-Control` says (`standards/scripts/downloads.sh` sets
/// it).
fn add_bucket_domain(
    stack: &mut terrars::Stack,
    account_id: &Variable<String>,
    zone: &Zone,
    host: &Host,
    name: &str,
    tf_id: String,
) {
    let bucket = BuildR2Bucket {
        tf_id: label_id(name),
        account_id: account_id.into(),
        name: bucket_name(name).into(),
    }
    .build(stack)
    // Holds the downloads: never deleted by IaC (infra decision 0003).
    .set_prevent_destroy(true);
    let max_age = f64::from(BUCKET_RETENTION_DAYS) * 86_400.0;
    BuildR2BucketLifecycle {
        tf_id: label_id(name),
        account_id: account_id.into(),
        bucket_name: bucket.name().into(),
    }
    .build(stack)
    .set_rules(vec![
        BuildR2BucketLifecycle_Rules {
            conditions: BuildR2BucketLifecycle_Rules_Conditions { prefix: "".into() }.build(),
            enabled: true.into(),
            id: "expire-objects".into(),
        }
        .build()
        .set_delete_objects_transition(
            BuildR2BucketLifecycle_Rules_DeleteObjectsTransition {}
                .build()
                .set_condition(
                    BuildR2BucketLifecycle_Rules_DeleteObjectsTransition_Condition {
                        type_: "Age".into(),
                    }
                    .build()
                    .set_max_age(max_age),
                ),
        )
        .set_abort_multipart_uploads_transition(
            BuildR2BucketLifecycle_Rules_AbortMultipartUploadsTransition {}
                .build()
                .set_condition(
                    BuildR2BucketLifecycle_Rules_AbortMultipartUploadsTransition_Condition {
                        max_age: MULTIPART_ABORT_SECONDS.into(),
                        type_: "Age".into(),
                    }
                    .build(),
                ),
        ),
    ]);
    BuildR2CustomDomain {
        tf_id,
        account_id: account_id.into(),
        bucket_name: bucket.name().into(),
        domain: zone.fqdn(host.label).into(),
        enabled: true.into(),
        zone_id: zone.id.into(),
    }
    .build(stack)
    .set_min_tls("1.2")
    .set_prevent_destroy(true);
}

/// The R2 bucket a [`Target::Bucket`] names: `jimhillr-<name>`.
pub fn bucket_name(name: &str) -> String {
    format!("jimhillr-{name}")
}

/// A Workers route sending every request for the host to the Worker
/// `jimhillr-<name>`. It waits for every Access application covering the
/// host, so the Worker never answers before Access guards its paths.
fn add_worker_route(
    stack: &mut terrars::Stack,
    zone: &Zone,
    host: &Host,
    name: &str,
    tf_id: &str,
    guards: &[Guard],
) {
    let hostname = zone.fqdn(host.label);
    let mut route = BuildWorkersRoute {
        tf_id: tf_id.to_string(),
        pattern: format!("{hostname}/*").into(),
        zone_id: zone.id.into(),
    }
    .build(stack)
    .set_script(worker_service(name))
    .set_prevent_destroy(true);
    for guard in guards.iter().filter(|g| g.host == hostname) {
        route = route.depends_on(guard);
    }
}

/// The zone's Web Analytics site, adopted with RUM turned off, so
/// Cloudflare injects no beacon into any host of the zone. `auto_install =
/// false` alone left the zone's RUM on and the beacon injected (Blue Eel's
/// smoke test, 2026-12-13 04:40 UTC); Cloudflare takes `enabled` only with
/// `auto_install = true`, and `enabled = false` turns RUM off for the zone. A site that
/// wants analytics loads its own beacon with its own `pages.dev` site
/// (the `cloudflare` stack's `web_analytics` sites).
fn add_web_analytics_off(
    stack: &mut terrars::Stack,
    synth: &mut Synth,
    account_id: &Variable<String>,
    zone: &Zone,
) {
    let Some(tag) = zone.web_analytics_site else {
        return;
    };
    let tf_id = format!("{}_zone", zone.tf_name());
    BuildWebAnalyticsSite {
        tf_id: tf_id.clone(),
        account_id: account_id.into(),
    }
    .build(stack)
    .set_zone_tag(zone.id)
    .set_auto_install(true)
    .set_enabled(false)
    .set_prevent_destroy(true);
    synth.import(
        format!("cloudflare_web_analytics_site.{tf_id}"),
        &format!("${{var.cloudflare_account_id}}/{tag}"),
    );
}

/// The zone's single redirect rules, one 301 per redirecting host, keeping
/// the path and query string, then its old links' redirects (`old_links.rs`).
fn add_redirects(stack: &mut terrars::Stack, zone: &Zone) {
    let rules: Vec<_> = zone
        .hosts
        .iter()
        .filter_map(|host| match host.target {
            Target::Redirect(to) => Some((host, to)),
            Target::Pages(_)
            | Target::Worker(_)
            | Target::WorkerRoute(_)
            | Target::DnsOnly(_)
            | Target::Bucket(_) => None,
        })
        .map(|(host, to)| {
            let from = zone.fqdn(host.label);
            BuildRuleset_Rules {
                action: "redirect".into(),
                expression: format!("(http.host eq \"{from}\")").into(),
            }
            .build()
            .set_ref(format!("redirect_{}", label_id(host.label)))
            .set_description(format!("301 {from} to {}", zone.fqdn(to)))
            .set_enabled(true)
            .set_action_parameters(
                BuildRuleset_Rules_ActionParameters {}
                    .build()
                    .set_from_value(
                        BuildRuleset_Rules_ActionParameters_FromValue {
                            target_url: BuildRuleset_Rules_ActionParameters_FromValue_TargetUrl {}
                                .build()
                                .set_expression(format!(
                                    "concat(\"https://{}\", http.request.uri.path)",
                                    zone.fqdn(to)
                                )),
                        }
                        .build()
                        .set_status_code(301.0)
                        .set_preserve_query_string(true),
                    ),
            )
        })
        .chain(super::old_links::rules(zone))
        .collect();
    if rules.is_empty() {
        return;
    }
    BuildRuleset {
        tf_id: format!("{}_redirects", zone.tf_name()),
        kind: "zone".into(),
        name: format!("{} redirects", zone.name).into(),
        phase: "http_request_dynamic_redirect".into(),
    }
    .build(stack)
    .set_zone_id(zone.id)
    .set_description("Single Redirects, managed by infra (cloudflare stack)")
    .set_rules(rules)
    .set_prevent_destroy(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_redirect_points_at_a_host_of_its_zone() {
        for zone in zones() {
            for host in &zone.hosts {
                if let Target::Redirect(to) = host.target {
                    assert!(
                        zone.hosts
                            .iter()
                            .any(|h| h.label == to && h.target != host.target),
                        "{} redirects to {to}, which isn't a host of {}",
                        zone.fqdn(host.label),
                        zone.name
                    );
                }
            }
        }
    }

    /// SUB-002 and SUB-004 in standards/docs/subdomains.md: a Pages host is
    /// named after its Pages project, one kebab-case level deep, and no
    /// label names something other than a project.
    #[test]
    fn hosts_follow_the_subdomain_standard() {
        const NOT_A_PROJECT: &[&str] = &["mail", "api", "auth", "login", "admin", "status"];
        // The roles a Worker may take under its site (SUB-002): `api` is
        // reserved as a first-level label, never as `api.<site>`.
        const ROLES: &[&str] = &["manage", "api"];
        for zone in zones() {
            for host in &zone.hosts {
                let label = host.label;
                let kebab = |part: &str| {
                    !part.is_empty()
                        && part
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                };
                if let Some((role, site)) = label.split_once('.') {
                    // Only a Worker nests, as <role>.<site> serving
                    // jimhillr-<site>-<role> or a resource ID (NAM-202),
                    // under a site the zone has.
                    assert!(
                        kebab(role) && kebab(site),
                        "{label} is not two kebab-case levels"
                    );
                    assert!(
                        matches!(host.target, Target::Worker(name)
                            if name == format!("{site}-{role}")
                                || crate::constructs::is_resource_id(name, "sv")),
                        "{label}: only a Worker named <site>-<role> may nest (SUB-002)"
                    );
                    assert!(
                        zone.hosts.iter().any(|h| h.label == site),
                        "{label} nests under {site}, which isn't a host of {}",
                        zone.name
                    );
                    assert!(
                        ROLES.contains(&role),
                        "{label}: a nested role is `manage` or `api` (SUB-002)"
                    );
                    assert!(
                        !NOT_A_PROJECT.contains(&site),
                        "{label} uses a reserved label (SUB-004)"
                    );
                    assert_eq!(
                        host.existing_record, None,
                        "a Workers custom domain makes its own record"
                    );
                    continue;
                }
                assert!(
                    label == "@" || kebab(label),
                    "{label} is not one kebab-case level"
                );
                assert!(
                    !NOT_A_PROJECT.contains(&label),
                    "{label} is reserved (SUB-004)"
                );
                if let Target::Pages(project) = host.target {
                    assert_eq!(
                        label,
                        project.replace('_', "-"),
                        "a Pages host is named after its Pages project (SUB-002)"
                    );
                }
                if let Target::Worker(name) = host.target {
                    // A Worker named by a resource ID takes its project's
                    // name instead, since the ID says nothing (SUB-002).
                    assert!(
                        label == name || crate::constructs::is_resource_id(name, "sv"),
                        "a Worker host is named after its Worker (SUB-002)"
                    );
                    assert_eq!(
                        host.existing_record, None,
                        "a Workers custom domain makes its own record"
                    );
                }
            }
        }
    }

    /// sparkhill's hosts (Jim, 2026-12-13; sparkhill decision 0003): the
    /// management app nests under Blue Eel and gets an address of its own.
    #[test]
    fn blue_eel_and_its_management_app_have_their_hosts() {
        let zone = &zones()[0];
        let host = |label| zone.hosts.iter().find(|h| h.label == label);
        assert_eq!(
            host("blue-eel").map(|h| h.target.clone()),
            Some(Target::WorkerRoute("blue-eel-api"))
        );
        assert_eq!(
            host("blue-eel")
                .and_then(|h| zone.cname_target(h))
                .as_deref(),
            Some("jimhillr.com"),
            "nothing points at the retired Pages project"
        );
        assert_eq!(
            host("sparkhill").map(|h| h.target.clone()),
            Some(Target::Pages("sparkhill"))
        );
        let api = host("api.blue-eel");
        assert_eq!(
            api.map(|h| h.target.clone()),
            Some(Target::Worker("blue-eel-api"))
        );
        assert_eq!(zone.fqdn("api.blue-eel"), "api.blue-eel.jimhillr.com");
        assert_eq!(label_id("api.blue-eel"), "api_blue_eel");
        // The management app's hosts are retired (standards decision 0044).
        assert!(host("manage.blue-eel").is_none());
        assert!(host("blue-eel-manage").is_none());
    }

    /// Blue Eel loads no analytics (sparkhill SPRK-006), so no zone may let
    /// Cloudflare inject its beacon into every host.
    #[test]
    fn every_zone_keeps_cloudflare_from_injecting_a_beacon() -> anyhow::Result<()> {
        let synth = crate::stacks::cloudflare::synth(&[], &[])?;
        for zone in zones() {
            let tag = zone
                .web_analytics_site
                .unwrap_or_else(|| panic!("{} has no adopted Web Analytics site", zone.name));
            let tf_id = format!("{}_zone", zone.tf_name());
            let site = &synth.json["resource"]["cloudflare_web_analytics_site"][&tf_id];
            assert_eq!(site["enabled"], false, "RUM stays off for {}", zone.name);
            assert_eq!(site["zone_tag"], zone.id);
            assert!(
                synth.json["import"]
                    .as_array()
                    .is_some_and(|imports| imports.iter().any(|i| i["to"]
                        == format!("cloudflare_web_analytics_site.{tf_id}")
                        && i["id"] == format!("${{var.cloudflare_account_id}}/{tag}"))),
                "{} must be imported",
                zone.name
            );
        }
        Ok(())
    }

    /// Google Search Console's record (Jim, 2026-12-20) is in IaC and
    /// adopted by a lookup, so the apply neither duplicates nor deletes it.
    #[test]
    fn google_search_console_record_is_adopted() -> anyhow::Result<()> {
        let synth = crate::stacks::cloudflare::synth(&[], &[])?;
        let id = "jimhillr_com_google_search_console";
        let record = &synth.json["resource"]["cloudflare_dns_record"][id];
        assert_eq!(record["type"], "TXT");
        assert_eq!(record["name"], "jimhillr.com");
        assert!(
            record["content"]
                .as_str()
                .is_some_and(|c| c.starts_with("\"google-site-verification="))
        );
        let lookup = &synth.json["data"]["cloudflare_dns_records"][id];
        assert_eq!(lookup["name"]["exact"], "jimhillr.com");
        assert_eq!(lookup["content"]["contains"], "google-site-verification=");
        assert!(synth.json["import"].as_array().is_some_and(|imports| imports
            .iter()
            .any(|i| i["to"] == format!("cloudflare_dns_record.{id}")
                && i["id"]
                    == format!(
                        "45326438cef725f2b5eb0e816b5504a8/${{data.cloudflare_dns_records.{id}.result[0].id}}"
                    ))));
        Ok(())
    }

    #[test]
    fn the_sign_in_domain_is_a_dns_only_cname_to_auth0() -> anyhow::Result<()> {
        let zones = zones();
        let zone = zones.first().ok_or_else(|| anyhow::anyhow!("no zone"))?;
        let host = zone
            .hosts
            .iter()
            .find(|h| zone.fqdn(h.label) == super::super::auth0_branding::SIGN_IN_DOMAIN)
            .ok_or_else(|| anyhow::anyhow!("account.jimhillr.com is not a host"))?;
        assert_eq!(host.target, Target::DnsOnly(SIGN_IN_ORIGIN));
        assert_eq!(zone.cname_target(host).as_deref(), Some(SIGN_IN_ORIGIN));
        assert!(SIGN_IN_ORIGIN.ends_with(".edge.tenants.us.auth0.com"));
        Ok(())
    }

    /// Game downloads (standards decision 0047): `artifacts.jimhillr.com`
    /// serves the bucket the nightly downloads publish to, read-only, with
    /// no `CNAME` of ours and TLS 1.2 or newer.
    #[test]
    fn artifacts_host_serves_the_downloads_bucket() -> anyhow::Result<()> {
        let cloudflare = super::super::cloudflare::synth(
            &super::super::web_apps(),
            &super::super::access_apps(),
        )?;
        let domain =
            &cloudflare.json["resource"]["cloudflare_r2_custom_domain"]["jimhillr_com_artifacts"];
        assert_eq!(domain["domain"], "artifacts.jimhillr.com");
        assert_eq!(
            domain["bucket_name"], "${cloudflare_r2_bucket.artifacts.name}",
            "the domain waits for the bucket"
        );
        let bucket = &cloudflare.json["resource"]["cloudflare_r2_bucket"]["artifacts"];
        assert_eq!(bucket["name"], "jimhillr-artifacts");
        assert_eq!(bucket["lifecycle"]["prevent_destroy"], true);
        let rules =
            &cloudflare.json["resource"]["cloudflare_r2_bucket_lifecycle"]["artifacts"]["rules"][0];
        assert_eq!(rules["enabled"], true);
        assert_eq!(rules["conditions"]["prefix"], "");
        assert_eq!(
            rules["delete_objects_transition"]["condition"]["max_age"],
            f64::from(BUCKET_RETENTION_DAYS) * 86_400.0
        );
        assert_eq!(
            rules["abort_multipart_uploads_transition"]["condition"]["max_age"],
            86_400.0
        );
        assert_eq!(domain["enabled"], true);
        assert_eq!(domain["min_tls"], "1.2");
        assert_eq!(domain["zone_id"], zones()[0].id);
        assert!(
            cloudflare.json["resource"]["cloudflare_dns_record"]
                .get("jimhillr_com_artifacts")
                .is_none()
        );
        let workflow = include_str!("../../../.github/workflows/nightly-downloads.yml");
        assert!(
            workflow.contains(&format!("R2_BUCKET: {}", bucket_name("artifacts"))),
            "nightly-downloads.yml publishes to another bucket"
        );
        Ok(())
    }

    #[test]
    fn jimhillr_com_hosts_follow_jims_choices() {
        let zone = &zones()[0];
        let target = |label| {
            zone.hosts
                .iter()
                .find(|h| h.label == label)
                .map(|h| h.target.clone())
        };
        assert_eq!(target("@"), Some(Target::Redirect("www")));
        assert_eq!(target("www"), Some(Target::WorkerRoute("www")));
        assert_eq!(target("me"), Some(Target::Pages("me")));
        assert_eq!(target("app"), Some(Target::Redirect("me")));
        assert_eq!(target("cookbook"), Some(Target::Pages("cookbook")));
        assert_eq!(target("cahokia"), Some(Target::Pages("cahokia")));
        assert_eq!(
            zone.cname_target(&zone.hosts[1]).as_deref(),
            Some("jimhillr.com"),
            "nothing points at the retired Pages project"
        );
        assert_eq!(
            zone.cname_target(&zone.hosts[0]).as_deref(),
            Some("www.jimhillr.com")
        );
    }
}
