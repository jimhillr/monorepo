---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 2: Nightly reuse"
order: 20
added: 2026-12-14
---

Let Nightly CD reuse the last release's odds when nothing they depend on changed ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-static.md) point 1). Needs [odds-inputs-key](odds-inputs-key.md). Today Nightly CD rebuilds Bear Down's data every night (about 6 minutes on 4 cores with the archive reused, 14 without). Run `bear_down stale` first, as the game-day workflow does, and when it says `rebuild=false` restore the release cache (`RELEASE_CACHE` in [cloudflare/mise.toml](../cloudflare/mise.toml)) and deploy it unchanged, so the nightly still proves the deploy path and its secrets (decision 0009) without simulating. A deploy from Push Main whose change doesn't move the key (the web crate, docs) does the same. Measure a nightly run before and after in the PR.
