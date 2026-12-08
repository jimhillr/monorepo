# 0001. A reliability domain

- Status: Accepted (Jim, 2026-11-29 19:22 UTC, chose "New reliability domain" on the decision card "Choose which domain owns uptime targets, regions, vendor redundancy and disaster recovery")
- Date: 2026-11-29
- Deciders: Jim
- Number: project-local, like forge/docs/decisions
- Rules: [vendor-redundancy.md](../vendor-redundancy.md), [uptime.md](../uptime.md)

## Context

Jim, 2026-11-29, after adopting the two-forge design: "we should also begin thinking about how we ensure general uptime reliablity for everything we run. How do we handle regions, data center segmentation etc? That is probably some combination of deploy and operate or disaster recovery or maybe a new reliability domain... up to you to figure that out for now." <!-- spellchecker:disable-line -->

Three domains already touch this, and none owns it:

- **Deploy** ends at "live and verified". It makes one change safe. It doesn't say how long a service may be down or where its second copy lives.
- **Operate** starts after that: it watches, pages and runs incidents. It reacts to failures; it doesn't design them out.
- **Backups** (decision 0030, parked then; now [decision 0003](0003-backups-and-disaster-recovery.md)) covers recovering data after a loss, which is one failure among several.

Uptime targets, vendor seats, regions and drills are design rules that the other three then meet. Without an owner they were being decided one project at a time: the forge made its own two-vendor design, deploy made its own lease design, and backups picked its own storage.

## Decision

1. **New project `reliability`**, in the dev plane, kind tooling, docs-only for now. Mission: "Nothing we run depends on one vendor, one account or one place, and we know how long anything can be down before it matters."
2. **It owns:**
   - the reliability classes and their targets (uptime, time to recover, data we may lose);
   - the vendor register and the two SaaS seats plus one self-hosted seat standard ([decision 0002](0002-two-saas-one-self-hosted.md));
   - the failure-domain map, including where every piece of state has its home;
   - backups and restores: the parked backups project lands here when it resumes, and its rules become part of REL-2xx;
   - the drill calendar.
3. **It doesn't own** deploys and rollbacks (deploy), or probes, paging and incidents (operate). Operate measures uptime against reliability's targets. Each owning domain builds and runs its own seats.
4. **A `reliability-reviewer` role**, held by Jim for now like every reviewer role (decision 0019), reviews a plan or decision that adds a vendor dependency or a service that holds state. Adding the role to `standards/reviewers.toml` is its own change, because that file is in the minting domain.
5. **Rule IDs are REL-1xx** (vendors) **and REL-2xx** (uptime, failure domains, recovery). Checks come later as `chores` commands, one issue each.

## Alternatives considered

| Option | Why not |
| --- | --- |
| Put it in operate | Operate is on-call work. Design rules would sit with the people reacting to failures, and reviews of new designs aren't its job. |
| Split it across deploy and operate, with the vendor standard in `standards/` | No single owner for a target that spans both, and "docs live in their domains" keeps it out of `standards/`. |
| Grow backups into disaster recovery | Recovery from a loss is narrower than staying up. Vendor seats and regions don't fit under it. |

## Cost

| | Now | 5x | 100x |
| --- | --- | --- | --- |
| Money | $0: it is files | $0 | $0 |
| Free limits | None used | None | None |
| Build effort | About 1 thread day for these docs, counted against the Claude Code budget | The same | The same |

What the seats themselves cost is in [vendors.md](../vendors.md), and each is its own decision.

## Downsides

- One more domain and reviewer role, when all roles are Jim. Until there are more people the review is a checklist he applies, not a second person.
- It overlaps with deploy and operate at the edges (seat-by-seat rollout, probes). The table in [uptime.md](../uptime.md) says who owns what, and it will need adjusting as those domains land their own decisions.
- Backups is parked on a closed GitHub PR. Until it resumes, REL-207 points at a plan that isn't in the repo.
