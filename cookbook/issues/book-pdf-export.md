---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Book / Phase 3: print"
order: 10
added: 2026-12-12
---

Build the book as a PDF in CI from the /book viewer (headless Chromium printing the page at 7 x 10 inches, Rust driving it through a chores command or the e2e task), and keep the PDF as a release artifact so Jim can download the current book without a browser's print dialog. Embed the Atkinson Hyperlegible font and check the page count matches the viewer. Follows COOK-014 (see docs/requirements.md).
