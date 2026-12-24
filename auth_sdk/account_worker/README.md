# auth_sdk/account_worker

The account service, `jhr-sv-p1-aa57ecnj`: carries out **Delete my
account** across every product, and is the only holder of the Auth0 key
that can block and delete a user
([decision 0008](../docs/decisions/0008-delete-my-account.md)).

It has no public address. Products call it over a service binding:

| Call | From | Does |
| --- | --- | --- |
| `GET /v1/<product>/deletion` | a product, with the person's token | Says if the account is open, deleted or being erased |
| `POST /v1/<product>/deletion` | the same | Deletes, erases now or keeps the account |
| `POST /v1/standing` | a product | Says how it must treat one account |
| `GET /v1/stuck` | pane | Counts the accounts that have waited more than a day, and names what they wait on |
| Hourly cron | Cloudflare | Tries again what failed, and moves on what is due |

## Where things are

- `src/service/`: the whole flow, with no Workers code. `ask.rs` is what a
  person asks, `advance.rs` what happens next, `record.rs` what is kept,
  `stuck.rs` what pane is told.
- `src/registry.rs`: the `PRODUCTS` list in `wrangler.toml`: Blue Eel,
  so far ([how to add one](../docs/user/README.md#how-to-add-delete-my-account-to-an-app)).
  A product's Worker must exist before this one deploys with its binding.
- `src/vendor.rs` and `src/glue/auth0.rs`: the two Auth0 calls.
- `src/stand_in.rs`: a small product for the end-to-end test, built only
  with the `stand-in` feature and never deployed.

## Its key

Infra Mint makes it
([runbook](../../standards/docs/runbooks/auth0-account-service.md)) and the
deploy sets it. Until then a delete is refused with "try again later" and
nothing changes.

## When something is stuck

The service tries again every hour. Once an account has waited more than
a day, the **Account deletions** light in pane's repo health turns red and
names what it waits on, never whose account it is:

- **a product, such as `blue_eel`:** its Worker is down, or its delete
  handler fails. This Worker's hourly log says how it answered.
- **`auth0`:** Auth0 refuses the block or the delete. The log says why; an
  expired or missing key is the usual reason
  ([runbook](../../standards/docs/runbooks/auth0-account-service.md)).
- **the hourly run:** the cron has stopped, or fails before it gets to the
  account.

Fix that one thing. The accounts themselves need nothing done by hand: the
next hourly run finishes the job and the light turns green.

## Development

```bash
mise run ci   # fmt, clippy, tests, and the end-to-end flow in wrangler dev
```
