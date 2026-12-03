---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Cahokia's charter is to keep family data private, and the next big step is letting a family enter its own tree (`docs/user/README.md`), but no requirement says what that privacy means. Genealogy data is unusually sensitive: it names living people (often children) with birth years, which are the answers to many identity checks, and relatives never agreed to be in someone else's tree. Before any storage work starts (the feature-flags and tenant-store issues both point Cahokia at D1), add requirements to `docs/requirements.md` and evals to `evals.toml` for: who can see a tree (only people the owner invites, never public by default); living people (anyone born under 100 years ago with no death year) shown only to signed-in members, and their full birth dates never shown or exported; a person can export their tree and delete it and their account, and deletion really removes the rows; where the data lives (tenant-scoped tables, decision 0021) and that nothing personal goes into logs, analytics or session replay. Then add the matching threats to `docs/threat.toml`. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-cahokia-risk.md).
