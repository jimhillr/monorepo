---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Once Blue Eel's domain experts approve the design system look (the `look` mode, `blue_eel/src/look.rs`, off by default; Jim 2026-12-08), make it the default. They are asked under **Questions** (`default-look` in [expert-questions.toml](../docs/expert-questions.toml)). Not before they say yes: it changes what learners see.

- Use `design_system_dioxus`'s `Stylesheets` and `ThemePicker` in place of the compiled-in design system CSS, so the files are linked. The app is on Dioxus 0.7 since 2026-12-12, which was all that blocked it. This is the sparkhill/blue_eel step of [design system phase 5](../../design_system/issues/design-system-phase-5-link-dist.md).
- Move the classic look's colors in [app.css](../blue_eel/public/assets/app.css) onto `--ds-` tokens, so `look.css` has nothing left to restyle. The pages set no inline styles since 2026-12-27.
- Remove the classic look and the mode.

This now also covers the old to-do on Dioxus 0.7 styles (`webapp-dioxus-0-7-for-design-system`); a comment in `.github/dependabot.yml` still names that file, so take the name out with this change. Report: [libraries pattern-drift](../../design_system/docs/audits/2026-11-29-libraries-pattern-drift.md).

The grown-ups' screens already take their colors from `--ds-` tokens in this look, in light and dark, with a contrast check (`e2e/look.spec.ts`, `e2e/in-the-look.ts`).
