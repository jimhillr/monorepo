# Plan: compute the odds when a game goes final, in Bear Down's own Container

- Status: proposed (2026-12-19), for Jim's review; Jim approved Workers Paid for the Container seat (2026-12-19)
- Issue: [odds-compute-container-seat](../../issues/odds-compute-container-seat.md)
  (epic "Odds on events", phase 7)
- Decision: [0019](../decisions/0019-odds-computed-on-events-served-by-the-api.md)
  point 7, seat (b); builds on [0015](../decisions/0015-live-data-apart-from-the-simulation.md)
  (the live `Scoreboard`) and [0016](../decisions/0016-track-record-in-bear-downs-own-database.md)
  (Bear Down's own D1 database)
- Related: the [real-time plan](2026-12-real-time.md),
  [fast-guide-refresh](../../issues/fast-guide-refresh.md),
  [iam decision 0001](../../../iam/docs/decisions/0001-iam-domain.md),
  [vendor register row 23](../../../reliability/docs/vendors.md#23-compute-for-bear-downs-odds),
  [operate decision 0003](../../../operate/docs/decisions/0003-job-engine.md)
  (the job engine, which this is not)

## Goal

When a game goes final, the new odds reach fans within minutes, started
by Bear Down itself and not by a clock someone else keeps.

Today the start is the gap, not the work. A computation is about 80 CPU
seconds once it runs, but it starts only when GitHub runs
[bear-down-gameday.yml](../../../.github/workflows/bear-down-gameday.yml).
On 2026-12-13 GitHub started 1 of that workflow's 10 scheduled runs, 8
hours late, and GitHub documents that scheduled runs can be delayed or
dropped under load. Workers Paid has been on since 2026-12-15 (for
sign-in email), so a Cloudflare Container is now available to Bear Down
without a new plan.

## Design

The diagram shows one final, from the live feed to new odds in D1.

```mermaid
sequenceDiagram
    accTitle: Odds computed when a game goes final
    accDescr: The Scoreboard Durable Object hands a final to the Oddsmaker Durable Object, which starts the Container, gets back the guides computed from nflverse games.csv, checks them and writes them to D1 through its binding.
    participant S as Scoreboard DO<br/>(polls live scores)
    participant O as Oddsmaker DO<br/>(new, one instance)
    participant C as Container<br/>bear_down compute serve
    participant N as nflverse games.csv
    participant D as D1 jimhillr-bear-down
    S->>O: final(game) on a game's change to Final
    O->>O: add to pending, set alarm
    O->>D: read the current inputs key
    O->>C: start, then POST /compute {current, pending}
    C->>N: download games.csv
    C-->>O: {key, finals_seen, guides or none}
    O->>O: check the answer
    O->>D: batch: 32 rows, then make the key current
    O->>O: clear seen finals, alarm again if any are left
```

### 1. What starts it

The live Worker's `Scoreboard` Durable Object already sees every game's
state on each poll. When a poll moves a game to `Final` (whatever the
second source's check says, because the final only starts the run;
decision 0019 point 5), it sends `final` to a new Durable Object class,
`Oddsmaker`, with the game's nflverse id (`<season>_<week>_<away>_<home>`,
worked out from the season, week and teams the board already has).
There is one `Oddsmaker` (`id_from_name("odds")`), so finals that land
together are worked as one batch and two computations never run at once.

`Oddsmaker` keeps, in its own storage, the set of pending game ids and
when the first one arrived. It does nothing else on the hand-off, so the
`Scoreboard` poll stays fast.

### 2. Where it computes: in the Worker if it fits, else the Container

Jim, 2026-12-19: "Why can't we use worker for odd calculations?" On
Workers Paid it may fit, and it would be simpler (no image, no Containers
permission, no cold start), so phase 0 measures it before anything else
is built:

| Limit | Workers Paid | What a computation needs |
| --- | --- | --- |
| CPU per invocation | Up to 5 minutes (`limits.cpu_ms = 300000`), for a request or a Durable Object alarm | About 80 CPU seconds natively; a Worker has one thread and WebAssembly is slower, so about 2 to 3 minutes. Not measured |
| Memory | 128 MB per isolate | Not measured: 100,000 simulated seasons a team |
| Code | Rust compiled to `wasm32`; `bear_down_core` is plain Rust (csv, serde, toml) and already runs on one thread where it has none (`sim.rs`) | Not built for `wasm32` yet |
| Money | CPU past 30 million CPU-ms a month at $0.02 a million | About 30 computations of up to 180,000 ms: about 5.4 million, inside the allowance |

Phase 0 builds the guide computation for `wasm32` and times one full
computation of the 32 guides under `wrangler dev`, with its peak memory.
If it uses under 3 minutes of CPU (room under the 5-minute limit) and
under 100 MB, `Oddsmaker` computes in its own alarm, with no Container,
and the rest of this section is the fallback. The answer checks, the D1
write and the retry are the same either way. Otherwise, the Container:

The image holds one binary, `bear_down`, built in Push Main CI/CD from
the same `main` commit as the Worker, so the inputs key the Container
makes is the key the gameday workflow and the release step make for that
code (the simulator's hash is compiled in, [inputs.rs](../../cli/src/inputs.rs)).
A new subcommand, `bear_down compute serve`, listens on one port and
answers `POST /compute`:

- in: the current key from D1 and the pending game ids;
- it downloads `games.csv` from nflverse, works out the key, and says
  which pending games `games.csv` now has a score for;
- when the key equals the current one, it answers with no guides
  (nothing new, decision 0019 point 1);
- otherwise it simulates the 32 guides (`simulate_each`, about 20
  seconds on 4 vCPUs) and answers with them, in the shape of
  [`bear_down_core::odds::Computation`](../../core/src/odds.rs).

Instance type `standard-4` (4 vCPU, 12 GiB, 20 GB disk), at most one
instance, started by `Oddsmaker` through workers-rs 0.9's container API
(`State::container()`, `start`, `get_tcp_port`) and stopped as soon as it
answers. Its port is reachable only through its Durable Object, never
from the internet. It has outbound internet for one reason, nflverse,
and is given no secret and no fan data.

### 3. How the Container writes D1 without a standing token: it doesn't

The Container holds **no Cloudflare credential at all**. It returns the
rows; `Oddsmaker` writes them through the live Worker's existing `DB`
binding, which is bound to `jimhillr-bear-down` only and already writes
the record (decision 0016). The write is one D1 batch, the same
statements the release step runs today (`bear_down_core::odds`, tested by
the live Worker on SQLite against its migration): `INSERT OR IGNORE` the
32 rows, then make their key current, so a reader never sees half a
computation (decision 0019 point 3). Before writing, `Oddsmaker` checks
the answer: 32 distinct teams, the key it was told, each guide under 100
KB, and well-formed JSON. Anything else is dropped and counted.

| How the compute could write D1 | Credential | Why not |
| --- | --- | --- |
| **The Durable Object writes the Container's answer through the `DB` binding (chosen)** | None new. A binding is not a token and reaches one database | |
| The Container calls D1's REST API with a token the broker mints per run | A D1 Write token inside an internet-facing Container, short-lived | Cloudflare's D1 permission groups are account-wide, so the token could write every product's database (against [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)); and a product service would call the shared-plane broker on every final |
| A standing D1 token as a Container secret | Standing | Breaks just-in-time access ([security rules 7 to 9](../../../standards/docs/security.md#rules)) |

The only new permission is for deploying, not running: the token that
deploys `jimhillr-bear-down-live` needs Cloudflare's Containers write
group so `wrangler deploy` can push the image to Cloudflare's registry and
create the container application. Phase 3 declares it in the token's
`scopes` in `infra` (the group's exact name read from
`GET /accounts/{id}/tokens/permission_groups`), and it applies only after
Jim approves it in pane ([iam decision 0001](../../../iam/docs/decisions/0001-iam-domain.md)).

### 4. The retry while nflverse catches up

The final the feed sees is BALLDONTLIE's; the odds come only from
nflverse's `games.csv` (decision 0019 point 5), which gets the final some
time later. So `Oddsmaker` retries on its own alarm at 2, 5, 10, 20 and 30
minutes after the first pending final, then hourly up to 6 hours. Each
try clears the games the Container saw scored. A new final during a try
joins the pending set; the next alarm covers it. After 6 hours a game
still missing is dropped and counted, and the fallbacks below still
catch it. The schedule and the pending set are plain functions with unit
tests, like the `Scoreboard`'s `schedule.rs`. Phase 3 measures how long
nflverse takes on a real Sunday and tunes the steps.

### 5. Fallbacks, and the seat switch

- The gameday workflow keeps its schedule. Its `stale` check finds the
  Container's key current and does nothing, so the two never compute the
  same key twice.
- Nightly CD still redeploys the static copy (decision 0019 point 6).
- A `ODDS_SEAT` variable in the live Worker's `wrangler.toml`
  (`"container"` or `"off"`) switches the seat by PR, the same way
  `SOURCE` switches the live score seat, so pane can turn it off like any
  other seat. It ships `"off"` and turns on in phase 3.

### What it doesn't change

- **Planes.** The product's own Durable Object starts the product's own
  compute; nothing calls the dev plane. This is not a scheduled job, so it
  is not the job engine's (operate decision 0003): it runs on a product
  event, inside the product.
- **The archive and the record** stay as they are (decision 0019 point 9).
- **Fans' data.** The Container sees no request and no fan; the live
  Worker keeps no per-fan logs, and `Oddsmaker` logs only counts.

## Phases

0. **Measure the Worker.** Build the guide computation for `wasm32`
   and time one full computation under `wrangler dev`, with peak memory
   (section 2). Record the numbers here and pick the seat: Worker if it
   fits, else Container. If the Worker fits, phase 1 is replaced by
   linking `bear_down_core` into `Oddsmaker`, and phase 3 drops the image
   and the Containers permission. The inputs key must match the CLI's,
   so the key code in `cli/src/inputs.rs` and the simulator's source hash
   move into a crate both build from.
1. **`bear_down compute serve`** in the CLI (its own module), with tests
   against a fixture `games.csv`: no change, a new final, a final not yet
   in nflverse. The image's `Dockerfile` next to the CLI, built for
   `linux/amd64`. No deploy.
2. **`Oddsmaker`** in the live Worker: the hand-off from `Scoreboard`, the
   pending set and retry schedule, the container call, the checks and the
   D1 batch, behind `ODDS_SEAT = "off"`. Tested with unit tests and a
   local run under `wrangler dev` with the container. The risk model
   (`docs/threat.toml`) names the Container and its one outbound host.
3. **Turn it on.** Image build in Push Main CI/CD, the deploy token's
   Containers permission (declared, approved by Jim in pane), the
   free-tier check's allowance for this one Worker's `[[containers]]`,
   [cost.toml](../cost.toml) and [free-tiers.md](../../../standards/docs/free-tiers.md)
   updated, then `ODDS_SEAT = "container"`. Measure the first Sunday:
   time from final to new odds in D1, and how long nflverse took. Update
   the user guide's timing, and the vendor register row to `on`.

Each phase is its own PR. Phases 1 and 2 cost nothing and can start now;
phase 3 waits for Jim's sign-off below.

## Cost at scale

Bear Down's compute is set by games, not fans (decision 0019): about 70
finals in a game-heavy month, in about 20 game windows. Estimate: about
30 computations (about 100 vCPU seconds and 45 seconds of wall time each,
the Container's start included) and about 120 tries that find nothing new
(about 3 vCPU seconds and 15 seconds each). On `standard-4` that is about
56 vCPU-minutes, 10.5 GiB-hours of memory and 17.5 GB-hours of disk a
month, against Workers Paid's included 375 vCPU-minutes, 25 GiB-hours
and 200 GB-hours. CPU is billed on active use; memory and disk on what
the instance type provisions, while it runs. Past the allowance (as last
known; recheck in phase 3): $0.000020 a vCPU-second, $0.0000025 a
GiB-second, $0.00000007 a GB-second. `games.csv` downloads come to under
1 GB of the 1 TB of included egress.

Scales follow [cost decision 0004](../../../cost/docs/decisions/0004-per-user-cost-estimates.md)
(monthly active users of Bear Down). The last column is the pattern's
cost if every project ran a seat like this one (27 projects now, 135 at
5x, 2,700 at 100x): about $0.17 a month each past the shared allowance,
which holds about two of them.

| Scale | Money a month for Bear Down | Tightest limit | Claude Code effort | If every project ran one |
| --- | --- | --- | --- | --- |
| Now (1,000 MAU) | $0 more: Workers Paid's $5 is already paid for sign-in email, inside the $10 Cloudflare budget | Container memory: about 10.5 of 25 GiB-hours included | About 3 sessions (one a phase) | About $4 |
| 5x (5,000 MAU) | $0 more (same games) | The same 10.5 of 25 GiB-hours | None more | About $22, past the $10 budget: Jim's call first |
| 100x (100,000 MAU) | $0 more; the $5 Workers Paid that decision 0019 already counts at 100x covers it | The same; fans add API reads, not compute | None more | About $460 (memory about $255, CPU about $180, disk about $12) |

If phase 0 finds the guides fit in a Worker, the Container line is
replaced by about 5.4 million of the 30 million CPU-ms Workers Paid
includes a month: still \$0 more at every scale, and the tightest limit
becomes the 5-minute CPU limit per computation.

Not counted above: the issue's first estimate, 220 vCPU-minutes, assumed
CPU billed for the whole time the instance runs. Cloudflare bills only
active CPU now, so it is lower.

## Downsides

- **Workers Paid becomes load-bearing for a product.** Paid is approved
  today for email alone ([free-tiers.md](../../../standards/docs/free-tiers.md)).
  If Jim ever turns Paid off, this seat stops and the gameday workflow
  carries the odds again, as today.
- **A second path that writes odds.** Both the release step and
  `Oddsmaker` write D1. Rows are keyed and append-only, the same SQL runs
  in both, and the batch makes a key current only after all 32 rows, so
  the worst case is a computation written twice and ignored.
- **The Container has internet access.** It holds no secret and can only
  answer its own Durable Object, which checks the answer before writing.
  A poisoned `games.csv` would mislead either seat equally.
- **Cold starts.** A Container start takes seconds; it is inside the
  minutes nflverse takes anyway.
- **nflverse's lag is unmeasured.** If nflverse often takes more than an
  hour, the start is no longer the gap and phase 3 says so.

## Questions for Jim

1. **Answered: Jim chose "Yes, use the Container" (2026-12-19)**, so
   Workers Paid may carry this compute; phase 0 only decides whether a
   Worker alarm does it first. The question was: **Use Workers Paid for
   Bear Down's odds Container?** It adds no money
   now ($0 more, inside the allowance Paid already includes) and widens
   what Paid is approved for from email to this one product compute.
   If no: the fallback in the issue, a dev-plane Worker cron that
   dispatches the gameday workflow every 10 minutes in game windows ($0,
   needs a GitHub `actions: write` token minted per call).
