# What Jim keeps in Bitwarden

Jim, 2026-12-08: "Okay fine. I will store some secrets in my bitwarden
account. Let's document exactly what secrets are there and when they were
last rotated."

One file per Bitwarden item, so the list is exact and parallel PRs don't
collide. Each file names the account, what the item holds, where to make
it and when it was last rotated (`last_rotated` in its front matter).
**No value is ever written here**, only names and dates.

## What goes in Bitwarden, and what never does

- **In Bitwarden:** account recovery material only, one item per account
  the repo stands on: 2FA recovery codes, or where a second passkey or MFA
  device is kept. Each item is named `jimhillr recovery: <account>`. The
  same codes are also on one paper sheet at home.
- **On paper only:** Bitwarden's own master password and recovery code
  ([bitwarden.md](bitwarden.md)).
- **Never in Bitwarden:** keys, tokens and webhook secrets. They live only
  in their target secret, and a lost one is rotated
  ([secrets/AGENTS.md](../../AGENTS.md), rule 15 in the
  [stance](../stance.md)). The backup key lives only in Cloudflare Secrets
  Store ([reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)).

## Keeping it true

- A PR that adds an account the repo stands on adds its file here, and
  one that drops an account deletes it.
- When Jim saves or renews an item, the agent he tells sets
  `last_rotated` in that file. Jim tells it which accounts, never codes.
- The yearly settings check `account-recovery-codes` asks Jim to renew
  every item whose `last_rotated` is unknown or over 365 days old. The
  steps are in
  [account-recovery-codes.md](../../../standards/docs/runbooks/account-recovery-codes.md).

## Older runbooks that still say "password manager"

Before rule 15 (2026-12-07), some runbooks told Jim to keep a key in his
password manager: secret management's agent key, the gate and reviewer webhook
secrets, and the Android release keystore. Those don't belong in Bitwarden.
Fixing those runbooks, and telling Jim which items to delete, is
[an issue](../../issues/password-manager-keys-out.md).
