---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
blocked_by: [issues/human/open-apple-developer-account.md]
---

Offer the Mac and Android builds to players again once a player's device can check they came from us (AR-06 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md)). On 2027-01-01 the [player guide](../docs/user/README.md) stopped linking them and stopped telling players to click Open Anyway or allow unknown apps; it sends everyone to the browser. The [README](../README.md) still links both for our own playtests (CHAOS-008).

- **Mac:** notarize the build, in a job that runs no dependency's build code ([deploy issue](../../deploy/issues/deploy-token-reaches-project-build-code.md)). It needs the Apple Developer account Blue Eel is waiting for ($99 a year, [human task](../../issues/human/open-apple-developer-account.md)), so it adds no cost of its own once Jim opens that.
- **Android:** the APK is signed with our release key, but a player can't tell that from the file. Give it to players through a store, or leave it out; ask Jim, with each option's cost.

Then put the links back in the guide, and take "Open Anyway" and "unknown apps" out of the [playtest runbook](../../standards/docs/runbooks/playtest-controlled-chaos.md).
