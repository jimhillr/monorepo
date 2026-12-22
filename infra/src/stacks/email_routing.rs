//! Cloudflare Email Routing in the `cloudflare` stack: the public
//! addresses on our zones that forward to Jim.
//!
//! The standard privacy page (design_system decision 0001, open question
//! 3) names privacy@jimhillr.com as the contact, so the address must
//! work before any page shows it
//! (`design_system/issues/standard-privacy-page.md`, step 1). Email
//! Routing only forwards: nothing is stored at Cloudflare, in git or in
//! state but the forwarding rule. It is free on every plan.
//!
//! The destination is the account's member, read at plan time the way
//! `billing_alert.rs` reads it, so no personal address is in git and
//! `sensitive` keeps it out of plan logs. Cloudflare forwards to a
//! destination only once its owner clicks the link Cloudflare mails it,
//! which no token can do: `issues/human/verify-email-routing-destination.md`.
//!
//! Turning routing on makes Cloudflare add and lock its own DNS records on
//! the zone (three `MX` records on the apex, the apex SPF `TXT` record and
//! a DKIM `TXT` record), so `zones.rs` lists none of them, as with
//! `email_sending.rs`.

use crate::tfschema::cloudflare::{
    BuildEmailRoutingAddress, BuildEmailRoutingDns, BuildEmailRoutingRule,
    BuildEmailRoutingRule_Actions, BuildEmailRoutingRule_Matchers,
};
use terrars::{PrimExpr, Variable};

/// A zone that receives mail through Email Routing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receiver {
    /// The zone's name.
    pub zone: &'static str,
    /// The zone's ID.
    pub zone_id: &'static str,
    /// The local parts that forward to the account's member, each with
    /// why it exists. Anything else sent to the zone bounces: there is no
    /// catch-all.
    pub addresses: &'static [(&'static str, &'static str)],
}

impl Receiver {
    /// A name for `OpenTofu` addresses: `jimhillr.com` is `jimhillr_com`.
    fn tf_name(&self) -> String {
        self.zone.replace(['.', '-'], "_")
    }
}

/// Every zone with Email Routing and the addresses it forwards.
pub fn receivers() -> Vec<Receiver> {
    vec![Receiver {
        zone: "jimhillr.com",
        zone_id: "45326438cef725f2b5eb0e816b5504a8",
        addresses: &[(
            "privacy",
            "The contact on every app's privacy page (design_system decision 0001)",
        )],
    }]
}

/// Turn Email Routing on for each receiving zone, add the account's
/// member as its destination, and forward each address there.
pub fn add_all(
    stack: &mut terrars::Stack,
    account_id: &Variable<String>,
    member: &PrimExpr<String>,
) {
    let destination = BuildEmailRoutingAddress {
        tf_id: "account_member".into(),
        account_id: account_id.into(),
        email: member.into(),
    }
    .build(stack)
    // Deleting it would drop its verification, and nothing would forward
    // until Jim clicked a new link (infra decision 0003).
    .set_prevent_destroy(true);
    for receiver in receivers() {
        let zone = receiver.tf_name();
        BuildEmailRoutingDns {
            tf_id: zone.clone(),
            zone_id: receiver.zone_id.into(),
        }
        .build(stack)
        .set_name(receiver.zone)
        // Deleting it would bounce every address on the zone at once.
        .set_prevent_destroy(true);
        for &(local, why) in receiver.addresses {
            BuildEmailRoutingRule {
                tf_id: format!("{zone}_{local}"),
                zone_id: receiver.zone_id.into(),
                matchers: vec![
                    BuildEmailRoutingRule_Matchers {
                        type_: "literal".into(),
                    }
                    .build()
                    .set_field("to")
                    .set_value(format!("{local}@{}", receiver.zone)),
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
            .set_name(format!("{local}: {why}"))
            .set_enabled(true);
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

    /// The address the standard privacy page shows forwards to the
    /// account's member, and no personal address is in the stack.
    #[test]
    fn privacy_forwards_to_the_account_member() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let contact = design_system_contact();
        let rule = &json["resource"]["cloudflare_email_routing_rule"]["jimhillr_com_privacy"];
        assert_eq!(rule["matchers"][0]["type"], "literal");
        assert_eq!(rule["matchers"][0]["field"], "to");
        assert_eq!(rule["matchers"][0]["value"], contact);
        assert_eq!(rule["actions"][0]["type"], "forward");
        assert_eq!(
            rule["actions"][0]["value"][0],
            "${cloudflare_email_routing_address.account_member.email}"
        );
        assert_eq!(rule["enabled"], true);
        let address = &json["resource"]["cloudflare_email_routing_address"]["account_member"];
        let email = address["email"].as_str().unwrap_or_default();
        assert!(email.starts_with("${sensitive("), "{email}");
        assert!(
            email.contains("data.cloudflare_account_members.account.result"),
            "{email}"
        );
        assert_eq!(address["lifecycle"]["prevent_destroy"], true);
        let dns = &json["resource"]["cloudflare_email_routing_dns"]["jimhillr_com"];
        assert_eq!(dns["zone_id"], "45326438cef725f2b5eb0e816b5504a8");
        assert_eq!(dns["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    /// The contact `design_system_privacy` prints, read from its source so
    /// a change there fails here until routing follows it.
    fn design_system_contact() -> &'static str {
        include_str!("../../../design_system/privacy/src/render.rs")
            .lines()
            .find_map(|l| l.trim().strip_prefix("pub const CONTACT: &str = \""))
            .and_then(|l| l.strip_suffix("\";"))
            .unwrap_or_default()
    }

    #[test]
    fn the_privacy_contact_is_routed() {
        let contact = design_system_contact();
        let routed: Vec<String> = receivers()
            .iter()
            .flat_map(|r| r.addresses.iter().map(|(l, _)| format!("{l}@{}", r.zone)))
            .collect();
        assert!(
            routed.iter().any(|a| a == contact),
            "{contact} isn't routed: {routed:?}"
        );
    }
}
