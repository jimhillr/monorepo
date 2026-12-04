---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-03
---

Team accent variants for app themes. bear_down's redesign
([plan](../../bear_down/README.md), stadium theme added with this issue)
wants one accent per NFL team (32), switched with `data-variant="<team>"` on
`<html>` and a `?team=` query parameter, without 32 separate app themes. Add
an optional `[variants.<id>]` table to `ThemeFile` (`design_system/model/src/spec.rs`)
that may set only `label`, `primitives` and the accent family colours
(`accent`, `accent-hover`, `accent-soft`, `on-accent`, `focus`, `link`, `hero`,
`on-hero`) per scheme and accessible scheme, with `#[serde(deny_unknown_fields)]`.
`resolve_all` resolves every variant as its own set of combos, `check` runs the
same `pairs.toml` rules on each (AA standard, AAA accessible), `report` adds a
table per variant to `docs/contrast.md`, and `css::app_css` writes
`[data-theme="<app>"][data-variant="<id>"]` blocks. Accept: a variant that
fails any pair fails `design_system_cli check`; a variant that tries to set a
non-accent token is a validation error; the four teams in the redesign
preview (CHI, GB, DET, PHI) pass in every combination.
