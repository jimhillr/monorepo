---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 2: the personal site"
order: 20
added: 2026-12-12
---

Move `me` (Jim's personal site) onto edge flags the same way as phase 1 did for the jimhillr site ([decision 0018 amendment](../docs/decisions/0018-feature-flags.md#amendment-edge-flags-for-unreleased-features-on-our-sites-jim-2026-12-12)): a Rust Worker with static assets using the shared crate, KV namespace `jimhillr-me-flags`, a `/preview` Access application in infra, the sponsor parts marked `data-flag="sponsor"` instead of the build-time `Features` switch in me/src/lib.rs, and the Pages project retired with Jim's approval. Needs phase 1 first.
