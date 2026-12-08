---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 1: crate"
order: 10
added: 2026-12-08
---

Add the `design_system_i18n` crate in `design_system/i18n/`: load Fluent bundles (`fluent-bundle`), fall back along the locale chain to `en-US`, give Dioxus a `use_i18n()` hook and a `tr!(id, args)` macro and `dioxus-ssr` builds a plain function, and generate one Rust constant per `en-US` message id with its argument names in a build script so a wrong id or missing argument fails to compile. Move the strings of `SiteFooter`, `ThemePicker`, the consent banner and the privacy page into `design_system/i18n/locales/en-US/`. Measure the added WebAssembly size against the WEB-3xx budgets and record it in the decision. It must build with every Dioxus version we pin (cahokia's included). [Decision 0002](../docs/decisions/0002-internationalization.md) points 1 to 3.
