---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 174
added: 2026-12-26
---

Give the side-by-side suite a driver for version 6. Its window is a web view, so the controls are not Windows controls: find out on Windows whether the web view hands its buttons, fields and words to the same interface the 5.12.8 driver uses (it should, by caption), and use that; if it does not, have version 6 write down what it shows to a file when started with a test-only option, and press by keys alone. Message boxes and file windows in version 6 are the system's own, so the 5.12.8 driver's handling serves for them. Until the port's screens are built, most steps of a plan will be "could not" on version 6, and the comparer will say so.
