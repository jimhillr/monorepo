# auth_sdk/account

`auth_sdk_account`: **Delete my account**, for every product
([decision 0008](../docs/decisions/0008-delete-my-account.md)). A library,
in two halves:

- `wire` (always): what the browser, a product's Worker and
  [the account service](../account_worker/README.md) say to each other.
- `product` (feature `product`): the product Worker's half, its delete
  handler.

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

## Development

```bash
mise run ci   # fmt, clippy, tests, and clippy and builds for wasm32
```
