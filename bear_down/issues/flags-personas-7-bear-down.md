---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 7: Bear Down"
order: 70
added: 2026-12-14
---

Adopt [auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md) in Bear Down, inside the one app ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md)): no `manage.bear-down.jimhillr.com`. The admin and testers sign in on `bear-down.jimhillr.com` itself, its Worker decides what they may do, and fans still need no sign-in, see no sign-in prompt and make no extra calls.

Step 1 is done (2026-12-24): the live Worker keeps Bear Down's admins, testers and flags in its own database and answers `/api/me`, `/api/access`, `/api/access/request`, `/api/flags` and `GET /v1/flags` (`live/src/staff.rs`, `authz/`). Nobody can use the admin routes yet, because no sign-in can ask for its API.

What is left, in this order; delete this file with the last one:

1. [Sign-in for Bear Down's admin](flags-personas-7b-auth0-api.md) in infra's `auth0` stack, and Jim as the first admin.
2. [The admin's page in the app](flags-personas-7c-admin-page.md): sign in, People and access, Flags.
3. [Personas](flags-personas-7d-personas.md): see the page as a new fan or a fan of another team.
