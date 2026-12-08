---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 8: per-language spell check"
order: 80
added: 2026-12-08
---

Add `chores i18n spell`: spell-check each non-English locale's Fluent files and translated Markdown with `spellbook` (a pure-Rust Hunspell reader) and that language's Hunspell dictionary, fetched at a pinned commit with its license recorded, skipping glossary terms. The US-English typos check excludes these folders, so this is their only spell check besides the native reviewer. [design_system decision 0002](../../design_system/docs/decisions/0002-internationalization.md) point 13.
