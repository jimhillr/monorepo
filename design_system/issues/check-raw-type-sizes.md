---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Accessible mode makes text bigger by raising the `--ds-text-*` tokens (`tokens/modes.toml`, base 1rem to 1.125rem), not the root font size, so an app that writes `font-size: 1.25rem` never gets bigger text. pane (`pane/web/assets/main.css`) and bear_down (`bear_down/web/src/style.css`) each have 15 raw font sizes and no `--ds-text` token, and the check only looks at colours. Add a rule next to DS-001 that flags a raw `font-size` or `font-family` value in an adopted project's CSS (keep the `ds-allow-raw-colour`-style escape, named for type), with a baseline for today's lines so it can land before pane and bear_down move (their issues: `pane/issues/type-sizes-from-tokens.md`, `bear_down/issues/type-sizes-from-tokens.md`). Report: [libraries pattern-drift](../docs/audits/2026-11-29-libraries-pattern-drift.md).
