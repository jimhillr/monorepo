---
id: HUM-G0ET
project: forge
added: 2026-11-28
runbook: standards/docs/runbooks/github-email-notifications-off.md
---

## Requirement

Turn off every GitHub email notification on your
`jimhillr` account: the email boxes on its
Notifications settings page, the per-repository watch emails,
and optional email on its Emails page. Web and GitHub Mobile
notifications stay on, so nothing is missed; only email stops. (The
`jimhillr-agt` and `jimhillr-reviewer` users this also covered were
deleted on 2026-12-19.)

## Why it can't be automated

GitHub has no API for an account's notification or email settings: they
are only on the account's own signed-in settings pages, and agents never
hold a password or session for it (decision 0010).

## Runbook

[Turn off GitHub email notifications on the jimhillr account](../../standards/docs/runbooks/github-email-notifications-off.md)
