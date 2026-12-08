# luggage 0001. A closet sealed on the device, stored as immutable objects in lockers that only store

- Status: Proposed (waiting on Jim)
- Date: 2026-12-07
- Asked by: Jim (project thread, 2026-12-07: "one click to move your data
  from one vendor to another, sync to two vendors or even sync to a
  homelab and only to vendors as a backup", and "zero trust with vendors.
  They are just a storage solution and shouldn't be able to see my data
  nor interact with it at all, just store it.")
- Plan: [2026-12-architecture.md](../plans/2026-12-architecture.md)
- Builds on: [user trust](../../../standards/docs/user-trust.md),
  [vendor redundancy](../../../reliability/docs/vendor-redundancy.md),
  [0004](../../../standards/docs/decisions/0004-database-engine.md)
  (files before databases)
- Replaces: the SurrealDB closet in the current crate

## Context

Luggage's first two requirements are that no vendor holds a person
(LUGG-001 to LUGG-005) and that storage vendors see nothing and do nothing
but store (LUGG-101 to LUGG-107). The question is where a person's data and
keys live, and what a storage vendor is asked to do. Vendor register row
4 called luggage "typed, backend-agnostic persistence, SQL underneath";
this decision says what that means for end users' data. Our own
services' rows are the separate, smaller
[SQLite store port](../../../reliability/issues/sqlite-store-port.md).

## Decision (proposed)

1. **Data is sealed on the person's device, field by field, before it is
   stored anywhere.** Names, tags and the list of lockers are sealed too.
2. **Keys are held only by the person's devices** and a recovery kit. No
   server of ours, no vendor and no app maker can open or reset a closet.
3. **A locker is any store with four calls:** store, fetch, list, delete,
   on opaque names. Luggage depends on nothing else a vendor offers.
4. **A closet is a set of immutable, randomly named objects** (packs,
   signed log segments, index snapshots, a keyring), in the manner of
   restic or Kopia. Devices write only their own objects and merge on
   read.
5. **Mirror, move and homelab-first are all "copy the objects a locker
   lacks".** Nothing is re-sealed when a person changes vendors.
6. **The format is public and versioned,** and a stand-alone open tool
   reads a closet from its objects and the recovery kit, with no service
   of ours.
7. **Lockers are the person's choice.** Any store they already have
   works, at no cost to us. We also offer a paid locker of our own (Jim,
   2026-12-08): the same four calls, sealed like any other so we can't
   read it, priced to cover its cost, never required and never the only
   locker we suggest. It needs its own cost decision before it is built
   ([issue](../../issues/our-own-locker.md)).
8. **Erasing is destroying a key,** so a vendor that keeps an object
   after "delete" keeps nothing readable.

## Options

Money is ours a month; a person's own storage is theirs. Effort is Claude
Code sessions to a first working version.

| Option | What | Vendor can read? | Move in one click? | Money now / 5x / 100x | Effort |
| --- | --- | --- | --- | --- | --- |
| A. A personal data server the person picks (Solid's model) | A server per person stores plain data and applies access rules | Yes: the host reads everything | Between hosts that run the same server | $0 / hosting for whoever runs the servers / the same, larger | 15 to 20, on an existing server |
| B. Our own end-to-end encrypted service on a hosted database | Devices seal; our Worker and D1 store and sync | No | No: everything depends on our service and its database | $0 / $0 / storage and requests past the free plans, roughly $7,500 for 500 TB plus compute | 15 to 20 |
| **C. Sealed immutable objects on any dumb store (recommended)** | This decision | No | Yes: copy objects | $0 / $0 / $0 (the bellhop's cost is in decision 0002) | 25 to 35 |
| D. Device to device only | No vendors: a person's devices sync with each other | Nothing to read | Nothing to move | $0 / $0 / $0 | 20 to 25 |

A fails the second requirement outright. B meets it and fails the first:
it makes us the single vendor. D meets both but loses "vendors as a
backup", and most people have no second always-on device. C is D with
lockers added as devices that can't read, and it is the only option
where the vendor rule (two SaaS seats and one self-hosted) is the
person's own setting.

## Consequences

- SurrealDB leaves luggage. A local SQLite file is allowed as a cache on
  the device, never as the format.
- Vendor register row 4 should say: the SQLite store port for our own
  services' rows, and luggage for end users' data, as the
  [store issue](../../../reliability/issues/sqlite-store-port.md) already
  plans to record.
- Search, filtering and merging happen on the device.
- Every product that adopts luggage stops holding its users' data on its
  own servers for the parts that move into closets, which lowers what
  that product must secure and pay for.
- The crate splits into the small crates the plan lists.

## Downsides

- **No reset.** Losing every device and the recovery kit loses the
  closet. See the
  [threat model](../threat.md#the-person-loses-access).
- **More to build than B**, and the merge logic lives in every client.
- **A vendor still sees an account, total size and timing.**
- **Stores without locks make cleanup slow:** objects are retired first
  and deleted after a grace period.
- **Consumer drives have rate limits and odd semantics,** so each needs
  its own adapter and conformance run.
- **"Latest change wins" per compartment can drop a concurrent edit.**

## Cost at scale

The decision itself adds no service. People's own lockers are their
cost. The table is bring-your-own; our own paid locker, which Jim added
on 2026-12-08, is priced in its own cost decision and would add up to
about $75 a month at 5x and $7,500 at 100x in storage, recovered in its
price.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27, none on luggage | $0 | None: nothing deployed | 25 to 35 sessions for phases 0 to 3 |
| 5x | 135, about 5 on luggage, about 1,000 people | $0 | None of ours; each person's locker has its own (R2 gives 10 GB free, for example) | About 1 session a month, plus 2 to 3 for each new adapter |
| 100x | 2,700, about 100 on luggage, about 100,000 people | $0 | None of ours | A standing actor, about 1 session a week |

The gate before real data is the free public review Jim chose
([plan, question 1](../plans/2026-12-architecture.md#questions-for-jim)).

## Questions for Jim

1. Accept C, with lockers as the person's own and no storage sold by us?
   **Answered (Jim, 2026-12-08): C, and also offer our own paid locker**
   as one option. Bring-your-own stays $0 to us at every scale. Our own
   locker costs about $0.015 a GB-month at R2's list price: about $75 a
   month at 5x and $7,500 at 100x if every person kept 5 GB with us, to
   be covered by its price. We had recommended selling none.
2. Accept "no reset by us" as the price of point 2? Recommended: yes,
   with the recovery checks in the plan. The alternative, a recovery key
   we hold, costs $0 and makes us a party that can open every closet.
