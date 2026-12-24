---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 1: crate"
order: 15
added: 2026-12-24
---

Move the words of the remaining shared components into `design_system/i18n/locales/en-US/`, the way the footer, theme picker, consent banner and privacy page already are ([docs/i18n.md](../docs/i18n.md#using-it-in-an-app)): `AccountButton`, `SchemeToggle`, `PersonaBanner`, `SupportNote`, the runway bar's button and its levels and explainer in `design_system_health` (which has no dependencies, so its words need a way to stay that way or move to the component). Then lower `strings` in [docs/i18n.toml](../docs/i18n.toml) (`chores i18n strings --write`). The rendered `en-US` text must not change. Bear Down shows most of them, so its [pilot](../../bear_down/issues/i18n-pilot-strings-in-fluent.md) isn't complete in another language until this is done.
