---
id: HUM-CZJH
added: 2026-12-08
unblocks: knowing why GitHub declined the gate's push of e6499ec3 (#1193), and keeping it from happening again (forge/issues/gate-refused-main-recovery.md)
runbook: standards/docs/runbooks/github-rule-insights-declined-push.md
---

## Requirement

On a desktop browser, open the repository's rule insights and note which `Default` ruleset rule declined `jimhillr-gate`'s push of `e6499ec3` to main at 13:11 UTC on 2026-12-08, and who is on the ruleset's bypass list. Jim, 2026-12-08 13:42 UTC, on mobile: "Can we just fix it for now and setup human issue to investigate later."

## Why it can't be automated

Rule insights, the rule-suites API and the ruleset's bypass list are for repository admins only; the agent and gate tokens get 403. The page doesn't show on mobile.

## Runbook

[Read why GitHub declined a push to main](../../standards/docs/runbooks/github-rule-insights-declined-push.md)
