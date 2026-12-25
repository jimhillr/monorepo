//! Cloudflare Email Routing in the `cloudflare` stack: the zones that
//! receive mail.
//!
//! The standard privacy page (design_system decision 0001, open question
//! 3) names privacy@jimhillr.com as the contact, so the address must work
//! before any page shows it (`design_system/issues/standard-privacy-page.md`).
//! Jim, 2026-12-23: no forwarding to a personal inbox ("I don't really want
//! things going to my personal email since I would mostly ignore it in
//! that context. I think logging it to a long term storage and surfacing
//! it in pane as a human task is the way to go."). So the privacy rule hands
//! privacy@ to the privacy inbox Email Worker ([`Route`], design_system
//! decision 0005), which keeps each message, answers it and lists it in
//! pane. Every other address on the zone bounces (no catch-all).
//!
//! The one exception is [`GATE`] (Jim, 2026-12-24: "can we make a forwarding
//! email at jimhillr.com?"). Each forge mails it a link to confirm it as the
//! committer address of the gate's signed commits (forge decision 0022), and
//! only a person may click those, so it forwards to the account's member.
//! Every forward goes to that member's address with the [`TAG`] tag (Jim,
//! 2026-12-24), through [`forward_to`]. The address is read at plan time and
//! `sensitive`, so it is never in git or a plan log. Cloudflare refuses the rule until the destination's owner
//! clicks its own link. The forward goes once both forges have confirmed the
//! address (`forge/issues/gate-signing-turn-on.md`).
//!
//! Turning routing on makes Cloudflare add and lock its own DNS records on
//! the zone (three `MX` records on the apex, the apex SPF `TXT` record and
//! a DKIM `TXT` record), so `zones.rs` lists none of them, as with
//! `email_sending.rs`. Email Routing is free on every plan.

use crate::tfschema::cloudflare::{
    BuildEmailRoutingAddress, BuildEmailRoutingDns, BuildEmailRoutingRule,
    BuildEmailRoutingRule_Actions, BuildEmailRoutingRule_Matchers, BuildEmailRoutingSettings,
};
use terrars::{Expr as _, PrimExpr, Variable};

/// The gate App's address, named exactly as the App (Jim, 2026-12-24).
pub const GATE: &str = "jimhillr-gate@jimhillr.com";

/// The plus tag on every address we forward to (Jim, 2026-12-24: "I want all
/// forwarding from cloudflare to be" the `+jimhillr` one), so that mail can
/// be told apart and filtered.
const TAG: &str = "jimhillr";

/// Where every forward goes: `member`'s address with [`TAG`] as its plus
/// tag, in place of any tag it already has.
fn forward_to(stack: &terrars::Stack, member: &PrimExpr<String>) -> PrimExpr<String> {
    let (_, address) = member.expr_raw();
    stack.expr(format!(
        "sensitive(replace({address}, \"/([+][^@]*)?@/\", \"+{TAG}@\"))"
    ))
}

/// A zone that receives mail through Email Routing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receiver {
    /// The zone's name.
    pub zone: &'static str,
    /// The zone's ID.
    pub zone_id: &'static str,
}

impl Receiver {
    /// A name for `OpenTofu` addresses: `jimhillr.com` is `jimhillr_com`.
    fn tf_name(&self) -> String {
        self.zone.replace(['.', '-'], "_")
    }
}

/// Every zone with Email Routing.
pub fn receivers() -> Vec<Receiver> {
    vec![Receiver {
        zone: "jimhillr.com",
        zone_id: "45326438cef725f2b5eb0e816b5504a8",
    }]
}

/// A host inside a receiving zone that takes mail on its own name. The zone
/// itself is a [`Receiver`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailHost {
    /// The host, such as `blue-eel.jimhillr.com`.
    pub host: &'static str,
    /// The ID of the zone that holds it, a [`Receiver`]'s.
    pub zone_id: &'static str,
}

impl MailHost {
    /// A name for `OpenTofu` addresses: `blue-eel.jimhillr.com` is
    /// `blue_eel_jimhillr_com`.
    fn tf_name(&self) -> String {
        self.host.replace(['.', '-'], "_")
    }
}

/// Every host with mail of its own. A zone holds at most 30 mail domains,
/// routing and sending together.
pub fn mail_hosts() -> Vec<MailHost> {
    vec![MailHost {
        // On trial while the same name serves the site (standards decision
        // 0055 item 3, spikes/product_mail).
        host: "blue-eel.jimhillr.com",
        zone_id: "45326438cef725f2b5eb0e816b5504a8",
    }]
}

/// The trial's throwaway Email Worker (spikes/product_mail), record
/// docs/resources/jhr-sv-s1-f0e6j289.toml.
const TRIAL_WORKER: &str = "jhr-sv-s1-f0e6j289";

/// One address that hands its mail to an Email Worker, never to a personal
/// inbox (Jim, 2026-12-23).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The full address.
    pub address: &'static str,
    /// The zone it is on.
    pub zone_id: &'static str,
    /// The Email Worker's name, a resource ID whose record names its
    /// project (NAM-203). The Worker must exist before this applies, so it
    /// lands and deploys first.
    pub worker: &'static str,
}

impl Route {
    /// A name for `OpenTofu` addresses: `privacy@jimhillr.com` is
    /// `privacy_at_jimhillr_com`.
    fn tf_name(&self) -> String {
        self.address
            .replace('@', "_at_")
            .replace(['.', '-', '+'], "_")
    }
}

/// Every address with a rule.
pub fn routes() -> Vec<Route> {
    vec![
        Route {
            // design_system/privacy_inbox (design_system decision 0005), record
            // design_system/docs/resources/jhr-sv-p1-22g4tq5b.toml.
            address: "privacy@jimhillr.com",
            zone_id: "45326438cef725f2b5eb0e816b5504a8",
            worker: "jhr-sv-p1-22g4tq5b",
        },
        // The two forms on trial for a product's own address (standards
        // decision 0055 item 3). No page shows either.
        Route {
            address: "privacy@blue-eel.jimhillr.com",
            zone_id: "45326438cef725f2b5eb0e816b5504a8",
            worker: TRIAL_WORKER,
        },
        Route {
            address: "privacy+blue-eel@jimhillr.com",
            zone_id: "45326438cef725f2b5eb0e816b5504a8",
            worker: TRIAL_WORKER,
        },
    ]
}

/// Turn Email Routing on for each receiving zone, add each route, and
/// forward [`GATE`] to the account's `member`, at the [`TAG`] address.
pub fn add_all(
    stack: &mut terrars::Stack,
    account_id: &Variable<String>,
    member: &PrimExpr<String>,
) {
    for receiver in receivers() {
        // The Enable endpoint, for the zone apex. Not
        // `cloudflare_email_routing_dns`: its `name` must be a subdomain (the
        // apex failed with 2007, "must be a subdomains of jimhillr.com", on
        // 2026-12-22).
        BuildEmailRoutingSettings {
            tf_id: receiver.tf_name(),
            zone_id: receiver.zone_id.into(),
        }
        .build(stack)
        // Deleting it would bounce every address on the zone at once.
        .set_prevent_destroy(true);
    }
    let mut hosts = Vec::new();
    for host in mail_hosts() {
        let dns = BuildEmailRoutingDns {
            tf_id: host.tf_name(),
            zone_id: host.zone_id.into(),
        }
        .build(stack)
        .set_name(host.host)
        // Never destroy it. Provider 5.30.0's delete call leaves the name
        // out, and that call turns Email Routing off for the whole zone,
        // privacy@jimhillr.com included. It is not in the guard's
        // DELETABLE_TYPES either; retire one with a `removed` block.
        .set_prevent_destroy(true);
        hosts.push((host.host, dns));
    }
    for route in routes() {
        let mut rule = BuildEmailRoutingRule {
            tf_id: route.tf_name(),
            zone_id: route.zone_id.into(),
            matchers: vec![
                BuildEmailRoutingRule_Matchers {
                    type_: "literal".into(),
                }
                .build()
                .set_field("to")
                .set_value(route.address),
            ],
            actions: vec![
                BuildEmailRoutingRule_Actions {
                    type_: "worker".into(),
                }
                .build()
                .set_value(vec![route.worker.into()]),
            ],
        }
        .build(stack)
        .set_name(format!("{} to its Email Worker", route.address))
        .set_enabled(true);
        // A host takes a rule only once it has Email Routing.
        for (host, dns) in &hosts {
            if route.address.ends_with(&format!("@{host}")) {
                rule = rule.depends_on(dns);
            }
        }
    }
    let to = forward_to(stack, member);
    let destination = BuildEmailRoutingAddress {
        tf_id: "gate_owner".into(),
        account_id: account_id.into(),
        email: to.into(),
    }
    .build(stack);
    for receiver in receivers()
        .iter()
        .filter(|r| GATE.ends_with(&format!("@{}", r.zone)))
    {
        BuildEmailRoutingRule {
            tf_id: "jimhillr_gate_at_jimhillr_com".into(),
            zone_id: receiver.zone_id.into(),
            matchers: vec![
                BuildEmailRoutingRule_Matchers {
                    type_: "literal".into(),
                }
                .build()
                .set_field("to")
                .set_value(GATE),
            ],
            actions: vec![
                BuildEmailRoutingRule_Actions {
                    type_: "forward".into(),
                }
                .build()
                .set_value(vec![destination.email().into()]),
            ],
        }
        .build(stack)
        .set_name(format!("{GATE}: confirm the gate's committer address"))
        .set_enabled(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::zones;

    #[test]
    fn each_receiver_is_a_zone_the_stack_owns() {
        let zones = zones::zones();
        for receiver in receivers() {
            assert!(
                zones
                    .iter()
                    .any(|z| z.id == receiver.zone_id && z.name == receiver.zone),
                "{} is not a zone the stack owns",
                receiver.zone
            );
        }
    }

    /// Routing is on for jimhillr.com, and only the gate's address forwards,
    /// to an address that is never written out (Jim, 2026-12-23 and 24).
    #[test]
    fn jimhillr_com_receives_and_forwards_only_the_gates_address() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let settings = &json["resource"]["cloudflare_email_routing_settings"]["jimhillr_com"];
        assert_eq!(settings["zone_id"], "45326438cef725f2b5eb0e816b5504a8");
        assert_eq!(settings["lifecycle"]["prevent_destroy"], true);
        let to = &json["resource"]["cloudflare_email_routing_address"]["gate_owner"]["email"];
        let to = to.as_str().unwrap_or_default();
        assert!(to.starts_with("${sensitive("), "{to}");
        let rules = &json["resource"]["cloudflare_email_routing_rule"];
        let forwards: Vec<_> = rules
            .as_object()
            .into_iter()
            .flat_map(serde_json::Map::values)
            .filter(|r| r["actions"][0]["type"] == "forward")
            .map(|r| r["matchers"][0]["value"].clone())
            .collect();
        assert_eq!(forwards, [GATE]);
        Ok(())
    }

    /// Every forward, now or later, goes to the account member's address with
    /// the `+jimhillr` tag (Jim, 2026-12-24): each destination address is that
    /// one expression, and each forward names a destination made here.
    #[test]
    fn every_forward_goes_to_the_tagged_address() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let made = &json["resource"]["cloudflare_email_routing_address"];
        let made = made.as_object().cloned().unwrap_or_default();
        assert!(!made.is_empty());
        for (name, address) in &made {
            let to = address["email"].as_str().unwrap_or_default();
            assert!(
                to.starts_with("${sensitive(replace(sensitive(["),
                "{name}: {to}"
            );
            assert!(
                to.ends_with(r#", "/([+][^@]*)?@/", "+jimhillr@"))}"#),
                "{name}: {to}"
            );
        }
        let mut targets = Vec::new();
        for kind in ["rule", "catch_all"] {
            let rules = &json["resource"][format!("cloudflare_email_routing_{kind}")];
            for rule in rules.as_object().into_iter().flat_map(|r| r.values()) {
                for action in rule["actions"].as_array().into_iter().flatten() {
                    if action["type"] == "forward" {
                        targets.extend(action["value"].as_array().cloned().unwrap_or_default());
                    }
                }
            }
        }
        let names: Vec<_> = made
            .keys()
            .map(|n| serde_json::json!(format!("${{cloudflare_email_routing_address.{n}.email}}")))
            .collect();
        assert!(!targets.is_empty());
        assert!(targets.iter().all(|t| names.contains(t)), "{targets:?}");
        Ok(())
    }

    /// privacy@ goes to the privacy inbox Email Worker, matched exactly,
    /// and there is no catch-all (design_system decision 0005).
    #[test]
    fn privacy_goes_to_its_email_worker() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let rules = &json["resource"]["cloudflare_email_routing_rule"];
        assert_eq!(rules.as_object().map(serde_json::Map::len), Some(4));
        let rule = &rules["privacy_at_jimhillr_com"];
        assert_eq!(rule["zone_id"], "45326438cef725f2b5eb0e816b5504a8");
        assert_eq!(rule["enabled"], true);
        assert_eq!(rule["matchers"][0]["type"], "literal");
        assert_eq!(rule["matchers"][0]["field"], "to");
        assert_eq!(rule["matchers"][0]["value"], "privacy@jimhillr.com");
        assert_eq!(rule["actions"][0]["type"], "worker");
        assert_eq!(rule["actions"][0]["value"][0], "jhr-sv-p1-22g4tq5b");
        assert!(json["resource"]["cloudflare_email_routing_catch_all"].is_null());
        Ok(())
    }

    /// Blue Eel's host takes mail beside the site, and both addresses on
    /// trial go to the throwaway Worker (standards decision 0055 item 3).
    #[test]
    fn a_products_own_address_goes_to_the_trial_worker() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let dns = &json["resource"]["cloudflare_email_routing_dns"]["blue_eel_jimhillr_com"];
        assert_eq!(dns["name"], "blue-eel.jimhillr.com");
        assert_eq!(dns["lifecycle"]["prevent_destroy"], true);
        let rules = &json["resource"]["cloudflare_email_routing_rule"];
        for (name, address) in [
            (
                "privacy_at_blue_eel_jimhillr_com",
                "privacy@blue-eel.jimhillr.com",
            ),
            (
                "privacy_blue_eel_at_jimhillr_com",
                "privacy+blue-eel@jimhillr.com",
            ),
        ] {
            let rule = &rules[name];
            assert_eq!(rule["matchers"][0]["value"], address);
            assert_eq!(rule["actions"][0]["type"], "worker");
            assert_eq!(rule["actions"][0]["value"][0], TRIAL_WORKER);
        }
        let first = &rules["privacy_at_blue_eel_jimhillr_com"]["depends_on"][0];
        assert_eq!(first, "cloudflare_email_routing_dns.blue_eel_jimhillr_com");
        Ok(())
    }

    /// Deleting a mail host through the provider turns Email Routing off for
    /// the whole zone, so no plan may do it.
    #[test]
    fn no_plan_may_delete_a_mail_host() {
        assert!(!crate::guard::DELETABLE_TYPES.contains(&"cloudflare_email_routing_dns"));
    }
}
