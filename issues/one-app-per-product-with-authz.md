---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Revisit whether each product needs a separate management app. Jim, 2026-12-12: "At some point we may want to revisit just having one app and handling it all through strong authZ." Today every product has a management app on its own host ([decision 0018](../standards/docs/decisions/0018-feature-flags.md) item 4; Blue Eel's at `manage.blue-eel.jimhillr.com`, [sparkhill decision 0003](../sparkhill/docs/decisions/0003-management-app-host.md)), so management pages never ship to every user and the product's origin keeps a stricter policy. The alternative is one app per product whose pages and API calls are gated by the shared authorization pattern ([auth_sdk decision 0002](../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md) and the sealed grants). Write it up as a standards decision weighing: bundle size and what an unauthorized user can download, a single Content Security Policy for both, the Auth0 sign-in a product like Blue Eel (children, signed out, SPRK-006) must never gain, one deploy instead of two, and cost at scale. Blue Eel likely stays split whatever the answer, because its learners' app must stay sign-in free.
