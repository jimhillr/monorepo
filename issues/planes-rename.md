---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-28
---

Rename "tiers" to planes and add kinds (Jim, 2026-11-28; `standards/docs/planes.md`, glossary entries **Plane** and **Kind**).

- Decision 0019: `software-development-platform` -> `dev`, `technical-platform` -> `shared`, `product` -> `product`, and the tier-named change roles (`dev-plane-reviewer`, `shared-plane-reviewer`, `product-reviewer`). Add a dated note rather than rewriting Jim's quotes.
- `docs/project.toml` (decision 0022): `plane` replaces `tier`, plus a new `kind` field (`app`, `service`, `library`, `tooling`). Set both for every project.
- `chores/src/tiers.rs` and `next-task --working`: read `plane`; the product share compares the product plane with the dev and shared planes, named.
- `standards/reviewers.toml`, `chores gate`, `pull-requests.md`, AGENTS.md ("Product share"), the `start-a-new-task` skill and pane's review pages.
- Rename "tier" for token power in decision 0010, the secrets plan and the deploy `credential-tier` issue to "credential level".

Done when `git grep -iwE 'tiers?'` finds only free tiers, credential-level history and quotes of Jim.
