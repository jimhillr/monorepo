# access: user guide

## Who it's for

Developers of our products. The people who see it are a product's admin, in
the product itself, and Jim, in pane.

## Getting started

Every product with something for its admin to answer has an **Inbox**: one
page, first in the admin's pages, with **Privacy requests**, **Support
requests**, **Feedback** and **Access requests**, in that order. Each says
how many wait and opens its own page. pane shows how many wait in each
product, and a button to that product's Inbox, never what they say.

## How to ...

### Answer the counts from a product's API Worker

Add the crate by path to the Worker:

```toml
access_admin_area = { path = "../../access/admin_area" }
```

Count what waits in the product's own database into an `Attention`. Leave
out an inbox the product doesn't have yet. Then export it as a Workers RPC
method, so only a Worker bound to this one can call it:

```rust,ignore
#[wasm_bindgen]
pub async fn attention() -> Result<String, JsValue> { /* the JSON */ }
```

Never give it a public route. Blue Eel's is
[`src/rpc.rs`](../../../sparkhill/blue_eel_manage_worker/src/rpc.rs).

### Show the Inbox in the app

Add the crate with `ui`, and mount the page for the admin only:

```rust,ignore
AdminInbox {
    product: "Blue Eel",
    places: vec![Place { inbox: Inbox::Access, href: "/experts".into() }],
    attention,
    on_open: move |inbox| { /* the app's router opens that inbox */ },
}
```

`attention` is `None` until the counts are read; the page lists the inboxes
without numbers until then.

### Show the product in pane

Bind the product's API Worker in `pane/cloudflare/wrangler.toml` and add the
product to `pane/model/src/products.rs`.

## Getting help

Ask in the project's Claude thread, or add an issue file to
[`access/issues/`](../../issues/).
