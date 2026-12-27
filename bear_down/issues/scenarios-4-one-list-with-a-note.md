---
kind: todo
priority: priority
tags: [agent-generated]
epic: Rooting by scenarios
order: 40
added: 2026-12-26
blocked_by: [bear_down/issues/provable-4-the-list-on-picks.md]
---

Point 3 of [decision 0025](../docs/decisions/0025-a-scenario-for-every-magic-number.md) (Jim, 2026-12-26: one list, no tab for each scenario). Take the **Rank games by** buttons off Picks and the choice out of Schedule (`web/src/ranking.rs`, `web/src/main.rs`, `web/src/week_ahead.rs`, the prerender). Take off the small line on a split game that names the scenario on the other side: with one goal nothing disagrees ([decision 0027](../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md)). Remove NFC North mode entirely, with no note in its place (Jim, 2026-12-26): the `nfc_north` goal and swing and `nfc_north_divisional` in the guide file and [rooting-json.md](../docs/rooting-json.md), mark decision 0007 superseded by 0025 in the decisions README, and retire BEAR-009 with its evals. Removing it from `bear_down/core` makes a new odds computation, so land that part outside game hours. Stop writing `bear_down.ranking` and remove it when found; stop sending which ranking was opened, and update [privacy.toml](../docs/privacy.toml), BEAR-012 in [requirements.md](../docs/requirements.md) with their evals, and "How to change what the games are ranked by" in the [user guide](../docs/user/rooting-guide.md). Say in the pull request what the A/B measurement counts now. Screenshots at phone and desktop sizes.
