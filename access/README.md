# access

The shared-plane library for running a product as its admin
([standards decision 0055](../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
items 8 and 10). Plane `shared`, kind `library`.

| Crate | What it is |
| --- | --- |
| [`admin_area`](admin_area/) | The **Inbox** page every product mounts for its admin, and `Attention`, the counts-only answer that tells pane something there needs its admin |

Who may do what inside a product (access levels, the admin role and its
pages) is still in [`auth_sdk`](../auth_sdk/README.md) and moves here once
admin roles in the app lands (decision 0055 item 10).

## The rule

A product answers **numbers and one date**, and nothing else: never a name,
an address or what someone wrote. `Attention` refuses any other field on
both ends, and a test fails one. The requests themselves stay in the
product's own database and open only in the product, for its admin.

How to mount both is in the [user guide](docs/user/README.md).

## Develop

```bash
mise run ci     # fmt, clippy (host and wasm32, with and without ui), build, tests
mise run test   # tests only
```
