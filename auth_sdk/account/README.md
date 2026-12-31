# auth_sdk/account

`auth_sdk_account`: **Delete my account**, for every product
([decision 0008](../docs/decisions/0008-delete-my-account.md)), and looking
up an account's current email. A library,
in two halves:

- `wire` (always): what the browser, a product's Worker and
  [the account service](../account_worker/README.md) say to each other.
- `product` (feature `product`): the product Worker's half, its delete
  handler and the email lookup.

## In a product's Worker

```rust
let handler = OwnedTables {
    store: &db,                 // the product's ProductDb
    tables: &[&NOTES, &FILES],  // every table with an owner column
    record_id: &random_id,
    now_ms,
};
let account = Account { service: env.service("ACCOUNT")?, product: "my_app".into() };
if let Some(answer) = route(&mut req, &account, &handler).await {
    return answer;
}
// ... check the access token, then:
if handler.closed(&user.sub).await? {
    return Response::error("this account is deleted", 403);
}
```

- `route` comes first, or a deleted account could never be kept.
- Don't run `ProductDb::sweep` over the same tables: the account service
  says when to erase.
- A product with files, sealed grants or its own tables implements
  `Handler` (close, open, erase) itself. Each may be called twice.
- The browser calls `/api/account/deletion` on the product's own API; an
  API on another origin adds its usual CORS headers around the answer.

`auth_sdk/account_worker/src/stand_in.rs` is the smallest product that
does all of this.

## Looking up an email

A database holds account IDs, never emails
([decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md)).
When a product needs the address, it asks, uses the answer and drops it:

```rust
// A notice, as it is sent. `Why::Check` is for **Show current email**.
if let Some(email) = account.email_of(&sub, Why::Notice).await? {
    send(&email).await?;
}
// Somebody typed an email to find a person.
let sub = account.account_with(typed).await?;
```

- `None` means there is no address to use: the account is unknown,
  unconfirmed, blocked or being deleted. It never says which.
- An error means nobody knows yet (a limit, or Auth0 is down). Keep the
  notice and try again later.
- After `account_with`, look the ID up in the product's own table, and
  tell the person who typed one thing for "no such account" and "not one
  of ours".
- Never store or log either answer beside the other.
- Lookups go one a second, 200 a day for each product
  ([limits](../account_worker/README.md#looking-up-an-email)), so send
  notices from a job, a few at a time.

## Development

```bash
mise run ci   # fmt, clippy, tests, and clippy and builds for wasm32
```
