---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Deploy decision 0001 moves push-main deploys, nightly CD, infra plan, apply, drift and mint, and `tofu_state` deploys into the `deploy` domain, and forge decision 0001 makes CI a generated, host-neutral definition. The repo decisions they change still read as GitHub Actions only and are marked plain Accepted: 0001 items 1 and 8 (per-PR previews, Nightly CI and CD), 0007 items 5 and 10 (apply on merge in an Actions concurrency group, drift in `all-free-tier-usage.yml`, which in fact runs in `infra-drift.yml`), 0010 (GitHub environments as the only second-approval gate) and 0011 (Infra Mint as a GitHub workflow). Add one dated "Amended by" line to each, naming the item and the domain decision, and update the Status column of the decisions index. Don't rewrite the records. See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
