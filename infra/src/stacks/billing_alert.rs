//! Cloudflare's own billing alerts, in the `cloudflare` stack: one on the
//! whole bill and one on each R2 usage that bills past its free allowance.
//!
//! Jim, 2026-12-15: "Lets set our budget to $10 and if it ever goes behind
//! $5 we get an alert." The budget is `cost/budgets/cloudflare.toml`; the
//! daily Billing check reads the bill and goes yellow at its `alert_usd`.
//! This policy is the faster path: Cloudflare emails as soon as the
//! period's usage charges reach the line, without waiting for the check.
//!
//! The alert goes to the account's members, read from the account at plan
//! time, so no personal email address is in git, and `sensitive` keeps it
//! out of plan logs (the same way `cloudflare_account_member` keeps Access
//! policies free of addresses).
//!
//! The R2 usage alerts replace the dashboard step of the "Turn on R2"
//! runbook (Jim, 2026-12-19: "Can we do that through IaC instead?"). Each
//! mails at a tenth of R2's free allowance, so we hear long before
//! anything bills. Cloudflare doesn't document the `product` values; only
//! the ones known to be accepted are here (see [`R2_USAGE_ALERTS`]).

use crate::tfschema::cloudflare::{
    BuildDataAccountMembers, BuildNotificationPolicy, BuildNotificationPolicy_Filters,
    BuildNotificationPolicy_Mechanisms, BuildNotificationPolicy_Mechanisms_Email,
    NotificationPolicy_Mechanisms,
};
use terrars::{PrimExpr, Referable, Variable};

/// Usage charges in US dollars a billing period at which Cloudflare
/// emails the alert. It matches `alert_usd` in
/// `cost/budgets/cloudflare.toml`, which a test checks.
pub const ALERT_USD: u32 = 5;

/// R2 usage alerts: `(tf_id, product, limit, what)`. `limit` counts the
/// product's own unit in a billing period, a tenth of R2's free allowance
/// (`standards/docs/free-tiers.md`). Cloudflare's API reference lists no
/// `product` values (cloudflare-docs issue 35095), so a product is added
/// only once it is known to be accepted: an unknown one fails the apply.
/// R2 storage waits for its value (`infra/issues/r2-storage-usage-alert.md`);
/// until then the $5 alert above and the Billing check's daily
/// `r2_storage_bytes` budget cover it.
pub const R2_USAGE_ALERTS: &[(&str, &str, u32, &str)] = &[(
    "r2_class_a",
    "r2_class_a_operations",
    100_000,
    "R2 Class A operations (writes and lists), a tenth of the free 1,000,000 a month",
)];

/// The policies that email the account's first member: when the period's
/// usage charges reach [`ALERT_USD`], and when an R2 usage reaches its
/// line in [`R2_USAGE_ALERTS`]. Returns that member's address, as a
/// `sensitive` expression, for `email_routing.rs`.
pub fn add(stack: &mut terrars::Stack, account_id: &Variable<String>) -> PrimExpr<String> {
    let members = BuildDataAccountMembers {
        tf_id: "account".into(),
    }
    .build(stack)
    .set_account_id(account_id);
    // The first accepted member: the account has one, Jim. A second
    // member doesn't change who gets it.
    let to: PrimExpr<String> = stack.expr(format!(
        "sensitive([for m in {}.result : m.email if m.status == \"accepted\"][0])",
        members.extract_ref()
    ));
    for &(tf_id, product, limit, what) in R2_USAGE_ALERTS {
        BuildNotificationPolicy {
            tf_id: tf_id.into(),
            account_id: account_id.into(),
            alert_type: "billing_usage_alert".into(),
            name: format!("jimhillr: {what}").into(),
            mechanisms: email(&to),
        }
        .build(stack)
        .set_description(
            "Jim, 2026-12-19: the R2 usage notification, made by IaC instead of by hand",
        )
        .set_enabled(true)
        .set_filters(
            BuildNotificationPolicy_Filters {}
                .build()
                .set_product(vec![product.into()])
                .set_limit(vec![limit.to_string().into()]),
        );
    }
    BuildNotificationPolicy {
        tf_id: "billing_budget".into(),
        account_id: account_id.into(),
        alert_type: "billing_budget_alert".into(),
        name: format!("jimhillr: Cloudflare usage charges reached ${ALERT_USD}").into(),
        mechanisms: email(&to),
    }
    .build(stack)
    .set_description(
        "Jim, 2026-12-15: budget $10 a month, alert past $5 (cost/budgets/cloudflare.toml)",
    )
    .set_enabled(true)
    .set_filters(
        BuildNotificationPolicy_Filters {}
            .build()
            .set_total_spend_dollars(vec![ALERT_USD.to_string().into()]),
    );
    to
}

/// Mail one address.
fn email(to: &PrimExpr<String>) -> NotificationPolicy_Mechanisms {
    BuildNotificationPolicy_Mechanisms {}
        .build()
        .set_email(vec![
            BuildNotificationPolicy_Mechanisms_Email {}
                .build()
                .set_id(to),
        ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_line_matches_the_budget_file() {
        let budget = include_str!("../../../cost/budgets/cloudflare.toml");
        let line = budget
            .lines()
            .find_map(|l| l.strip_prefix("alert_usd = "))
            .map(str::trim);
        assert_eq!(line, Some(ALERT_USD.to_string().as_str()));
    }

    #[test]
    fn alert_mails_a_member_and_no_address_is_in_code() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        // Our own public addresses (the Email Routing rules) are the only
        // ones allowed: never a person's.
        let text = crate::stacks::email_routing::routes()
            .iter()
            .fold(json.to_string(), |t, r| t.replace(r.address, ""));
        let policy = &json["resource"]["cloudflare_notification_policy"]["billing_budget"];
        assert_eq!(policy["alert_type"], "billing_budget_alert");
        assert_eq!(policy["filters"]["total_spend_dollars"][0], "5");
        let to = policy["mechanisms"]["email"][0]["id"]
            .as_str()
            .unwrap_or_default();
        assert!(
            to.contains("data.cloudflare_account_members.account.result"),
            "{to}"
        );
        assert!(to.starts_with("${sensitive("), "{to}");
        // Our own routed addresses (email_routing.rs) are public; no other
        // address may be in the stack.
        let text = text.replace("@jimhillr.com", "");
        // Nor is the pattern that tags the member's address for a forward.
        let text = text.replace("/([+][^@]*)?@/", "");
        let text = text.replace("+jimhillr@", "");
        assert!(!text.contains('@'), "an email address in the stack");
        Ok(())
    }

    /// Each R2 usage alert mails the same member at a tenth of R2's free
    /// allowance.
    #[test]
    fn r2_usage_alerts_mail_a_member_at_a_tenth_of_free() -> anyhow::Result<()> {
        let json = crate::stacks::cloudflare::synth(&[], &[])?.json;
        let budget = &json["resource"]["cloudflare_notification_policy"]["billing_budget"];
        for &(tf_id, product, limit, _) in R2_USAGE_ALERTS {
            let policy = &json["resource"]["cloudflare_notification_policy"][tf_id];
            assert_eq!(policy["alert_type"], "billing_usage_alert", "{tf_id}");
            assert_eq!(policy["filters"]["product"][0], product, "{tf_id}");
            assert_eq!(policy["filters"]["limit"][0], limit.to_string(), "{tf_id}");
            assert_eq!(policy["mechanisms"], budget["mechanisms"], "{tf_id}");
        }
        let class_a = R2_USAGE_ALERTS
            .iter()
            .find(|a| a.1 == "r2_class_a_operations")
            .map(|a| a.2);
        assert_eq!(class_a, Some(1_000_000 / 10));
        Ok(())
    }
}
