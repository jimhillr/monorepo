# Give the forge merger its GitLab merge token

- **Kind:** one-time, then recurring (every 365 days, when the token expires)
- **Status:** open (forge/docs/issues/human/forge-merger-token.md)
- **Time:** about 3 minutes, on a phone
- **Cost:** $0 (GitLab Free project access token; Workers Free secret)

## What it's for

The merger Worker (`forge/merger`) merges an MR once you've approved it and
the gate passed. Merging into main on GitLab needs the Maintainer role, and
agents only have Developer. Without this token nothing merges by itself, and
you keep tapping Merge.

## Why a person

It's a new Maintainer credential, so it's a credential change only Jim makes
(decision 0010). Agents never see, enter or make token values.

## Before you start

- Signed in to GitLab as `jim.hill.r` (Owner of `jim.hill.r/monorepo`).
- Signed in to the Cloudflare dashboard. The Worker `jimhillr-forge-merger`
  exists (its first deploy from main makes it).

## Steps

1. GitLab: `jim.hill.r/monorepo` > Settings > Access tokens > Add new token.
   - Name `forge-gate-merge`, expiry 365 days from today.
   - Role **Maintainer**, scope **api** only.
   - Create, then copy the value.
2. Cloudflare dashboard > Workers & Pages > `jimhillr-forge-merger` >
   Settings > Variables and Secrets > Add.
   - Type **Secret**, name `MERGE_TOKEN`, then paste the value and Deploy.
3. Close the GitLab page. The value isn't stored anywhere else.

## Where secrets go

`MERGE_TOKEN` is a secret on the Worker `jimhillr-forge-merger` only. It's
never in git, a GitLab CI variable, OpenTofu state, a chat or a note.

## Verify

Within 10 minutes the Worker's logs (Workers > `jimhillr-forge-merger` > Logs)
show `run done: ... dry=true` lines and no `MERGE_TOKEN` error. An agent
then flips `DRY_RUN` to `"0"` in a one-line MR.

## Undo

Revoke `forge-gate-merge` in GitLab (Settings > Access tokens). The merger
fails closed and logs an error on every run.
