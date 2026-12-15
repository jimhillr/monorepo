---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Verify email in the sign-in flow / Phase 2: resend the link"
order: 20
added: 2026-12-15
---

After [phase 1](verify-email-1-in-sign-in.md), let the person ask for a new verification email from the sign-in flow instead of a dead end: the Action sends them (`api.redirect.sendUserTo`, with a signed, short-lived session token) to a 'Verify your email' page on the shared sign-in host (account.jimhillr.com, [decision 0005](../docs/decisions/0005-keep-universal-login-on-our-domain.md)) with a **Send the link again** button, rate-limited per account, which calls Auth0's `POST /api/v2/jobs/verification-email` and then `api.redirect` continues or ends the login. That call needs a Management API credential scoped to `update:users` only: mint it under [secrets/AGENTS.md](../../secrets/AGENTS.md) and [iam/AGENTS.md](../../iam/AGENTS.md) (approved in pane, never in state), and write it up as a decision in auth_sdk with its Cost at scale (Auth0 free tier email limits now, 5x, 100x) before building. Covers every app on the shared sign-in, not only Blue Eel.
