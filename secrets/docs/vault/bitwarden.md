---
account: "Bitwarden"
holds: "the master password and Bitwarden's own recovery code"
where: "Paper sheet only: Bitwarden can't hold the key to itself"
last_rotated: unknown
every: 365d
settings_check: account-recovery-codes
---

# Bitwarden

- **What it holds:** nothing in Bitwarden. Its master password and its
  two-step login recovery code go on the paper sheet only, because losing
  Bitwarden would otherwise lose every entry in this folder at once.
- **Where to make it:** vault.bitwarden.com > Settings > Security >
  Two-step login > View recovery code.
- **Last rotated:** unknown. Update `last_rotated` (YYYY-MM-DD) in the PR
  after you save or renew it; never write a code here.
