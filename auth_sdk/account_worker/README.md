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
| Hourly cron | Cloudflare | Tries again what failed, and moves on what is due |

## Where things are

- `src/service/`: the whole flow, with no Workers code. `ask.rs` is what a
  person asks, `advance.rs` what happens next, `record.rs` what is kept.
- `src/registry.rs`: the `PRODUCTS` list. Empty until the first product
  registers ([how](../docs/user/README.md#how-to-add-delete-my-account-to-an-app)),
  and until then the service does nothing.
- `src/vendor.rs` and `src/glue/auth0.rs`: the two Auth0 calls.
- `src/stand_in.rs`: a small product for the end-to-end test, built only
  with the `stand-in` feature and never deployed.

## Its key

Infra Mint makes it
([runbook](../../standards/docs/runbooks/auth0-account-service.md)) and the
deploy sets it. Until then a delete is refused with "try again later" and
nothing changes.

## When something is stuck

The hourly log says which product or Auth0 call failed, never whose
account. Nothing has to be done by hand: once it answers again, the next
hour finishes the job.

## Development

```bash
mise run ci   # fmt, clippy, tests, and the end-to-end flow in wrangler dev
```
