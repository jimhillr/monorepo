---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "jimhillr account / Phase 2: tenant settings in IaC"
order: 25
added: 2026-12-12
blocked_by: [operate/issues/jobs-infra-drift.md]
---

List what the shared Auth0 tenant holds that the `auth0` stack does not, so every name can be checked for old project names (Jim, 2026-12-12: "I may have named things Cahokia or whatnot as that was the project at the time"). The repo can see only what IaC imports: the clients `Cahokia` and `Cookbook`, the two management APIs, the `cookbook-manager` role, the MFA Action, branding and, from 2026-12-12, the tenant name. Not visible from the repo or a cloud sandbox (which cannot reach `*.auth0.com`): the connections (database and social, and which clients each enables), the hand-made machine-to-machine apps (`infra-read`, `infra-apply` and any `Default App` or `API Explorer Application`), Actions and roles made in the dashboard, the email provider, email templates and their From name, and the tenant support email and URL. Add a read-only step to `infra-drift.yml` (Rust, in the `infra` admin CLI, with the existing `infra-read` token) that prints each of these by name and type, never a secret, user or email address, and flags any name containing an old project name or not covered by IaC. Then bring what a provider covers into the stack (`auth0_connection_clients` is phase 2) and rename what the inventory flags: display names by PR; anything that is an identifier (a connection name, an API audience, a client ID) goes to Jim first, since renaming it breaks sign-in.

Wait for [the drift move](../../operate/issues/jobs-infra-drift.md) and add the step there, not to the workflow it deletes.
