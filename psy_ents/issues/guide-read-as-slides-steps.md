---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The user guide's "Read it as slides" steps don't do what they promise. It says to open a story in VS Code with Marp for VS Code and "open its preview", then "use the arrow keys to turn the pages", but that preview is a scrolling Markdown preview that shows every page in a column (the [extension README](https://github.com/marp-team/marp-vscode) says it works "with the same way as a built-in Markdown preview"; slideshow controls come only with exported HTML), so the arrow keys scroll, not page. The other route, `npx @marp-team/marp-cli "The Psy Ents.md" --preview`, opens a separate window and needs Chrome, Edge or Firefox found on the machine. The plain route works anywhere: `npx @marp-team/marp-cli "The Psy Ents.md" -o "The Psy Ents.html"` (marp-cli 4.5.1) makes one file that any browser opens with a page counter, arrows and a full-screen button, and the arrow keys turn the pages (checked in Playwright; screenshots in the audit's inbox folder). Rewrite "Read it as slides" around that HTML file, in words a parent reading to a child would use (say what Node.js is for, or drop it once the book is published per [decide-how-readers-reach-the-book](decide-how-readers-reach-the-book.md)), and keep VS Code only as a writer's preview in CONTRIBUTING.md. Found by [the small_products user-docs audit](../docs/audits/2026-12-05-small_products-user-docs.md).
