---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Escape fan notes before writing them into the weekly Markdown summary. `summarize` in `standards/scripts/feedback.sh` writes each note as `- A, tab, game (verdict): <note>` with only newlines removed, so anyone on the internet can put links, images, HTML or @-mentions into a file in jimhillr's public repo (the Worker accepts any origin and only rate-limits per IP). If notes stay in the summary after `fan-notes-public-in-feedback-data.md`, render each one as inline code (or escape Markdown and HTML) and strip `@` so it can't notify anyone; add a case to `standards/tests/feedback.test.sh`. See the [risk audit](../docs/audits/2026-11-29-risk-risk.md), finding 4.
