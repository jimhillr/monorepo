# 0008. Delete my account: one private account service, and a handler in each product

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-23
- Asked by: Jim, 2026-12-23, through
  [risk decision 0004](../../../risk/docs/decisions/0004-self-serve-data-deletion.md):
  "If it is one click to create an account, it should be one click to
  remove it."
- Builds on:
  [standards decision 0027](../../../standards/docs/decisions/0027-one-jimhillr-account.md)
  (one jimhillr account across products),
  [standards decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (one database per product),
  [`product_db` soft delete](../../../product_db/docs/user/README.md#soft-delete),
  [secrets decision 0006](../../../secrets/docs/decisions/0006-one-key-per-workload-named-after-it.md)
  (a key belongs to one workload)
- Rules: PRIV-201, 202, 302 and 303 in
  [privacy-promises.md](../../../standards/docs/privacy-promises.md)

## Context

One jimhillr account signs in to every product, so deleting it in one has
to delete it in all, and the Auth0 user has to go last. Something has to
remember who is being deleted and which products have finished, for up to
90 days, and something has to hold an Auth0 key that can block and delete
users. No product should hold that key: Auth0 has no scope narrower than
`update:users`, which could also change anyone's email or password.

## Decision

### 1. One private Worker does it

`auth_sdk/account_worker` keeps the record of each deletion in its own
database and is the only holder of the Auth0 key. It has no public
address: products reach it over a service binding, and it reaches them
the same way. It trusts a product with nothing. It checks the person's
own access token, and for a delete also the ID token that says when they
signed in, against Auth0's keys itself.

### 2. A product registers in one pull request

It adds its entry to `PRODUCTS` and a binding in the account Worker, a
binding back, and mounts `auth_sdk_account::product::route` with its
handler. A product on `product_db` tables with an owner column gets the
handler ready made ([how](../user/README.md#how-to-add-delete-my-account-to-an-app)).

When an account changes, the account service tells every product, and the
message says only whose. The product asks back what to do, over its own
binding, does it, and answers with the revision it applied. So a forged
message does nothing, a late one can't undo a newer one, and a product
that is down is told again every hour.

### 3. The steps

The states an account goes through, from the button to the last row erased:

```mermaid
stateDiagram-v2
    accTitle: How an account is deleted
    accDescr: Delete my account closes the account, which can be kept for 90 days. Erase now or day 90 blocks the sign-in, two hours later every product erases its rows, and then the Auth0 user is deleted. The record goes after 400 days.
    [*] --> Deleted: Delete my account
    [*] --> Blocked: Erase now instead
    Deleted --> [*]: Keep my account
    Deleted --> Blocked: Erase now instead, or day 90
    Blocked --> Erasing: two hours on
    Erasing --> Erased: every product erased, then Auth0
    Erased --> [*]: 400 days on
```

- **Deleted.** Every product hides everything and refuses every call but
  **Keep my account**. The sign-in still works, for that one screen.
- **Blocked.** Auth0 stops the sign-in at once. There is no undo from
  here. Nothing is erased for two hours, because an access token already
  handed out works for one, and could write a new row after the erase.
- **Erasing.** Every product erases its rows. Only once all have answered
  is the Auth0 user deleted.
- **Erased.** The account ID is dropped. A SHA-256 of it and the dates
  stay 400 days, longer than any backup, so a restore can be cleaned.

### 4. The Auth0 user is blocked when undo ends, not on day 0

The to-do said to block the Auth0 user at once. A blocked user can't sign
in, so nobody could ever press **Keep my account**. During the undo
window the products do the refusing instead. **Erase now instead** and
day 90 do block at once.

### 5. A recent sign-in is shown by the ID token

An access token doesn't say when its owner signed in. The browser signs in
again with `max_age=3600` when it has to, and sends that sign-in's ID
token with the ask. Keeping an account takes nothing away, so any sign-in
will do.

## Options not taken

- **Each product holds an Auth0 key.** No shared Worker, but every
  product could then take over any account, and none knows when the
  others have finished.
- **Products call each other.** Every product would need a binding to
  every other, and the same key problem stays.
- **Put it in one product.** The others would depend on that product.

## Cost at scale

Scales are monthly active users over all products: 1,000 now, 5,000 at 5x
and 100,000 at 100x, with 1% of them deleting in a month.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0: 1 Worker, 1 D1 database, 1 cron | D1's 10 free databases, this is one more; about 10 deletions a month write about 200 rows | This PR, then about half a session per product |
| 5x | $0 | Same; about 1,000 rows a month | Same per product |
| 100x | $0 | About 33 deletions a day, 100 Auth0 Management API calls; a sweep takes 10 accounts an hour, 240 a day | Same per product |

## Downsides

- **One more shared service.** When it is down nobody can delete or undo,
  though products keep working and nothing already deleted comes back.
- **Its key is strong.** `update:users` and `delete:users` could take over
  or remove any account. It is in one Worker with no public address,
  about 100 lines that call two endpoints, and rotates each quarter.
- **A product that never answers stops the erase.** Its rows and the
  Auth0 user stay, though hidden and blocked. The service tries again
  every hour, and after a day the Account deletions light on pane turns
  red and names the product. Pane asks for that count over a service
  binding of its own, because a shared service never calls the dev plane
  ([planes](../../../standards/docs/planes.md)).
- **Two hours, not at once,** for **Erase now instead**.
