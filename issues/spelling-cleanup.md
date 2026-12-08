---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Fix the spelling findings in the projects still marked `pending`. The spell check ([standards/docs/spelling.md](../standards/docs/spelling.md), SPL rules; Jim, 2026-12-08: "Spell check all of our apps") landed with 18 projects still having findings, each marked `pending = "issues/spelling-cleanup.md"` in its `docs/spelling.toml` so they warn instead of fail: blueeel, design_system, evals, forge, infra, luggage, pane, royalty, sparkhill and standards (bear_down, bogan, cahokia, controlled_chaos, cookbook, homer, my_lang and psy_ents were fixed in #1306).

For each, run `chores spelling --all <project>`, fix the misspellings and British spellings (American English), add any word used on purpose to its `words` with a reason, and delete its `pending` line in the same PR (SPL-003 warns once a project is clean). One PR per project keeps them from colliding. Shared identifiers (the design system's gray tokens and color names, spelled the British way, CSS classes, stored fields) need a code change that updates every user in one PR; do those last. Delete this file when no `docs/spelling.toml` sets `pending`.
