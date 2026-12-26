---
id: HUM-62JY
project: auth_sdk
added: 2026-12-14
unblocks: production evals that run an app as a persona; every test under wrangler dev already can (auth_sdk_token_check feature test-identities)
runbook: standards/docs/runbooks/persona-eval-account.md
---

## Requirement

Decide whether production evals may sign in as a persona (auth_sdk decision 0007 item 8, last point). If yes: choose how the eval account signs in (an Auth0 user with a password the eval runner keeps, or no persona evals in production and personas only under wrangler dev), and which apps grant it the tester level. Tell an agent the choice; it records it as an auth_sdk decision and, if you chose an account, writes the account, its secret entry and its tester grants as IaC for you to approve.

## Why it can't be automated

It creates a standing sign-in to live apps and a credential to keep, which agents may never approve (AGENTS.md: a second approval for credentials, just-in-time access), and only Jim can choose to accept that hazard.

## Runbook

[Decide whether production evals run as a persona](../../standards/docs/runbooks/persona-eval-account.md)
