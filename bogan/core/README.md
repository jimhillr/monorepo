# bogan_core

Bogan's listing schema, as a Rust library: the listing and seller files in
[`../listings/`](../listings/), the rules a listing must meet before it is
published, and its transparency summary. The design is in the
[product brief](../docs/plans/2026-11-product-brief.md) and what it
promises in [requirements.md](../docs/requirements.md).

| Module | What it does |
| --- | --- |
| `schema` | Parses `listings/<seller>/seller.toml` and `listings/<seller>/<id>.toml`. |
| `rules` | One check per requirement: a named maker (BOGN-001), no hidden hops (BOGN-002), the record each evidence level needs (BOGN-003), a buy link (BOGN-006). |
| `summary` | The transparency summary: counts of hops, backed hops and unknown hops, and the making hop's level, never a score (BOGN-004). |
| `folder` | Checks the whole `listings/` folder: one folder per seller, its `seller.toml` with consent, and no file but listings and the photos they name, so proof is never committed (BOGN-007). |

`cargo test` (and so `mise run ci` in `bogan/`) checks every committed
listing (`tests/listings.rs`), so a broken listing fails CI before it can be
published. How to write a listing is in
[the curator's checklist](../docs/curation.md).
