# Mint a product's data key

- **Kind:** on demand (a product starts keeping user data sealed with its
  own key)
- **Status:** no product yet. Blue Eel's consent forms were to be first,
  but [secrets decision 0005](../../../secrets/docs/decisions/0005-own-keys-only-where-needed.md)
  keeps them on Cloudflare's encryption instead (2026-12-22)
- **Time:** about 2 minutes of Jim's time: one PR approval and one Infra
  Mint approval, then one more PR approval for the recipient
- **Cost:** $0 (one GitHub secret; Infra Mint runs on the free Actions
  minutes)

## What it's for

One data key per product
([risk/issues/encrypt-user-fields-with-our-key.md](../../../risk/issues/encrypt-user-fields-with-our-key.md))
seals the user data that product keeps, so a leaked database, Worker or
vendor account reads only ciphertext. It is an X-Wing key pair (X25519
with ML-KEM-768, the same seal as the authz keys,
[risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md)),
made for the product name `<project>/data`, so it never opens the
product's grants and its authz key never opens its data. The public
recipient (`<project>/authz/data.pub`) seals; only the private opening
key (`<PROJECT>_DATA_OPEN_KEY`) opens. Mint one only for a product
whose threat model asks for it, following item 7 of secrets decision
0005 (archive the key before anything is sealed to it).

## Why a person

Nothing to do by hand: Infra Mint makes the key. Jim approves twice
because it is a credential (decision 0010): the PR that declares it in
[infra/docs/secrets.toml](../../../infra/docs/secrets.toml), and the Infra
Mint run that waits in `infra-credentials`.

## Before you start

- The product knows what it will seal with the key and keeps the
  ciphertext in its own store.

## Steps

1. An agent adds a `data-key` credential for the project to
   `infra/docs/secrets.toml` in a PR. Jim approves it.
2. The landed PR starts **Infra Mint**. Jim approves the run in
   `infra-credentials`.
3. The run's summary shows the public recipient under "Commit
   `<project>/authz/data.pub`". An agent copies it into that file by PR,
   and the product seals to it from then on.

## Where secrets go

`<PROJECT>_DATA_OPEN_KEY`, a secret of the `production` environment
(each product's own `deploy-<project>` environment once it has one, iam
decision 0002). Never a repository secret, git, state, a log or a chat.
The recipient is public and is committed.

## Verify

The Infra Mint summary lists the secret as set in `production`, and
`<project>/authz/data.pub` reads `jimhillr-authz-recipient v1
<project>/data` on its first line.

## Undo or rotate

A lost or leaked key needs everything it sealed opened with the old key
and resealed to a new one in the same run; until a product has that run,
raising the key's `generation` is refused (`rotation = "never"`), as for
[authz keys](authz-keys.md).

Make a data key only for a product whose threat model asks for data
that our own tokens and the vendor must not read: [secrets decision
0005](../../../secrets/docs/decisions/0005-own-keys-only-where-needed.md)
relies on the store's own encryption otherwise, and archives a data key
at a second vendor before anything is sealed to it (its item 7).
