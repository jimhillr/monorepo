---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 6: public dependencies cleared"
order: 63
added: 2026-12-23
---

Serve `/.well-known/security.txt` (RFC 9116) on every origin we run, so security reports have a home we own once GitHub's private vulnerability reporting goes away with a private repository ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md), "What depends on the repository being public"). One source file in `risk/` (contact on our own domain, an `Expires` within a year, `Policy` pointing at a page we serve, not GitHub) copied into each site's static output at build time, so the text can't drift between sites. Add a check (`chores` or the live threat check) that every origin in the public-surfaces inventory answers it with a current `Expires`, and a reminder before it expires. Coordinate with [bounty-program-phases-not-built](bounty-program-phases-not-built.md), which owns the policy page. Done when every live origin serves it and the check is green.
