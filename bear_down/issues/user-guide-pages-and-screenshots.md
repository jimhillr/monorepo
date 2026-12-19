---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

The guide is one 457-line page with 16 sections and no screenshots or contents, and Bear Down serves it whole at `/help`, so a fan on a phone scrolls past the watch guide and stats to find Getting help. Split it into pages in `docs/user/` (rooting guide, watching, standings/injuries/stats, privacy, getting help) linked from the README, teach `cli/src/help.rs` to serve them with a contents list, and add phone screenshots of the rooting list, a lean pick and the watch guide ([style](../../standards/docs/documentation.md#user-docs): "screenshots where they help"; `chores screenshots`). Keep the `#privacy` and `#getting-help` anchors the footer links to. Found by [the user-docs audit](../docs/audits/2026-12-19-bear_down-user-docs.md).
