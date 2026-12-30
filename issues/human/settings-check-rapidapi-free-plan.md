---
id: HUM-D7R1
added: 2026-12-29
unblocks: "an up-to-date check of rapidapi-free-plan in standards/settings.toml"
runbook: standards/docs/runbooks/settings-check.md
---

## Requirement

Check rapidapi-free-plan: The Zillow API subscription is on the free plan, with no payment method and no paid plan. Tell an agent the plan's monthly request quota and whether it stops or bills past it, so it goes into standards/radar/limits.toml (free) and homer's lookup cap (RapidAPI: rapidapi.com > My Apps > Billing). Reply ok or what is wrong. (Periodic, every 30d. Never checked. Covers HOME-004.)

## Why it can't be automated

This setting is made by hand in RapidAPI (rapidapi.com > My Apps > Billing), and no file in the repo or API an agent can reach holds it, so only a person can look at it.

## Runbook

[Answer a settings check](../../standards/docs/runbooks/settings-check.md)
