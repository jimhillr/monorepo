---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

The [user guide](../docs/user/README.md) says the arrow keys turn the book's pages, but they do nothing for most readers: at 1280 px, open `/book` and press the right arrow and it stays on page 1; press **Next ›**, then the right arrow, and it stays on page 2. The key handler is on `.book-viewer` (`web/src/components/book.rs`), which hears keys only while focus is inside it. Nothing focuses it on opening, and following a link in the book leaves focus on the page body. `book.spec.ts` misses this because it presses the key on `.book-viewer` itself, which focuses it first. Focus the viewer when the book opens and after each turn (or listen on the document), and test with `page.keyboard` alone. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-23-cookbook-live-ux.md).
