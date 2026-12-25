# Contributing to account

## Getting Started

There is no code here yet, only docs and issue files, so `mise run ci`
checks nothing for now. The account service is in
[`auth_sdk/account_worker`](../auth_sdk/account_worker/README.md).

```bash
cd account
mise install
mise run ci
```

Work here can lock someone out of their account or hand it to a stranger.
Read [user trust](../standards/docs/user-trust.md) and the
[rules for people in databases](../standards/docs/account-ids.md) first.
