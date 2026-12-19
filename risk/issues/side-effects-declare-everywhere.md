---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Side-effect guards / Phase 1: our own code declares its effects"
order: 20
added: 2026-12-19
---

Take every project off [standards/effects/baseline.toml](../../standards/effects/baseline.toml) except `chores` (its own issue): for each, delete its line, run `chores effects --sync`, run `mise run ci` in the project and put `#[expect(clippy::disallowed_methods, reason = "...")]` (or `disallowed_types`) on each item clippy names, one PR per few projects. Start with the ones that hold tokens or call out: `forge/merger` (about 68 sites), `pane/cloudflare` (26), `cost`, `risk`, `infra`, `jimhillr/www_worker`, `cookbook/manage_worker`, `sparkhill/blue_eel_manage_worker`, `telemetry`. Done when the baseline holds only `chores`. Layer 1 of the [side-effect guards plan](../docs/plans/2026-12-side-effect-guards.md#layer-1-our-own-code-declares-its-effects-clippy).
