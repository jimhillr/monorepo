# Uptime, failure domains and recovery

Jim, 2026-11-29: "we should also begin thinking about how we ensure general uptime reliablity for everything we run. How do we handle regions, data center segmentation etc?" <!-- spellchecker:disable-line -->

These are the reliability domain's rules for that (REL-2xx). The vendor rules are in [vendor-redundancy.md](vendor-redundancy.md) (REL-1xx). Jim set the class A and B uptime targets on 2026-11-29 (decision card: "A 99.9%, B 99.5%"); only he changes them, and a change to one is a change to a requirement.

## Who does what

| Domain | Owns |
| --- | --- |
| **reliability** | The targets, the vendor register and its three seats, the failure-domain map, backups and restores, the drill calendar, and review of designs against all of them (`reliability-reviewer`, Jim for now) |
| **deploy** | Putting a change live safely: seat by seat, zero-downtime rules, rollback and pins ([deploy decision 0001](../../deploy/docs/decisions/0001-deploy-domain.md)) |
| **operate** | Seeing and reacting: probes, logs, alerts, paging and incidents. It measures uptime against the targets and reports how much of each budget is left |
| **forge, secrets, infra and each product** | Building and running their own seats to this standard |

Backups and restores are [reliability decision 0003](decisions/0003-backups-and-disaster-recovery.md) (was repo-wide 0030), with its [inventory](backups/inventory.md): recovering from a loss is one part of staying up.

## REL-201 Every service has a reliability class

| Class | Meaning | Examples | Uptime target a month | Time to recover | Data we may lose |
| --- | --- | --- | --- | --- | --- |
| **A** | End users feel it | A product's site and its data, sign-in, DNS | 99.9% (about 43 minutes down) | 1 hour | 24 hours now, 5 minutes once a follower exists |
| **B** | Our own work stops | Forges, CI, the gate, deploy, pane, secrets, IaC | 99.5% (about 3.6 hours down) | 4 hours | None for git `main`; 24 hours for the rest |
| **C** | We lose convenience or history | Analytics, review decks, the tech radar picture | None | 1 week | Accepted |

- A project's class goes in its `docs/project.toml` as `reliability_class`, and a service inside a project can state its own.
- An incubating product at `<name>.jimhillr.com` is class A for whatever it promises its users. "Stability" in the [promotion gates](../../standards/docs/product-lifecycle.md) is meeting its class A target for 90 days.
- No free plan comes with an uptime promise from the vendor. A 99.9% target on free plans is met by having a second seat, not by trusting one vendor.

## REL-202 The target is a budget

The time a service may be down in a month is its budget. Operate measures it from outside. When a service has spent its budget, the next issues its project works are reliability issues, through the same loop as evals: a missed target becomes a `FIX` issue file in the project's issues folder. Nobody is paged for a budget; paging is for an outage happening now.

## REL-203 The watcher doesn't fail with what it watches

Uptime is measured by probes of `/livez` and `/readyz` (deploy decision 0002) from at least two vendors, and neither is the vendor that hosts the service. A Worker that watches Workers doesn't count on its own.

## REL-204 Know what fails together

A failure domain is a set of things that go down together. Every service lists, in its register row or its plan, which of these it survives.

| # | Failure domain | Example | How likely for us (our estimate) | What covers it |
| --- | --- | --- | --- | --- |
| 1 | One machine or process | A Worker isolate dies, a Flux node drops | Constant | The vendor. Workers run everywhere at once; FluxCloud keeps at least 3 instances |
| 2 | One data center | A Cloudflare location goes offline | Monthly, somewhere | The vendor reroutes stateless traffic. State with one home (a D1 primary, a Durable Object) waits for the vendor to bring it back |
| 3 | One region | A regional outage, or a legal block | Rare | Stateless: the vendor. State: a second seat (see REL-205) |
| 4 | One account | Suspension, a billing lock, a leaked credential, a quota hit | **Already happened** (GitHub, 2026-11-28) | A second seat at a different company. Backups in a separate account. Write budgets and free-tier guards so we don't trip limits |
| 5 | One vendor | A company-wide outage, a price rise, a free plan removed, new terms | Yearly | A second SaaS seat on, the self-hosted seat ready |
| 6 | Us | A bad deploy, a bad setting, deleted data, a wrong IaC apply | The most likely of all | Seats don't help: we would push the same mistake to all of them. Seat-by-seat rollout, zero-downtime rules, rollback and pins (deploy), locked backups (REL-207), second approval for credentials |
| 7 | Shared roots | DNS, the DNS name's registration, the gate coordinator, Claude Code, and Jim as the only person | Rare, and the worst | Each is a row in the register with its own plan. Recovery codes and the account recovery runbook cover Jim's accounts |

Rows 4 and 6 are where we have been hurt and where the first work goes.

## REL-205 Regions: a second vendor before a second region

- **Stateless things have no region.** Workers, Pages and DNS answer from everywhere. We don't choose regions for them and don't need to.
- **State has a home, and the register says where.** A D1 database has one primary region; a Durable Object stays where it was created; an Auth0 tenant and a PostHog project each sit in one region. Each row that holds data names its home.
- **The default home is eastern North America**, close to our users today. Set it with a location hint when a database or object is created, because it can't be moved later.
- **Read from everywhere where it's free.** D1 creates read replicas in every region at no extra cost when a Worker uses the Sessions API, so new D1 code uses it.
- **Jurisdiction is a risk-domain rule, not a reliability one.** If a product ever has to keep end-user data inside one legal area, the risk domain says so and reliability picks seats inside it.
- **We don't buy a second region inside one vendor.** It would cover failure domain 3 and nothing else. A second seat at another company covers 3, 4 and 5 at once, usually for less. A second region inside one vendor is worth it only when a service's own traffic needs it for speed, which the performance domain decides.
- **Self-hosted seats spread out too.** A FluxCloud app runs on at least 3 independent nodes, and it is pinned to more than one continent where the price allows. Once we own nodes, at least one copy stays on the wider network, so that our one site isn't the only place it runs (forge decision 0002).

## REL-206 Staying up through a change

Most outages are our own changes (failure domain 6). Deploy's rules already cover one seat: versions N and N-1 both work, a failed smoke test rolls back and pins. Reliability adds one rule: a change goes to one seat, is verified there, and only then goes to the next, so that there is always a seat on the last good version.

## REL-207 Recovering from a loss

- Every piece of data has a row in the backups inventory with its class, where its copies are and how it is restored.
- Class A and B data has at least two copies at two companies, one of them locked against deletion for its retention period.
- A restore is tested on a schedule: a weekly restore drill for backups, and a quarterly drill that turns on a `ready` seat (REL-108).
- Each row of the table below has a runbook once its seats exist, written with the operate domain's incident process.
- A PR that adds a stateful resource (a D1 database, a KV namespace, a data branch, a vendor that keeps user data) adds its row to the [backups inventory](backups/inventory.md) in the same PR, and any export of data that isn't already public is encrypted before it leaves the runner, because the repo and its artifacts are public ([decision 0003](decisions/0003-backups-and-disaster-recovery.md)).

| What is lost | Until its seats exist | With its seats |
| --- | --- | --- |
| A forge account | Work moves to the other forge (done once already) | The same, with no hand steps |
| The Cloudflare account, or Cloudflare itself | Every site and service is down, and merges stop. Restore is by hand from the repo and IaC to a new account, which takes days | Sites: DNS points at SaaS B within the hour. Services: the standby takes over by a switch |
| A database | Restore from last night's encrypted export | Promote the follower |
| A bad deploy | Automatic rollback and a pin | The same, and the other seat never got the change |
| The Auth0 tenant | Nobody can sign in. Rebuild from `infra`; users sign up again | Sign-in continues on the second issuer |
| The DNS name | Everything is unreachable under that name | No second seat exists. Locks, auto-renew and recovery codes are the defense |
| Jim's access to an account | Recovery codes | The same |

## REL-208 Drills and reviews

- A calendar in this project lists every drill: what is switched or restored, when, and how long it took last time.
- Once a year there is a tabletop walk-through of "the Cloudflare account is gone", the worst case in the table.
- A deep project review ([the weekly skill](../../.agents/skills/deep-project-review/SKILL.md)) reports the project's class, the budget it spent and the state of its seats.
