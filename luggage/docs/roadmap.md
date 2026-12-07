# Luggage roadmap

What luggage is heading toward and what must be true first. Work items
are issue files in [../issues/](../issues/); this page only orders them.
Luggage is **on hold** for building
([issues/README.md](../../issues/README.md)). The design below is
proposed and waiting on Jim.

## Product roadmap

### Now

- Nothing is being built. The [product definition](product.md),
  [requirements](requirements.md), [technical plan](plans/2026-12-architecture.md),
  [threat model](threat.md) and three [decisions](decisions/) are with Jim.

### Next, once Jim takes it off hold

- A sealed closet on one locker that a stand-alone tool can open
  (phases 0 and 1). No vendor, no money and no real data needed.
- Many lockers: mirror, one-click move, homelab first (phase 2).

### Later

- One of our own products keeps its users' data in closets (phase 3).
- Bags: field-level, time-boxed handovers with signed terms, first to our
  own services (phases 4 and 5).
- Imports from the big vendors' exports (phase 6).
- Answers instead of data, and other stronger modes (phase 7).

## Technical roadmap

### Now

- Nothing. The prototype crate (Axum bellhop, SurrealDB closet) stays as
  it is.

### Next

- The byte-level format as a public spec with test vectors, the pure-Rust
  post-quantum crates approved by the risk domain, and an outside review
  arranged ([phase 0](../issues/architecture-phase-0-format-and-review.md)).
- The crate split into `luggage_cube`, `luggage_seal`, `luggage_locker`
  and `luggage_closet`; SurrealDB removed.

### Later

- The bellhop as a library with a thin Worker, and its small runtime
  database by its own decision.
- Signed, reproducible builds for the closet app.
