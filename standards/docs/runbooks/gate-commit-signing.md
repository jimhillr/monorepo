# Let both forges verify the gate's commits

- **Kind:** one-time, then on demand (a new key)
- **Status:** done 2026-12-25 (HUM-ZZFW)
- **Time:** about 10 minutes
- **Cost:** $0

## What it's for

The merge gate signs each commit it lands
([forge decision 0022](../decisions/0022-gate-signs-with-one-ssh-key.md)).
GitHub shows Verified once an account there has confirmed
`jimhillr-gate@jimhillr.com` and holds the gate's public key.

## Why a person

Only an account's owner can add an email or key to it and click the
confirmation links. Agents never act as Jim or read his mail.

## Before you start

The PR that adds this file has landed, and the thread has sent you the
public key (`ssh-ed25519 AAAA...`). It isn't a secret.

## Steps

For a new key, only steps 1 (Infra Mint), 4 and 6 apply. Steps 2, 3 and 5
confirmed the address once, on 2026-12-25, and its forward is gone since. To
confirm it again somewhere, first bring the forward back in
`infra/src/stacks/email_routing.rs`.

1. Approve the Infra Mint run. Infra Apply runs the `cloudflare` stack by
   itself, with no approval, and is expected to stop at the forwarding rule
   the first time: Cloudflare won't forward to an address it hasn't verified.
2. Open Cloudflare's email about verifying your `+jimhillr` address (every
   forward goes there) and click its link. Then start a new run from main:
   **Actions > Infra Apply > Run workflow**, branch `main`. Never re-run the
   old one: it would apply the commit it started from, not today's main.
3. GitHub > **Settings > Emails > Add email address**: add
   `jimhillr-gate@jimhillr.com`, then click the link GitHub mails you. Leave
   your primary and backup addresses as they are.
4. GitHub > **Settings > SSH and GPG keys > New SSH key**: title
   `jimhillr-forge-merger`, key type **Signing Key** (not Authentication
   Key), and paste the public key.
5. GitLab: the gate adds the key and the address to its own account
   within the hour. Click the link in the mail GitLab sends to
   `jimhillr-gate@jimhillr.com`, which is forwarded to you.
6. Tell the thread it's done.

## Where secrets go

The private key goes from Infra Mint straight into the Worker
`jimhillr-forge-merger` as `GATE_COMMIT_SIGNING_KEY`. You never see it.

## Verify

An agent reads the signed sample from secret management's `GET /gate`
(`signing.sample`), pushes that exact commit to a `claude/` branch on both
forges and checks that each shows Verified. Only then does a PR set
`SIGN_COMMITS` to `"1"`.

Push the sample only once both accounts hold the key and have confirmed the
address. GitLab keeps its first verdict for a commit, so one it judged too
early stays Unverified there (2026-12-25).

## Undo or rotate

- **Stop signing:** set `SIGN_COMMITS` to `"0"` by PR.
- **Leak:** delete the public key from both accounts first. GitHub keeps
  Verified on commits it has already checked.
- **New key:** set `SIGN_COMMITS` to `"0"`, raise the generation of
  `gate-commit-signing-key` in `infra/docs/secrets.toml`, then repeat step 4
  and the check above.
