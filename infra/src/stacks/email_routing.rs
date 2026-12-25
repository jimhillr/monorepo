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
//! Nothing forwards. jimhillr-gate@jimhillr.com did for a day, while each
//! forge confirmed it as the committer address of the gate's signed commits
//! (forge decision 0022). A forward we ever need goes to the Cloudflare
//! account member's address with the `+jimhillr` tag (Jim, 2026-12-24), read
//! at plan time and `sensitive`; the test below holds it to that.
//!
//! Turning routing on makes Cloudflare add and lock its own DNS records on
//! the zone (three `MX` records on the apex, the apex SPF `TXT` record and
//! a DKIM `TXT` record), so `zones.rs` lists none of them, as with
//! `email_sending.rs`. Email Routing is free on every plan.

use crate::tfschema::cloudflare::{
    BuildEmailRoutingDns, BuildEmailRoutingRule, BuildEmailRoutingRule_Actions,
    BuildEmailRoutingRule_Matchers, BuildEmailRoutingSettings,
};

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
        // Left from a trial that chose the plus form (standards decision
        // 0055 item 3). It has no rule, so its mail bounces. It stays
        // because deleting it isn't safe (see `add_all`).
        host: "blue-eel.jimhillr.com",
        zone_id: "45326438cef725f2b5eb0e816b5504a8",
    }]
}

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
    vec![Route {
        // design_system/privacy_inbox (design_system decision 0005), record
        // design_system/docs/resources/jhr-sv-p1-22g4tq5b.toml.
        address: "privacy@jimhillr.com",
        zone_id: "45326438cef725f2b5eb0e816b5504a8",
        worker: "jhr-sv-p1-22g4tq5b",
    }]
}

/// Turn Email Routing on for each receiving zone, and add each route.
pub fn add_all(stack: &mut terrars::Stack) {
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

    /// Routing is on for jimhillr.com, and nothing forwards anywhere: no
    /// destination address and no forward rule (Jim, 2026-12-23).
    #[test]
    fn jimhillr_com_receives_and_forwards_nowhere() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let settings = &json["resource"]["cloudflare_email_routing_settings"]["jimhillr_com"];
        assert_eq!(settings["zone_id"], "45326438cef725f2b5eb0e816b5504a8");
        assert_eq!(settings["lifecycle"]["prevent_destroy"], true);
        assert!(json["resource"]["cloudflare_email_routing_address"].is_null());
        let text = json.to_string();
        assert!(!text.contains("\"forward\""), "a forward rule in the stack");
        Ok(())
    }

    /// There is none now. Any later forward goes to the account member's address with
    /// the `+jimhillr` tag (Jim, 2026-12-24): each destination address is that
    /// one expression, and each forward names a destination made here.
    #[test]
    fn every_forward_goes_to_the_tagged_address() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let made = &json["resource"]["cloudflare_email_routing_address"];
        let made = made.as_object().cloned().unwrap_or_default();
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
        assert!(targets.iter().all(|t| names.contains(t)), "{targets:?}");
        Ok(())
    }

    /// privacy@ goes to the privacy inbox Email Worker, matched exactly,
    /// and there is no catch-all (design_system decision 0005).
    #[test]
    fn privacy_goes_to_its_email_worker() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let rules = &json["resource"]["cloudflare_email_routing_rule"];
        assert_eq!(rules.as_object().map(serde_json::Map::len), Some(1));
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

    /// Blue Eel's host is only kept: no rule sends its mail anywhere
    /// (standards decision 0055 item 3).
    #[test]
    fn a_kept_mail_host_has_no_rule() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let dns = &json["resource"]["cloudflare_email_routing_dns"]["blue_eel_jimhillr_com"];
        assert_eq!(dns["name"], "blue-eel.jimhillr.com");
        assert_eq!(dns["lifecycle"]["prevent_destroy"], true);
        assert!(!routes().iter().any(|r| r.address.contains("blue-eel")));
        Ok(())
    }

    /// Deleting a mail host through the provider turns Email Routing off for
    /// the whole zone, so no plan may do it.
    #[test]
    fn no_plan_may_delete_a_mail_host() {
        assert!(!crate::guard::DELETABLE_TYPES.contains(&"cloudflare_email_routing_dns"));
    }
}
