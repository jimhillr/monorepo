//! Cloudflare's own billing alert, in the `cloudflare` stack.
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

use crate::tfschema::cloudflare::{
    BuildDataAccountMembers, BuildNotificationPolicy, BuildNotificationPolicy_Filters,
    BuildNotificationPolicy_Mechanisms, BuildNotificationPolicy_Mechanisms_Email,
};
use terrars::{Referable, Variable};

/// Usage charges in US dollars a billing period at which Cloudflare
/// emails the alert. It matches `alert_usd` in
/// `cost/budgets/cloudflare.toml`, which a test checks.
pub const ALERT_USD: u32 = 5;

/// The policy that emails the account's first member when the period's
/// usage charges reach [`ALERT_USD`].
pub fn add(stack: &mut terrars::Stack, account_id: &Variable<String>) {
    let members = BuildDataAccountMembers {
        tf_id: "account".into(),
    }
    .build(stack)
    .set_account_id(account_id);
    // The first accepted member: the account has one, Jim. A second
    // member doesn't change who gets it.
    let to = stack.expr(format!(
        "sensitive([for m in {}.result : m.email if m.status == \"accepted\"][0])",
        members.extract_ref()
    ));
    BuildNotificationPolicy {
        tf_id: "billing_budget".into(),
        account_id: account_id.into(),
        alert_type: "billing_budget_alert".into(),
        name: format!("jimhillr: Cloudflare usage charges reached ${ALERT_USD}").into(),
        mechanisms: BuildNotificationPolicy_Mechanisms {}
            .build()
            .set_email(vec![
                BuildNotificationPolicy_Mechanisms_Email {}
                    .build()
                    .set_id(to),
            ]),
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
        let text = json.to_string();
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
        assert!(!text.contains('@'), "an email address in the stack");
        Ok(())
    }
}
