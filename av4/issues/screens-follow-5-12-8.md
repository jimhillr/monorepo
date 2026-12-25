---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 71
added: 2026-12-24
---

Where release 5.12.8's windows differ from the 5.8.30 source, the port follows 5.12.8 (docs/legacy/menus-5-12-8.md): the main window's Web Submission and Inventory buttons, Backup Options box and Misc menu (AVF-131); Save and Reset Grid Layout and Reset Screen Size / Position on every window (AVF-132); the customer's gender, language and picture (AVF-123); the delivered and deposited tools (AVF-130); the invoice watermark and image (AVF-129); `.AV4BK` in the file dialogs (AVF-134); label size E, the payment summaries and the customer import from a text file (AVF-135). Each screen's own to-do builds its part; this one is done when every item has a release-stage eval.
