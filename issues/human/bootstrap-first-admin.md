---
id: HUM-W21W
project: auth_sdk
added: 2026-12-24
unblocks: Cookbook's first admin in the app (cookbook/issues/authz-phase-4-cookbook-grants.md), and every later app's
runbook: standards/docs/runbooks/bootstrap-first-admin.md
---

## Requirement

Run the Infra Bootstrap Admin workflow once, type your account ID twice (not your email; the runbook says where to copy it), and approve the run. Each app with management access then makes that account its first admin when it signs in, only while the app has no admin. Not needed for Blue Eel, whose admin moves over from the repo.

## Why it can't be automated

It decides who is the first admin of every app, so only Jim may start it and approve it (auth_sdk decision 0006 item 4). The account ID names a person, so it stays out of the public repo, and only Jim can read it from Jim's own account.

## Runbook

[Save the account ID of every app's first admin](../../standards/docs/runbooks/bootstrap-first-admin.md)
