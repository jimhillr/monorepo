# 0002. Two SaaS seats and one self-hosted seat for every vendor dependency

- Status: Accepted (Jim, 2026-11-29 19:34 UTC, chose "Accept, all switches in pane" on the decision card "Accept the two SaaS plus one self-hosted vendor standard (reliability decision 0002)?")
- Date: 2026-11-29
- Deciders: Jim
- Number: project-local
- Standard: [vendor-redundancy.md](../vendor-redundancy.md). Register: [vendors.md](../vendors.md). Plan: [vendor seats and uptime](../plans/2026-11-vendor-seats-and-uptime.md)
- Builds on: the forge's [two forges, no primary](../../../forge/docs/plans/2026-11-two-forges-no-primary.md), [forge decision 0002](../../../forge/docs/decisions/0002-hosting-direction-flux-oxide.md) (Flux now, Oxide later), [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md) (settings changed in an app, not git)

## Context

Jim, 2026-11-29: "After doing this exercise, I think we should set a standard that every domain requiring a SaaS vendor should be designed to work with multiple vendors (2 SaaS and one self-hosted) and then pane should have the ability to activate or de-activate vendors. They should all work in parallel like the forge design. This is aspirational and cost is a significant consideration, but in some cases having two vendors increases our cost headroom such as with the forges. The self-hosted will almost always cost more than SaaS vendors, but having it already designed and ready to turn on will be very helpful if a SaaS decides to up their costs or remove free tiers."

The exercise was the forge. One account suspension on 2026-11-28 stopped all work, and what fixed it was a second vendor behind a protocol both speak, with our own code making every decision. The same weakness exists everywhere else: all hosting, compute, data, DNS and the merge coordinator are on one Cloudflare account, and all sign-in is on one Auth0 tenant.

## Decision

1. **Every vendor dependency is designed for three seats:** SaaS A, SaaS B at a different company, and a self-hosted option, behind one port. The rules are REL-101 to REL-113.
2. **Seats run in parallel in one of three shapes** taken from the forge design: all serve, one decides and all carry, or accept any. A system of record still has one writer.
3. **Seats are switched on and off in pane, without a git change.** Pane holds every switch, for the dev plane, the shared plane and each product (Jim chose this over a switch in each product's management app). Each owning service keeps its own switch state and pane only calls it, so there is no new shared service, no product calls pane at runtime, and a product keeps its last state when pane is down.
4. **Cost decides what is on.** A second SaaS seat is on when it is free or buys headroom. The self-hosted seat is designed, priced and off, with written triggers for turning it on.
5. **How far each seat is built follows the reliability class** (REL-111). Class C dependencies only name their seats.
6. **No secret and no end-user data on hardware we don't control**, so some self-hosted seats wait for our own nodes (REL-110).
7. **Exceptions are written in the register**, where a seat can't exist.
8. **The vendor rule stays.** A candidate in the register is not approved until Jim signs it off, and a second seat uses a vendor we already have wherever that works.

## Alternatives considered

| Option | Why not |
| --- | --- |
| One vendor per job with good backups | It is today's design. Recovery from losing the Cloudflare account would take days, by hand. |
| Two SaaS seats, no self-hosted | Cheaper to design, but it leaves us exposed to both vendors changing price or terms, which is the case Jim named. |
| Self-hosted first | Costs more than free plans from day one, and needs our own hardware for anything holding secrets or user data. |
| A second region inside each vendor | Covers a regional outage only. The failures we have actually had were at the account level. |

## Cost

Designing seats costs build effort only. What turning them on costs is in the table at the end of [vendors.md](../vendors.md).

| | Now | 5x | 100x |
| --- | --- | --- | --- |
| The standard, the register and its check | $0 | $0 | $0 |
| Second SaaS seats on vendors we already use | $0 | $0 | $0, watching GitLab CI minutes |
| Self-hosted seats that can run on FluxCloud, if turned on | About $10 to $15 a month | About $30 to $60 a month | Our own nodes |
| Build effort | About 13 to 18 thread days over the plan's phases, against the $25 a month Claude Code budget | The same | The same |

## Downsides

- More to build and keep working. A seat that is never exercised stops working, which is why REL-108 makes conformance and drills the test of `ready`.
- The lowest common feature set. Using only what every seat can do means giving up some vendor features, or accepting their loss on a switch.
- It adds vendors, against "fewest vendors". The standard limits that to two SaaS per job and prefers vendors we already use.
- Seats don't protect us from our own mistakes, which reach every seat. Seat-by-seat rollout (REL-206) is the answer, and it is deploy's to build.
- Every product's vendor switches are in pane, the dev plane's management app. That is simplest while Jim runs everything, and it is one more thing to move when a product becomes its own company.
- Some single points stay: the DNS name's registration, the gate coordinator's one serializer, and Jim.
