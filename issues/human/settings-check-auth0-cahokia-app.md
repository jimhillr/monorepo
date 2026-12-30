---
id: HUM-6DW9
added: 2026-12-29
unblocks: "an up-to-date check of auth0-cahokia-app in standards/settings.toml"
runbook: standards/docs/runbooks/settings-check.md
---

## Requirement

Check auth0-cahokia-app: Type is Single Page Application, and Allowed Callback URLs are only https://cahokia.jimhillr.com/ and https://jimhillr-cahokia.pages.dev/ (without the slash in Allowed Web Origins and Allowed Logout URLs): no wildcard and no localhost (Auth0: manage.auth0.com > Applications > the Cahokia application). Reply ok or what is wrong. (Periodic, every 90d. Never checked. Covers CAHO-003.)

## Why it can't be automated

This setting is made by hand in Auth0 (manage.auth0.com > Applications > the Cahokia application), and no file in the repo or API an agent can reach holds it, so only a person can look at it.

## Runbook

[Answer a settings check](../../standards/docs/runbooks/settings-check.md)
