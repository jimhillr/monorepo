---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 6: translation workflow"
order: 60
added: 2026-12-08
---

Build the translation workflow: per-Fluent-file review files (`<file>.review.toml`: source hash, `draft` or `reviewed`, reviewer handle, date), a `translate` agent skill that drafts stale messages with the app's `locales/glossary.toml`, the `en-US` message's comment and a screenshot of where it shows, `chores i18n export` and `import` for a reviewer's sheet, the per-user reviewer feature flag that shows drafts in context (repo decision 0018), and `en-US` fallback for unreviewed messages in shipped locales. Long-form pages (`docs/user/<locale>/`) carry the source hash in front matter. Translated legal pages say the `en-US` version governs. [Decision 0002](../docs/decisions/0002-internationalization.md) points 10 and 11.
