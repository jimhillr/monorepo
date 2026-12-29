# The old billing read credentials

- **Kind:** reference, until they are deleted
- **Status:** nothing to do. No check reads them since 2026-12-29.
- **Cost:** $0

## What they were for

A GitHub Actions job read each vendor's bill with them. The
[job engine](../../../operate/job_engine/README.md) now reads Cloudflare's
bill with [its own token](../../../operate/docs/runbooks/job-engine-credentials.md),
and GitHub and PostHog are checked by hand
([Billing checks](../free-tiers.md#billing-checks)).

## Where they are

- `CLOUDFLARE_BILLING_READ_TOKEN`, a secret of the `infra` environment:
  the Cloudflare token `jimhillr-billing-read`. Infra Mint made it and
  still renews it.
- `POSTHOG_BILLING_READ_KEY`, a secret of the `infra` environment: the
  PostHog key `jimhillr-billing-read`
  ([posthog-sign-up.md](posthog-sign-up.md)).

A GitHub token was planned and never made.

## Undo or rotate

Deleting them is a credential change that Jim approves:
[the to-do](../../../infra/issues/retire-billing-read-credentials.md).
