---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

Threads send Jim `https://secrets.jimhillr.com/admin/approve?code=...`, which
Access answers with a redirect to its login form on another domain, against
[security rule 11](../../standards/docs/security.md#rules)
([decision 0051](../../standards/docs/decisions/0051-no-automatic-sign-in-redirect.md)).

Add a public page at `/approve?code=XXXX-XXXX` (outside the `/admin`
Access path) that says "Secret management: approve a sign-in for an agent
session", shows the code as typed (nothing looked up from it), and has a
"Sign in to approve" button linking to `/admin/approve?code=...`. Validate
the code's shape (`XXXX-XXXX`) before echoing it. Serve a small landing page
at `/` the same way. Change `chores creds login` and the
[browser approval runbook](../docs/runbooks/browser-approval.md) to hand out
the `/approve` link. Claim both pages in the threat model. $0.
