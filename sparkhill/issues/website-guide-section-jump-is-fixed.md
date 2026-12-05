---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The website guide's Getting help (`docs/user/website.md`) still says a section link sometimes opens the top of the page and that "it is being fixed". PR #955 fixed it (`scroll_to_url_section` in `website/src/templates/index.rs`) and the e2e test "a section link still lands on its section when the app replaces the page" checks it. Drop the caveat, keeping only the reload tip if it still helps. Found by the [docs-truth audit](../docs/audits/2026-11-29-docs-docs-truth.md).
