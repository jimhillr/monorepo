---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-08 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). The reviewer bot and the gate skip auto-approval on the labels `cost`, `security`, `human-review` and `needs-human` and on red tags under `## Attention` (`BLOCKING_LABELS` and `check_agent_attention` in `reviewer/src/rules.rs`), but the agent token holds `issues: write` and `pull_requests: write`, so the PR's own author can remove a label and rewrite the tags. Have the reviewer and the gate compute cost-changed, security-changed and human-review from the diff themselves, with the code `chores gate`, the Cost summary and the Security summary already use, and treat labels and tags as display only. Test: a PR whose diff changes a cost file is refused whatever its labels and description say. $0.
