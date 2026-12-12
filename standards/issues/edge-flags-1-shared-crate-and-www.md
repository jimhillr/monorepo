---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Edge flags / Phase 1: shared crate and the jimhillr site"
order: 10
added: 2026-12-12
---

Build edge flags as [decision 0018's amendment of 2026-12-12](../docs/decisions/0018-feature-flags.md#amendment-edge-flags-for-unreleased-features-on-our-sites-jim-2026-12-12) says, starting with the jimhillr site (jimhillr/www). (1) A shared crate (for example `edge_flags`) that reads a site's flag states (off, preview, on) from Workers KV behind a small trait, caches them in memory for 60 seconds, verifies the Cloudflare Access `CF_Authorization` cookie (move pane/cloudflare/src/access.rs into it and have pane use it), and removes `data-flag` elements with lol_html; fail closed to code defaults. (2) jimhillr/www becomes a Rust Worker with static assets (`run_worker_first` for HTML only), its KV namespace `jimhillr-www-flags` and its `/preview` Access application in infra (account-member policy, like pane), on its jimhillr.com host; retire the Pages project in standards/resources.toml with Jim's approval. (3) The prerender always renders the sponsor parts with `data-flag="sponsor"`, replacing the build-time `Features` switch. Done: a visitor without Access sees no sponsor buttons, Jim signed in at /preview sees them with the flag on preview, and tests cover off, preview, on and a KV failure.
