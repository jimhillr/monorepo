---
id: HUM-HDYD
added: 2026-12-12
unblocks: Auth0 production rate limits; the social connection decision
runbook: standards/docs/runbooks/auth0-tenant-production-tag.md
---

## Requirement

In manage.auth0.com > Settings > General > Environment Tag, change the shared jimhillr tenant from Development to Production and save, then read the dashboard warnings for social connections on Auth0 developer keys and report which ones you see. Production rate limits apply only to a tenant tagged Production, and Auth0 says to tag it before going live. Unblocks taking sign-in to production (infra/issues/auth0-production-readiness.md).

## Why it can't be automated

The Management API has no endpoint for the environment tag; only the dashboard (or Auth0 support) can change it, so neither the infra auth0 stack nor a workflow can set it.

## Runbook

[Tag the Auth0 tenant Production](../../standards/docs/runbooks/auth0-tenant-production-tag.md)
