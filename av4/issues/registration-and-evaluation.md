---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 65
added: 2026-12-24
---

Port registration and evaluation mode as they are (AVF-113; Jim, 2026-12-24: "Right now I want an honest port. No actual changes"). The check takes the name a copy is registered to and a code, and an unregistered copy runs as an evaluation (ten-customer limit, evaluation notice, "Evaluation" in the title). Put the check in `av4_core` with the values it depends on read at compile time from build inputs, never written in the repository: the release build gets them from the secrets store (a new secret needs its entry in the secret inventory and Jim's approval), and a build without them still compiles and runs as an evaluation. Tests use made-up values passed the same way. Never put a real registration code, or a value the check depends on, in a test, doc, log or commit. Ask Jim for the original routine; it is not in this repository (docs/legacy/what-stays-out.md).
