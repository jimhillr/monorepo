---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 2: checks"
order: 20
added: 2026-12-08
---

Add `chores i18n` with one module per subcommand: `check` (Fluent files parse, other locales use only the English message's arguments, each locale has the plural categories its language needs, shipped locales have no unreviewed message or page that may not fall back, review files name only existing messages), `status` (per app and locale: reviewed, draft, stale, missing), `pseudo` (generate the never-shipped `en-XA` long-accented and `ar-XB` mirrored RTL locales) and `strings` (count text literals left in `rsx!` and `index.html` per project and ratchet them down from `docs/i18n.toml`, like the quality ratchet). Run `check` and `strings` in the shared CI task for projects with a `locales/` folder. [design_system decision 0002](../../design_system/docs/decisions/0002-internationalization.md) points 9, 10 and 12.
