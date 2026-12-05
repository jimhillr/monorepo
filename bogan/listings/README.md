# Bogan listings

Bogan's catalog as committed files, checked by `bogan/core` in
`mise run ci` (`core/tests/listings.rs`). Every listing here today is a
**sample**: `example = true` and an `example-` id. The sellers and
businesses in them are made up, and their links use the reserved
`.example` domain. Real sellers arrive in phase 3 of the
[product brief](../docs/plans/2026-11-product-brief.md).

## Layout

```text
listings/
  <seller-id>/
    seller.toml        who the seller is, and when they agreed to publish it
    <listing-id>.toml  one item and its chain of hops
    <photo>.jpg        only the photos a listing names
```

Nothing else may sit in a seller's folder (BOGN-007): proof such as an
invoice or certificate is described in its hop (`proof`, `checked`) and
never committed. The fields and rules are in
[core/src/schema.rs](../core/src/schema.rs) and
[core/src/rules.rs](../core/src/rules.rs); how a curator checks a listing
before it is merged is in [docs/curation.md](../docs/curation.md).
