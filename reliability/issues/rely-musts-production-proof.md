---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-28
---

Prove reliability's three musts in production ([requirements](../docs/requirements.md)). Only RELY-004 has an eval, so EVL-004 warns about the others. What would prove each, as daily checks on our job runner:

- **RELY-001:** compare `main`'s commit on GitHub and GitLab. The gate's `/v1/parity` answers 200 only when both match, but it is behind Cloudflare Access, so the check needs a service binding: the same work as FORG-002 in [forge's to-do](../../forge/issues/requirements-production-proof.md). The self-hosted copy waits for that host.
- **RELY-002:** the backup job's own report, through [the eval kind that reads reports](../../evals/issues/private-worker-report-evals.md), once [the nightly copies are on](../docs/issues/backups-turn-on.md); and the [monthly restore drill](../docs/issues/backups-phase-2-restore-drill.md).
- **RELY-003:** read the backup bucket's lock and delete rules and its public access from Cloudflare and compare them with the promise, and fail when a copy holds a person whose data was to be deleted ([to-do](../docs/issues/backups-honor-deletes.md)).

Part of the [evals roadmap](../../evals/docs/roadmap.md).
