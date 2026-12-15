---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-15
---

Open question: how do we tell, before listing it, that an article can be read in full for free? Jim, 2026-12-15: "I have no idea how we would implement this idea." Research and write it up as a decision in `docs/decisions/` (with `## Cost at scale` and `## Downsides`) for Jim to approve.

Options to weigh, using only what each publisher offers openly (see [check-source-terms](check-source-terms.md)):

- **Publisher markup.** Many paywalled sites mark articles with schema.org `isAccessibleForFree` (Google asks for it on paywalled content). Reading it from the article page may be the cleanest signal, if fetching the page is allowed.
- **Source-level lists.** Only list outlets that never paywall (public broadcasters, nonprofit newsrooms, open-licensed news), so no per-article check is needed.
- **Reader reports.** A one-tap "this was paywalled" flag that drops a link or a source.
- **Hard cases.** Metered paywalls (free until the Nth article), registration walls, region-only free access, and outlets that change model.

Never fetch pages a site's `robots.txt` or terms forbid, and never get around, hide or strip a paywall.
