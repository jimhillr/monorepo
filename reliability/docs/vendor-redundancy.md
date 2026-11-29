# Vendor redundancy: two SaaS seats and one self-hosted seat

Jim, 2026-11-29: "every domain requiring a SaaS vendor should be designed to work with multiple vendors (2 SaaS and one self-hosted) and then pane should have the ability to activate or de-activate vendors. They should all work in parallel like the forge design. This is aspirational and cost is a significant consideration, but in some cases having two vendors increases our cost headroom such as with the forges. The self-hosted will almost always cost more than SaaS vendors, but having it already designed and ready to turn on will be very helpful if a SaaS decides to up their costs or remove free tiers."

This is the standard that follows from that. The decision is [reliability 0002](decisions/0002-two-saas-one-self-hosted.md), the register of every dependency is [vendors.md](vendors.md), and the model it copies is the forge's [two forges, no primary](../../forge/docs/plans/2026-11-two-forges-no-primary.md) plan.

It is aspirational. Every dependency is **designed** for three seats; how far each seat is built depends on the dependency's reliability class and on cost ([uptime.md](uptime.md)).

## Words

| Word | Means |
| --- | --- |
| **Vendor dependency** | One job an outside vendor does for us, such as git hosting, static site hosting or sign-in. Exactly one domain owns it. A domain can own several. |
| **Port** | The one interface our code uses for that job: an open protocol where one exists (git, OIDC, the S3 API, OTLP, SQL), otherwise a Rust trait the owning domain defines. |
| **Adapter** | The code and IaC that connect one vendor to the port. |
| **Seat** | A place for one vendor behind a port. Every dependency has three: **SaaS A**, **SaaS B** and **self-hosted**. |
| **Seat state** | How far a seat is built: `named`, `designed`, `ready` or `on` (see REL-104). |
| **Switch** | The setting, changed in pane and never in git, that turns a `ready` seat on or an `on` seat off. |
| **Shape** | How the seats of one dependency run in parallel (see REL-105). |

## Rules

### REL-101 Every vendor dependency is in the register

Each one has a row in [vendors.md](vendors.md): its owning domain, its reliability class, its port, its shape, and the vendor and state of each of its three seats. A change that adds a vendor, or a new job for a vendor we already use, adds or updates the row in the same change. A check, `chores vendors check`, will hold the register to the tech radar so that every vendor blip in Adopt or Trial appears in at least one row ([issue](issues/vendors-register-check.md)).

### REL-102 Code reaches a vendor only through its port

- Prefer an open protocol as the port. Git made two forges possible, and OIDC, the S3 API, OTLP and SQL do the same for sign-in, object storage, telemetry and data.
- Where there is no protocol, the owning domain defines a Rust trait in a shared-plane or project library, and each vendor gets an adapter in its own module. No vendor's types, ids or error codes appear outside its adapter.
- IaC follows the same split: one definition of what we want, rendered for each vendor, like `chores forge render` does for CI.
- A feature only one vendor has is used only when losing it is acceptable. The register says so, as it does for CodeQL on GitHub.

### REL-103 Three seats, with nothing shared between them

- **SaaS A and SaaS B** are different companies, and SaaS B does not run on SaaS A. A git host built on Cloudflare is not a second seat for anything else we run on Cloudflare.
- **Self-hosted** is software we run ourselves: on FluxCloud now, our own FluxNodes later, and an Oxide rack in the ten-year plan ([forge decision 0002](../../forge/docs/decisions/0002-hosting-direction-flux-oxide.md)). Open source, or our own Rust.
- Never Azure or AWS, in any seat.
- For SaaS B, reach first for a vendor we already use. GitLab Pages or GitHub Pages can be the second seat for static hosting without adding a vendor.
- Filling a seat with a new vendor still needs Jim's sign-off under the vendor rule in AGENTS.md. A name in the register is a candidate, not an approval, and its radar blip sits in Assess.

### REL-104 Seat states

| State | What exists | What it costs to hold |
| --- | --- | --- |
| `named` | A candidate, with its price now, at 5x and at 100x, and what a switch to it would take | Nothing |
| `designed` | The port exists in our code. The adapter and its IaC are designed in a plan, with the data path in and out | Build effort for the port only |
| `ready` | The adapter and IaC are built, the seat passes the port's conformance suite in a sandbox, and its last drill worked. It is off | The sandbox, and the conformance runs |
| `on` | Serving in production, in parallel with the other seats that are on | The vendor's price, inside its cap |

A seat falls back from `ready` to `designed` when its conformance suite has failed for 7 days, the rule forge decision 0002 already uses for Flux.

### REL-105 Seats run in parallel, in one of three shapes

Every dependency names its shape. All three come from the forge design.

| Shape | How it works | Fits |
| --- | --- | --- |
| **All serve** | Every seat that is on gets the same content-addressed input and serves it. Nothing to reconcile. | Static sites by commit SHA, backup copies, telemetry sent to several places, DNS zones rendered from one definition |
| **One decides, all carry** | One serializer puts writes in order and produces a result that is identical everywhere. Every seat that is on gets that result. A seat that was down catches up from the ledger before it serves again. | Git `main` on two forges, a database with followers, IaC state |
| **Accept any** | Each seat issues its own proofs, and our code accepts a proof from any seat that is on. | Sign-in tokens from more than one issuer, CI results by head SHA from either forge |

Each row in the register also says:

- **What makes results the same everywhere.** A commit SHA, a content hash, or our own id. Never a vendor's id as the primary key: users are keyed by our user id with each vendor's `sub` linked to it, and artifacts by SHA.
- **How a seat catches up** after it was off or down, and how long that may take.
- **What happens when the serializer is down**, for the second shape. The default is to fail closed, as merges do when Cloudflare is down: writes pause and nothing diverges.

"In parallel" does not mean two writers. A system of record has one writer at a time, and the second shape is how it still runs on every seat.

### REL-106 Seats are switched in pane

- **Where.** Pane holds every switch, on one Vendors page: the dev plane's, the shared plane's and each product's (Jim, 2026-11-29, decision card: "Accept, all switches in pane"). Vendors are an engineering choice, so they are Jim's to switch as developer, not an app manager's. When a product moves to its own company, its switches move to its own management app with it.
- **No git change.** Turning a seat on or off is a setting, like a mode in decision 0018. The page keeps a history of who changed what and when.
- **Each service holds its own switch state.** The owning service, a product's included, stores which seats are on and exposes an authenticated admin endpoint. Pane only calls it, which is the dev plane calling into another plane and is allowed. There is no shared switch service, which would be a new shared-plane service and a single thing everything depends on. A product service never calls pane at runtime, so a product keeps running on its last switch state when pane is down ([planes rule 4](../../standards/docs/planes.md)).
- **Guards.** The switch refuses to turn on a seat that isn't `ready`, and refuses to turn off the last seat that is on. Turning on a seat that costs money shows its monthly price and cap and needs Jim.
- **Health is separate from the switch.** The switch says a seat may be used. Health says it is being used now. A seat that fails its checks is skipped on its own and used again when it recovers, the way the gate coordinator treats a forge as down after 3 failures in 5 minutes.
- **A way in when pane is down.** `chores vendors set` calls the same admin endpoints, so a Cloudflare outage that takes pane with it doesn't remove the switch.

```mermaid
flowchart LR
  J[Jim] --> P[pane: Vendors page]
  J -. pane is down .-> C[chores vendors set]
  P --> A1[admin endpoint of the owning service]
  C --> A1
  A1 --> S[(that service's own switch state)]
  S --> PORT[port]
  PORT --> SA[SaaS A adapter: on]
  PORT --> SB[SaaS B adapter: on]
  PORT -.-> SH[self-hosted adapter: ready, off]
  H[health checks] --> PORT
```

### REL-107 Cost decides which seats are on

- Every seat has its price now, at 5x and at 100x our usage, a hard cap, and how close it would run to its free limits ([free-tiers.md](../../standards/docs/free-tiers.md)).
- A SaaS B seat is turned on when it is free, or when it buys headroom, as the second forge does for CI minutes and write budgets.
- The self-hosted seat is off by default. Its row lists the triggers that turn it on: a vendor raises its price or removes its free plan, an account is suspended or limited, an outage runs past the class's time to recover, or the SaaS price passes the self-hosted price at our scale.
- Only actual spend goes in the financial ledger. A seat that is off costs nothing there.

### REL-108 A seat is proven by conformance and drills

- Each port has one conformance suite, and every seat at `ready` or `on` runs it weekly and after any change to its adapter. The forge's `forge conformance` is the model.
- Each `ready` seat is turned on in a sandbox once a quarter, used for real, and turned off again. The drill record says how long the switch took.
- A change rolls out seat by seat, never to every seat at once, so that our own mistake doesn't take all of them down together. Deploy owns that order.

### REL-109 Data can always leave

Every dependency that holds data has an export in an open format and a tested import into each other seat. The catch-up path of REL-105 is that import, so the migration path is exercised every time a seat catches up.

### REL-110 What may run on hardware we don't control

FluxCloud's shared nodes are other people's machines. No secret and no end-user data goes on them unless it is encrypted before it leaves us, so that the node holds only ciphertext ([secrets stance](../../secrets/docs/stance.md), forge decision 0002). So the self-hosted seat for sign-in, service data and secrets stays at `designed` until we run our own nodes. Self-hosted seats for public content, encrypted backups, git and probes can be `ready` on FluxCloud today.

### REL-111 How far to build, by reliability class

| Class ([uptime.md](uptime.md)) | SaaS A | SaaS B | Self-hosted |
| --- | --- | --- | --- |
| A: end users feel it | `on` | `ready`, and `on` when free | `designed`, and `ready` when it holds no secret or user data |
| B: our own work stops | `on` | `ready` when free, otherwise `designed` | `designed` |
| C: we lose convenience or history | `on` | `named` | `named` |

These are targets to work towards through issue files, not gates on today's services.

### REL-112 Exceptions are written down

Some seats can't exist: a DNS name lives at one registrar, nobody can self-host a payment network, and a data vendor's data is theirs. The register says so in the seat, with the reason and what we do instead (a transfer plan, a cache, an export).

### REL-113 A new design shows its seats

A plan or decision that adds a vendor dependency fills in its register row, with all three seats at least `named`, its shape, and the cost of each seat now, at 5x and at 100x. The `reliability-reviewer` role (Jim for now) reviews it.

## How this sits with "fewest vendors"

The vendor rule in AGENTS.md still holds: cost first, then as few vendors as possible. This standard changes what "as few as possible" means for a job that needs an outside vendor. The floor is two SaaS seats designed, with the second one filled by a vendor we already use wherever that works, and no third SaaS for the same job.
