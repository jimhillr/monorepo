---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

Cloudflare Access application `jimhillr-secrets admin` (`jimhillr-secrets.jim-hill-r.workers.dev/admin`) was made by hand: no `infra` stack defines it, while pane's is an `AccessApp` in [infra/src/constructs.rs](../../infra/src/constructs.rs). Security rule 8 ([security.md](../../standards/docs/security.md#rules)) says agents change live systems only through IaC, and the weekly public surfaces run reports it as live drift. Add an `AccessApp` for secret management's `/admin` path to the `cloudflare` stack (same allow policy, a short session), import the existing application so the first apply changes nothing, and record the team and audience the Worker checks (`ACCESS_TEAM`, `ACCESS_AUD`) as stack outputs. Access covers only the main host: the Worker's preview URLs (on today, [workers-preview-urls-off](../../issues/workers-preview-urls-off.md)) reach `/admin` with only the Worker's own JWT check in the way, so turn them off first. Found by the public surfaces audit ([report](../../risk/docs/audits/2026-12-09-public-surfaces.md)).
