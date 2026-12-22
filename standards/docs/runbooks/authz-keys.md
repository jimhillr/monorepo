# Mint a product's authz key and seal its first grant

- **Kind:** on demand (a product starts checking sealed grants)
- **Status:** sparkhill (Blue Eel) first, 2026-12
- **Time:** about 2 minutes of Jim's time: one PR approval and one Infra
  Mint approval, then one more PR approval for the grant
- **Cost:** $0 (one GitHub secret; Infra Mint runs on the free Actions
  minutes)

## What it's for

A product's roles live in the repo as sealed grant files
([auth_sdk decision 0001](../../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)).
Each product has its own key pair: the public recipient
(`<project>/authz/recipient.pub`) seals a grant, and only the private
opening key (`<PROJECT>_AUTHZ_OPEN_KEY`) opens it. A Worker deploy opens
every grant into its `AUTHZ_RELATIONSHIPS` secret. Without the key, the
Worker grants nobody anything (it fails closed).

## Why a person

Nothing to do by hand: Infra Mint makes the key. Jim approves twice
because it is a credential (decision 0010): the PR that declares it in
[infra/docs/secrets.toml](../../../infra/docs/secrets.toml), and the Infra
Mint run that waits in `infra-credentials`. A grant PR needs Jim's review
too (AUZ-005).

## Before you start

- The product's `authz/schema.zed` exists and `chores authz check` passes.
- Its Worker's `mise.toml` sets `AUTHZ_PROJECT`, and the deploy step in
  `.github/workflows/mise-projects.yml` hands that product's projects its
  key as `AUTHZ_OPEN_KEY`.

## Steps

1. An agent adds an `authz-key` credential for the project to
   `infra/docs/secrets.toml` in a PR. Jim approves it.
2. The landed PR starts **Infra Mint**. Jim approves the run in
   `infra-credentials`.
3. The run's summary shows the public recipient under "Commit
   `<project>/authz/recipient.pub`". An agent copies it into that file.
4. The agent seals each grant by piping the person's Auth0 `sub` into
   `chores authz seal --project <project> --relation <role> --handle <word>-<n>`
   (never into a log, the PR or an issue), and opens one PR with the
   recipient and the grant. Jim approves it.
5. The landed PR deploys the Worker, which writes `AUTHZ_RELATIONSHIPS`.

## Where secrets go

`<PROJECT>_AUTHZ_OPEN_KEY`, a secret of the `production` environment
(each product's own `deploy-<project>` environment once it has one, iam
decision 0002). Never a repository secret, git, state, a log or a chat.
The recipient is public and is committed.

## Verify

The deploy log says nothing about grants once they open (`chores authz
open` prints only a count), and the person can use the app. `chores authz
check` passes on the grant PR.

## Undo or rotate

To take away a grant, delete its file by PR. A lost or leaked key needs
every grant resealed with a new one in the same run, which
[infra/issues/authz-rotate-keys.md](../../../infra/issues/authz-rotate-keys.md)
adds; until then, raising the key's `generation` is refused
(`rotation = "never"`). A lost key is rebuilt, not recovered: make a new
one and reseal every grant from the people's Auth0 ids by PR
([secrets decision 0005](../../../secrets/docs/decisions/0005-own-keys-only-where-needed.md)).
