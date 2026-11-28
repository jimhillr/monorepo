# Phase 1: broker local

- Epic: secrets
- Phase: 1
- Priority: medium
- Plan: [2026-11-secrets-vision.md](../plans/2026-11-secrets-vision.md)

Build `jimhillr-secrets` under `wrangler dev`: OIDC verification for GitHub and GitLab, mint for Cloudflare (15 minutes) and GitHub App (1 hour), D1 audit log. Conformance cases: wrong ref, wrong project, fork MR, expired token, replayed token, unlisted name. Check whether Forgejo Actions issues OIDC tokens.
