---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 40
added: 2026-12-20
---

Pin `chores` and the `jimhillr-ci` image only when two builders agree ([decision 0017](../docs/decisions/0017-the-gate-starts-the-run-it-trusts.md), later item 1). Make both builds reproducible (fixed toolchain, remapped paths, `SOURCE_DATE_EPOCH`), have `chores tools pin` (forge decision 0006) compare the digest built on GitHub with the one built on GitLab, and refuse to open the pin change on a mismatch. Start by measuring whether today's two builds already match. Done when a pin change names both builders and one digest.
