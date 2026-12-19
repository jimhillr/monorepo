---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

The user guide's Getting help section, which Bear Down serves to fans at `/help`, shows garbage (bytes `c3 a2 c2 80 c2 a6`) after "Loading this week's games" instead of "Loading this week's games…": the ellipsis was saved double-encoded in [#1676](https://github.com/jimhillr/monorepo/pull/1676) (2026-12-16). Fix the character in [docs/user/README.md](../docs/user/README.md), and add a test in `cli/src/help.rs` that fails when the guide holds a mojibake sequence (`â` followed by a C1 control or `Ã`), so the next bad paste can't reach `/help`. Found by [the user-docs audit](../docs/audits/2026-12-19-bear_down-user-docs.md).
