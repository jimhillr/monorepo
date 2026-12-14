---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Move each product to one app, with its management, guardian and expert features inside it and gated by our authorization. Jim, 2026-12-12: "At some point we may want to revisit just having one app and handling it all through strong authZ." Jim, 2026-12-14: "I suppose if we have the guardian stuff in the app why not everything. I'm increasingly certain we can likely only have one app with all the functionality guarded by our authz."

Today every product has a management app on its own host ([decision 0018](../standards/docs/decisions/0018-feature-flags.md) item 4; Blue Eel's is at `manage.blue-eel.jimhillr.com`, [sparkhill decision 0003](../sparkhill/docs/decisions/0003-management-app-host.md)). For Blue Eel, that splits guardians across two apps. They sign up, add learners and invite a second guardian on the management app's My learners page (live since PR 1611), and [sparkhill decision 0006](../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md) items 5 and 7 put grant approvals and data rights there too. Meanwhile the timed learner session has a guardian sign in to Blue Eel itself (item 4). Jim expects learners and guardians to only ever use the main app. Admin is already an in-app role ([auth_sdk decision 0006](../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)), so this extends that pattern to every role.

Write it up as a standards decision. It should weigh:

- bundle size and what an unauthorized user can download;
- one Content Security Policy for both;
- one deploy instead of two;
- cost at scale.

Blue Eel goes first. Amend sparkhill decision 0006 so My learners, approvals and data rights live in Blue Eel's guardian mode before rights phases 2 and 3 are built. Then fold the management app's expert and admin pages in, and retire `manage.blue-eel` under the resources rules. Learners still never sign in: a guardian's session is the only sign-in on a learner's tablet (SPRK-006).
