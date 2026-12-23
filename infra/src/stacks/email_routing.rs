//! Cloudflare Email Routing in the `cloudflare` stack: the zones that
//! receive mail.
//!
//! The standard privacy page (design_system decision 0001, open question
//! 3) names privacy@jimhillr.com as the contact, so the address must work
//! before any page shows it (`design_system/issues/standard-privacy-page.md`).
//! Jim, 2026-12-23: no forwarding to a personal inbox ("I don't really want
//! things going to my personal email since I would mostly ignore it in
//! that context. I think logging it to a long term storage and surfacing
//! it in pane as a human task is the way to go."). So routing is on, but
//! no address has a rule yet: privacy@ gets a rule that hands each message
//! to an Email Worker (`design_system/issues/privacy-inbox-worker.md`).
//! Until then every address on the zone bounces (no catch-all), and the
//! unverified forwarding destination #1918 made is deleted.
//!
//! Turning routing on makes Cloudflare add and lock its own DNS records on
//! the zone (three `MX` records on the apex, the apex SPF `TXT` record and
//! a DKIM `TXT` record), so `zones.rs` lists none of them, as with
//! `email_sending.rs`. Email Routing is free on every plan.

use crate::tfschema::cloudflare::BuildEmailRoutingSettings;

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

/// Turn Email Routing on for each receiving zone.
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
}
