---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 6: public dependencies cleared"
order: 60
added: 2026-12-06
---

Fix everything that needs the repository public ([plan](../docs/plans/2026-12-private-github.md), table 'What depends on the repository being public'). Pane's anonymous GitHub API reads (pane/model/src/queue.rs, approvals.rs, acks.rs) move behind an authenticated route on forge/merger; pane/web/src/markdown.rs stops linking to github.com; controlled_chaos/evals.toml downloads point at R2; a security contact on our own origins (SECURITY.md, security.txt) replaces private vulnerability reporting; verify Dependabot on a private repo; add a chores check that fails on an anonymous GitHub read or github.com link in deployed code. Done when that check passes on main.
