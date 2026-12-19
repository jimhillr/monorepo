---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Phase 1"
order: 10
---

# Phase 1: secret management local

- Plan: [2026-11-secrets-vision.md](../plans/2026-11-secrets-vision.md)

Build `jimhillr-secrets` under `wrangler dev`: OIDC verification for GitHub and GitLab, mint for Cloudflare (15 minutes) and GitHub App (1 hour), D1 audit log. Conformance cases: wrong ref, wrong project, fork MR, expired token, replayed token, unlisted name. Check whether Forgejo Actions issues OIDC tokens.
