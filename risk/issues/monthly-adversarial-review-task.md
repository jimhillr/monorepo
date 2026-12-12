---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

Jim, 2026-12-12: "We should plan to run this deep research once a month and keep high risk findings stored in our bug bounty system." Create the "Monthly adversarial review" scheduled task in the Claude project from the prompt in [monthly-adversarial-review.md](../../standards/docs/scheduled-tasks/monthly-adversarial-review.md), then set that doc to `state: live` with its `trigger` and check it with `chores schedules --live` (SCH-002). Do this only after [the bug bounty system holds internal findings](private-channel-for-unfixed-findings.md), so a run never publishes an unfixed high-risk finding. Also turn the method of the [first review](../../docs/reviews/2026-12-12-adversarial-review/review.md) into an `adversarial-review` skill the prompt can name, and add the cadence to the risk [roadmap](../docs/roadmap.md). Claude credits only: about one thread for half a day a month now, the same at 5x, and one thread per plane at 100x.
