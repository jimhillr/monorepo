---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 2: Rules and catalog"
order: 20
blocked_by: [cued/issues/write-requirements.md]
added: 2026-12-31
---

Build `cued/core`, plain Rust with no network or storage ([MVP plan](../docs/plans/2026-12-mvp.md#how-it-is-built)): titles (show, season, episode, film, film series), a person's watched records, and the Up next rule exactly as [the plan states it](../docs/plans/2026-12-mvp.md#the-up-next-rule). It reads only the person's own watched records. Unit tests cover Jim's two examples (three of five seasons watched gives seasons 4 and 5; two films of a trilogy gives the third), unreleased and special episodes, a film in two series, a finished show, a film in no series, and that the order never changes for the same input. Add a Kani proof ([formal verification](../../standards/docs/formal-verification.md)) that nothing is suggested outside a show or series the person has watched part of. Also here: the partner, invite, suggestion and together-only state machines of [the plan's assumptions](../docs/plans/2026-12-mvp.md#what-i-assumed), as pure functions. Give the project its Rust `mise.toml` tasks, redo [cost.toml](../docs/cost.toml) and [threat.toml](../docs/threat.toml), and move `phase` to `building` in [project.toml](../docs/project.toml), listing gates PH-201 to PH-204 in the PR ([product lifecycle](../../standards/docs/product-lifecycle.md#planned-to-building)).
