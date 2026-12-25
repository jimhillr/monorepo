---
id: HUM-W21W
added: 2026-12-24
unblocks: Cookbook's first admin in the app (cookbook/issues/authz-phase-4-cookbook-grants.md), and every later app's
runbook: standards/docs/runbooks/bootstrap-first-admin.md
---

## Requirement

Run the Infra Bootstrap Admin workflow once, type the email you sign in to our apps with twice, and approve the run. Each app with management access then makes that account its first admin when it signs in, only while the app has no admin. Not needed for Blue Eel, whose admin moves over from the repo.

## Why it can't be automated

It decides who is the first admin of every app, so only Jim may start it and approve it (auth_sdk decision 0006 item 4). The email is personal, so it can't be in the repo for an agent to use.

## Runbook

[Save the email of every app's first admin](../../standards/docs/runbooks/bootstrap-first-admin.md)
