---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 40
added: 2026-12-24
---

Add **Send it again** and the daily cleanup to [the account service](../account_worker/README.md), items 6, 8 and 9 of [decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md). The cleanup is one job for every jimhillr account: no person approves or starts a run, no product takes part, and nothing about it is in pane.

- `POST` resend: checks the caller's own access token, refuses a full account, and asks Auth0 to send the verification mail (`POST /api/v2/jobs/verification-email`, which `update:users` covers). At most one every five minutes and five a day for an account. Products reach it over their service binding, as for delete.
- The permission: add `read:users` to the service's Auth0 key in [`infra/docs/secrets.toml`](../../infra/docs/secrets.toml) and re-mint it. Jim agreed to this one approval on 2026-12-24; it is a credential change, so say so in the pull request's Attention ([iam](../../iam/AGENTS.md), [secrets](../../secrets/AGENTS.md)). Auth0 has nothing narrower.
- The daily job, on the service's own schedule and listed by `chores schedules`: search Auth0 for `email_verified:false` accounts made 7 or more days ago, asking only for `user_id`, `created_at` and the reminded mark (`fields`, `include_fields=true`), never `email`. Bound each run like the existing sweep and carry on the next day.
- Day 7: send the verification mail once, then mark the account as reminded in `app_metadata` with the date.
- Day 14, and never sooner than 7 days after the reminder: read that one account again, and only if its email is still unconfirmed erase it through decision 0008's steps with no undo window.
- Logs and the database hold counts and account IDs only, never an email address. Add a test that fails if a log line or a row can carry one.
- A switch with three settings: off, count only (searches and logs what it would do), on. Ship it on count only. Before turning it on, run count only on the live tenant, then remind and remove one throwaway account end to end.
- Tests for the limits, the day 7 and day 14 edges, a confirm on day 13, an old account that gets its reminder first, and a reminder that is sent only once.
