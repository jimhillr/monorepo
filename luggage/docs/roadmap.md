# Luggage roadmap

What luggage is heading toward and what must be true first. Work items
are issue files in [../issues/](../issues/); this page only orders them.
Luggage is **off hold for phases 0 and 1 only**, at low priority behind
Bear Down and Blue Eel (Jim, 2026-12-08). Everything after phase 1 waits
until Jim says so.

## Product roadmap

### Now

- Phases 0 and 1: a sealed closet on one locker that a stand-alone tool
  can open. No vendor, no money and no real data needed.
- The [product definition](product.md),
  [requirements](requirements.md), [technical plan](plans/2026-12-architecture.md),
  [threat model](threat.md) and three [decisions](decisions/) are with Jim.

### Next, once Jim clears the later phases

- Many lockers: mirror, one-click move, homelab first (phase 2).

### Later

- Cookbook is the first of our products to keep its users' data in
  closets (phase 3; Jim, 2026-12-08).
- Bags: field-level, time-boxed handovers with signed terms, first to our
  own services (phases 4 and 5).
- Imports from the big vendors' exports (phase 6).
- Answers instead of data, and other stronger modes (phase 7).
- The long-term vision: own digital things again. Purchases as signed
  deeds that any player can check (phase 8, the final stage; Jim,
  2026-12-08).

## Technical roadmap

### Now

- Nothing. The prototype crate (Axum bellhop, SurrealDB closet) stays as
  it is.

### Next

- The byte-level format as a public spec with test vectors, the pure-Rust
  post-quantum crates approved by the risk domain, and the public review
  opened ([phase 0](../issues/architecture-phase-0-format-and-review.md)).
- The crate split into `luggage_cube`, `luggage_seal`, `luggage_locker`
  and `luggage_closet`; SurrealDB removed.

### Later

- The bellhop as a library with a thin Worker, and its small runtime
  database by its own decision.
- Signed, reproducible builds for the closet app.
