---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Mint and approve in pane / Phase 2: approve in pane"
order: 30
added: 2026-12-06
---

# Build secret management WebAuthn passkey approval screen in pane

## What

Add an approval screen in `pane` (behind Cloudflare Access, calling
`jimhillr-secrets` over an internal Cloudflare Worker Service Binding) where Jim
reviews pending `credential` and `minting` secret management requests — including the
OpenTofu plan summary and hash, commit SHA, and target stack or secrets — and
approves them with a WebAuthn passkey tap (signed, single-use nonce, 30-minute
expiry). Unify `secrets/service`'s standalone `/admin/approve` and
`/admin/sessions` HTML views into `pane` so Jim can also inspect and revoke
active browser-approved agent sessions from the same place.

## Why

Replaces GitHub Actions' `infra-credentials` environment approval, which is
clunky on mobile and ties minting and credential approvals to GitHub, per
[secrets decision 0001](../../secrets/docs/decisions/0001-secrets-domain.md)
and [the secrets vision, section 4.4](../../secrets/docs/plans/2026-11-secrets-vision.md#44-the-credential-and-minting-levels-and-jims-approval).

## Depends on / coordinates with

- [Mint and approve in pane plan](../../secrets/docs/plans/2026-12-mint-and-approvals-in-pane.md) (secrets decision 0004): section 5 lists what each approval card shows; secret management side is [phase 2](../../secrets/issues/mint-in-pane-2-approvals.md). The Write a secret, Changes and Inventory pages are phases 1 and 3.

- [secrets Phase 3: write and credential levels](../../secrets/docs/issues/secrets-phase-3-write-and-credential-levels.md)
- [secrets Phase 3: run approvals from the review matrix](../../secrets/docs/issues/secrets-phase-3-run-matrix.md)
- [Zero-trust dev plane plan](../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md)

## Done when

Jim can review and approve `credential` and `minting` secret management requests via a
WebAuthn passkey tap directly in `pane` (mobile and desktop), with
`jimhillr-secrets` verifying the signed approval record, retiring GitHub's
`infra-credentials` environment approvals.
