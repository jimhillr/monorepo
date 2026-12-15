//! Cloudflare Email Sending in the `cloudflare` stack: the domains that
//! may send mail through Cloudflare Email Service.
//!
//! Jim, 2026-12-15, picked Cloudflare Email Service as Auth0's email
//! sender, because Gmail flagged the verification email from Auth0's
//! built-in test sender as suspicious. Auth0 reaches it over SMTP
//! (`smtp.mx.cloudflare.net:465`) with an API token that Infra Mint makes
//! and writes straight into Auth0 (the `auth0-email-smtp` credential in
//! `docs/secrets.toml`), so no secret is in git or state.
//!
//! Onboarding a domain makes Cloudflare add and lock its own DNS records
//! (the SPF and DKIM `TXT` records, the bounce `MX` records on
//! `cf-bounce.<domain>` and a `_dmarc` `TXT` record), so `zones.rs` lists
//! none of them: Cloudflare keeps them right and refuses edits by hand.
//! Sending to any address needs Workers Paid on the account (on Workers
//! Free Cloudflare sends only to verified addresses), which only Jim can
//! turn on: `issues/human/turn-on-workers-paid.md`.

use crate::tfschema::cloudflare::BuildEmailSendingSubdomain;

/// A domain that sends mail through Cloudflare Email Service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sender {
    /// The domain mail is sent from: the zone apex or a name inside it.
    pub domain: &'static str,
    /// The ID of the zone that holds it.
    pub zone_id: &'static str,
}

/// Every sending domain. Sign-in email (verification links, password
/// resets) goes from `jimhillr.com`, the name people see on the sign-in
/// page at `account.jimhillr.com`.
pub fn senders() -> Vec<Sender> {
    vec![Sender {
        domain: "jimhillr.com",
        zone_id: "45326438cef725f2b5eb0e816b5504a8",
    }]
}

/// Onboard each sending domain.
pub fn add_all(stack: &mut terrars::Stack) {
    for sender in senders() {
        BuildEmailSendingSubdomain {
            tf_id: sender.domain.replace('.', "_"),
            name: sender.domain.into(),
            zone_id: sender.zone_id.into(),
        }
        .build(stack)
        // Deleting it would stop every sign-in email at once (infra
        // decision 0003: IaC never deletes what causes downtime).
        .set_prevent_destroy(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::zones;

    #[test]
    fn each_sender_is_in_a_zone_the_stack_owns() {
        let zones = zones::zones();
        for sender in senders() {
            let zone = zones.iter().find(|z| z.id == sender.zone_id);
            let Some(zone) = zone else {
                panic!("{} is in no zone the stack owns", sender.domain);
            };
            assert!(
                sender.domain == zone.name || sender.domain.ends_with(&format!(".{}", zone.name)),
                "{} is not inside {}",
                sender.domain,
                zone.name
            );
        }
    }

    #[test]
    fn jimhillr_com_is_onboarded_and_never_deleted() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let sub = &json["resource"]["cloudflare_email_sending_subdomain"]["jimhillr_com"];
        assert_eq!(sub["name"], "jimhillr.com");
        assert_eq!(sub["zone_id"], "45326438cef725f2b5eb0e816b5504a8");
        assert_eq!(sub["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }
}
