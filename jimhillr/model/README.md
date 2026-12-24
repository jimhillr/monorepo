# jimhillr_model

The dev plane's shared vocabulary as Rust types
([decision 0001](../docs/decisions/0001-dev-plane-data-model.md)). `chores`,
pane and the forge gate depend on it by path instead of matching strings.

- **Enums** (closed sets): `Plane`, `Kind`, `Domain`, `ReviewDomain`. Each
  implements `Concept`: a stable id for files, a one-line meaning,
  `Display`, `FromStr` and serde as the id. An unknown id is an error that
  lists the valid ones.
- **Checked types** (open sets): `ProjectName` and `Project`, loaded from
  `standards/reviewers.toml` with `projects_from_reviewers`, and
  `DecisionId` ("deploy 0001").
- **A product's identity**: `Product`, read from its project's
  `docs/product.toml` with `Product::parse`
  ([format](../../standards/docs/product-identity.md)).

The list of every value is [docs/concepts.md](../docs/concepts.md),
generated from the enums:

```bash
cargo run -p jimhillr_model -- concepts --write   # rewrite the page
cargo run -p jimhillr_model -- concepts --check   # exit 1 if it is stale
```

`cargo test` fails when the page is stale, when `standards/reviewers.toml`
uses a plane or review role the enums don't have (or the other way
round), and when a decision record's file name isn't a valid id.
