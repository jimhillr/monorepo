---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 179
added: 2026-12-26
---

Step 5 of Jim's road to 6.0: old into new. After the side-by-side runs show nothing differing, take each stage's database that release 5.12.8 saved during a plan, bring it into version 6 with the import ([import-layouts-14-to-18.md](import-layouts-14-to-18.md) first), and compare it with the database version 6 saved at the same stage of the same plan (`av4-parity compare` already reads both file formats). Then carry on the rest of the plan in version 6 from the imported database and compare the end. Also the old program's own backup and restore files into version 6.
