---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Cahokia has no way to report a problem: [the guide](../docs/user/README.md) tells people to "tell the person who shared Cahokia with you", but Cahokia is listed on the public jimhillr site (`showcase = true` in docs/project.toml), so most visitors have nobody to tell. Adopt the shared feedback and in-app help libraries ([standards decision 0020](../../standards/docs/decisions/0020-user-feedback-and-support.md), the `feedback` crates Blue Eel's /help and Bear Down use) with Cahokia's own endpoint and inbox, put the guide's Getting help answers on an in-app help page, and change the guide's last paragraph to point at it. Found by the [user-docs audit](../docs/audits/2026-12-23-cahokia-user-docs.md).
