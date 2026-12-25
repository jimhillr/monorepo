# System diagrams

Living architecture maps of every deployed workload, its vendor and infrastructure location, and how workloads interact. Every diagram follows [Diagrams in documentation](./diagrams.md) (`DIA-101` to `DIA-206`) and [Planes and kinds](./planes.md).

## Nesting and maintenance rules

1. **Three-level containment.** Every vendor is an outer box (`Vendor: <name>`), every infrastructure location is a box inside its vendor (`Location: <region or edge>`), and every deployed workload or data store lives inside its location box.
2. **As-Implemented and As-Designed pairs.** Each plane or product keeps both an **As Implemented** diagram (what runs live today) and an **As Designed** diagram (the target architecture) so migration progress is visible at a glance (Jim, 2026-12-17).
3. **Same-PR updates and PR screenshots (`DIA-206`).** Whenever a PR changes network traffic patterns or adds, removes, or changes a workload or vendor dependency, it must update the matching system diagram in the same PR **and** include a screenshot of the diagram changes in the PR's `## Screenshots` section (Jim, 2026-12-17).
4. **One-way plane boundary.** The dev plane may deploy to or check the shared and product planes; shared-plane and product-plane workloads **never** call into the dev plane (`planes.md`, rule 4).

## The system file

Each project can say how it fits together in `<project>/docs/system.toml`
([pane decision 0005](../../pane/docs/decisions/0005-system-map.md)).
Pane's System page draws it. The boxes, and the arrows their bindings
make, come from the deploy files (`wrangler.toml`, `infra` and
`standards/resources.toml`), so the file holds only what those can't say.
A project with no file is still on the map, with its boxes alone.

```toml
[[part]]
name = "jhr-sv-p1-q190wfq5"
label = "Live Worker"
why = "The only thing that calls the score vendor, so its key stays in one place."
decisions = ["bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md"]
surface = "live"

[[part]]
name = "d1:jimhillr-bear-down"
why = "Keeps the odds and each week's published record."

[[outside]]
id = "balldontlie"
label = "BALLDONTLIE"
vendor = "BALLDONTLIE"

[[call]]
from = "jhr-sv-p1-q190wfq5"
to = "balldontlie"
how = "HTTPS, API key"
carries = "NFL scores"
data = "public"

[[call]]
from = "jimhillr-bear-down"
to = "jhr-sv-p1-q190wfq5"
how = "HTTPS, site pass"
carries = "Feedback a fan sends"
data = "personal"
target = "new"
todo = "bear_down/issues/user-feedback-phase-7-form.md"
```

| Field | Required | Meaning |
| --- | --- | --- |
| `part.name` | yes | A part's live name (see [Names](#names)). |
| `part.label` | no | The words on its box. |
| `part.why` | for a part the project deploys | One line on why it exists. |
| `part.decisions` | no | Decision records, as paths from the repo root. |
| `part.surface` | no | The `name` of its surface in the project's risk files (`docs/threat.toml` or `docs/risks/surfaces/`). |
| `outside.id`, `outside.label` | yes | Something we don't deploy: a vendor's API, a public feed, or the people who use the product. Calls in the same file name it by `id`. |
| `outside.vendor` | no | Who runs it. Leave it out for people. |
| `call.from`, `call.to` | yes | A part's name or an outside `id`. Leave out calls a binding already shows. |
| `call.how` | no | The protocol, and how the caller proves who it is. |
| `call.carries` | no | What the call carries, in a few words. |
| `call.data` | no | `public`, `internal`, `personal` or `secret`. A fact left out shows as "Not written down". |
| `target` | no | On a part or a call that differs in the target design: `new`, `changing` or `leaving`. |
| `todo` | with `target` | The to-do that gets it there, as a path from the repo root. |

### Names

A part is a Worker, Pages site, Durable Object, Container, D1 database, KV
namespace, R2 bucket or queue, and its name is the one on pane's Resources
page. A Durable Object is `<worker>/<class>` and a KV namespace is
`<worker>/<binding>`.

Some names are shared: `jimhillr-bear-down` is both a site and a database.
The bare name then means the one that runs code. Write the kind first to
name the other: `d1:jimhillr-bear-down`. The kinds are `worker`, `pages`,
`durable-object`, `container`, `d1`, `kv`, `r2` and `queue`.

A part that isn't deployed yet can have any name, with `target = "new"`,
and only calls that are also `new` can name it.

### Checks

`chores system-map check` runs in the audit.

| ID | Fails when |
| --- | --- |
| SYS-001 | A file doesn't read or isn't at `<project>/docs/system.toml`, names a part that no deploy file declares and that isn't one of its `[[outside]]` entries, or something has two entries. |
| SYS-002 | A project that has a file leaves out the `why` of a part it deploys. A part two projects declare, such as a shared bucket, needs one `why` in either file. |
| SYS-003 | A call made today goes from the shared or product plane into the dev plane ([planes.md](planes.md#rules), rule 4). In a project that has a file, its service bindings count too. |
| SYS-004 | A part or call with a `target` has no `todo`, or its to-do is gone. If the work landed, make the target the design today in that same PR. |
| SYS-005 | A linked decision, or a `surface`, doesn't exist. |

The check can't see a call that nobody wrote down, so reviewers still ask
for it ([DIA-206](diagrams.md#dia-206-keep-it-true)).

## Dev plane — As Implemented

What runs live today: Cloudflare Workers handle bots, gating, secret management, and dashboards, while GitHub Actions (and GitLab CI as backup) still handle PR CI, deploys, OpenTofu applies, and weekly schedules.

```mermaid
flowchart TB
  accTitle: Dev-plane system diagram (as implemented)
  accDescr: Nested view of currently deployed dev-plane workloads grouped by vendor and infrastructure location across Cloudflare, GitHub, GitLab, Auth0, and developer sandboxes.

  human["Jim (Browser)"]

  subgraph local["Vendor: Developer and Agent Sandboxes"]
    subgraph local_vm["Location: Local Machines and Cloud VMs"]
      agent["Agent / Dev CLI (git, chores, lefthook)"]
    end
  end

  subgraph cf["Vendor: Cloudflare"]
    subgraph cf_zt["Location: Global Edge (Zero Trust)"]
      cf_access["Cloudflare Access (JWT gate)"]
    end

    subgraph cf_edge["Location: Global Edge (Workers Free)"]
      pane["jimhillr-pane (pane/cloudflare + pane/web)"]
      merger["jimhillr-forge-merger (forge/merger Worker + DO)"]
      reviewer["jimhillr-forge-reviewer (forge/reviewer Worker)"]
      secrets["jimhillr-secrets (secrets/service Worker + DO)"]
      jobs["jimhillr-operate-jobs (private Cron Worker, workers_dev=false)"]
      events["jhr-sv-p1-ngsw2kqz (operate/events: event hub, private Worker + DO)"]
      tofu_w["jimhillr-tofu-state (tofu_state Worker)"]
      ds_prev["jimhillr-design-system-preview (Worker)"]
    end

    subgraph cf_store["Location: Cloudflare Storage (US / Auto)"]
      tofu_d1["D1 Database (jimhillr-tofu-state: OpenTofu state)"]
      dl_r2["R2 Buckets (jimhillr-artifacts + jhr-os-p1-qkefkb4y job reports + jhr-os-p1-3c432btt database backups, not on yet)"]
    end
  end

  subgraph gh["Vendor: GitHub"]
    subgraph gh_cloud["Location: GitHub Cloud (US)"]
      gh_repo["jimhillr/monorepo (Public Git, PRs, Issues, Releases)"]
      gh_apps["GitHub Apps (gate, reviewer, agt-app, infra)"]
      gh_ci["GitHub Actions (PR CI, Push Main, Infra, Weekly jobs)"]
    end
  end

  subgraph gl["Vendor: GitLab"]
    subgraph gl_cloud["Location: GitLab.com (US)"]
      gl_repo["jim.hill.r/monorepo (Mirror Git, protected main, MRs)"]
      gl_ci["GitLab CI Runners (backup seat)"]
    end
  end

  subgraph auth0["Vendor: Auth0"]
    subgraph auth0_us["Location: Auth0 US Tenant"]
      auth0_mgmt["Auth0 Management API (product auth config)"]
    end
  end

  subgraph osv["Vendor: Google OSV (Public API)"]
    subgraph osv_cloud["Location: Global Edge"]
      osv_api["api.osv.dev (/v1/querybatch, no credentials)"]
    end
  end

  human -->|"HTTPS + Access login"| cf_access
  cf_access -->|"verified Access JWT"| pane
  cf_access -->|"verified Access JWT"| merger
  cf_access -->|"browser session approval"| secrets

  agent -->|"request short-lived token"| secrets
  agent -->|"push branches, open PRs"| gh_repo
  agent -->|"mirror branches"| gl_repo

  secrets -->|"mint agt-app installation token"| gh_apps
  pane -->|"read-only pane App JWT (/api/github/*)"| gh_repo
  jobs -->|"daily OSV lockfile audit"| osv_api
  jobs -->|"write job reports (30d retention)"| dl_r2
  events -->|"write its report and alerts"| dl_r2

  gh_repo -->|"PR / check / review webhooks"| merger
  gh_repo -->|"PR webhooks"| reviewer
  merger -->|"service binding fallback sweep"| reviewer
  merger -->|"gate App push to main, stray restore, PR summary/labels/cleanup"| gh_repo
  merger -->|"mirror landing to main"| gl_repo
  reviewer -->|"reviewer App auto-approve eligible PRs"| gh_repo

  gh_repo -->|"triggers PR CI, Push Main, Infra, Weekly jobs"| gh_ci
  gl_repo -->|"triggers backup MR checks"| gl_ci
  gh_ci -->|"deploy Workers and Pages"| cf_edge
  gh_ci -->|"upload game downloads + manifest"| dl_r2
  gh_ci -->|"read/write encrypted state"| tofu_w
  gh_ci -->|"apply Auth0 IaC"| auth0_mgmt
  gh_ci -->|"apply GitHub stack IaC"| gh_apps
  tofu_w -->|"read/write state rows"| tofu_d1
```

## Dev plane — As Designed (Target)

The target dev-plane architecture ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md), [hosting direction](../../forge/docs/decisions/0002-hosting-direction-flux-oxide.md), [job engine](../../operate/docs/decisions/0003-job-engine.md)): private forges act as dumb pipes for git and review (0 hosted runner minutes on normal days), Cloudflare Workers own gating, brokering, deploys, and scheduling, and heavy compilation runs on our own runner seat.

```mermaid
flowchart TB
  accTitle: Dev-plane system diagram (as designed target)
  accDescr: Target dev-plane architecture with private GitHub, private GitLab, and self-hosted Forgejo as dumb git/review pipes, Cloudflare Workers owning all control-plane services, and dedicated CI runners on Flux or Oxide.

  human["Jim (Browser)"]

  subgraph local["Vendor: Developer and Agent Sandboxes"]
    subgraph local_vm["Location: Local Machines and Cloud VMs"]
      agent["Agent / Dev CLI (git, chores, lefthook)"]
    end
  end

  subgraph cf["Vendor: Cloudflare"]
    subgraph cf_zt["Location: Global Edge (Zero Trust)"]
      cf_access["Cloudflare Access (JWT gate)"]
    end

    subgraph cf_edge["Location: Global Edge (Workers Free)"]
      pane["jimhillr-pane (read-only pane App, zero github.com links)"]
      merger["jimhillr-forge-merger (ledger + stray-commit main guard)"]
      reviewer["jimhillr-forge-reviewer (auto-review Worker)"]
      secrets["jimhillr-secrets (push-guard proxy refusing main)"]
      jobs["jimhillr-operate-jobs (live alarm job engine)"]
      events["Event hub (operate/events, private)"]
      inbox["Agent inbox (genai/inbox)"]
      deploy_w["jimhillr-deploy (artifact release Worker)"]
      tofu_w["jimhillr-tofu-state (tofu_state Worker)"]
      ds_prev["jimhillr-design-system-preview (Worker)"]
    end

    subgraph cf_store["Location: Cloudflare Storage (US / Auto)"]
      tofu_d1["D1 Database (jimhillr-tofu-state: OpenTofu state)"]
      dl_r2["R2 Bucket (jimhillr-artifacts: prebuilt tools + game downloads)"]
    end
  end

  subgraph compute["Vendor: Dedicated Compute (Cloudflare Containers / Flux / Oxide)"]
    subgraph compute_reg["Location: Self-Hosted Runner Pool"]
      runner["Prebuilt-Binary CI Runner (mise run //:pr-ci)"]
    end
  end

  subgraph gh["Vendor: GitHub"]
    subgraph gh_cloud["Location: GitHub Cloud (US)"]
      gh_repo["jimhillr/monorepo (Private Git + PRs only, break-glass CI)"]
      gh_apps["GitHub Apps (gate, reviewer, agt-app, pane, infra)"]
    end
  end

  subgraph gl["Vendor: GitLab"]
    subgraph gl_cloud["Location: GitLab.com (US)"]
      gl_repo["jim.hill.r/monorepo (Private Git, enforced main protection)"]
    end
  end

  subgraph flux["Vendor: Self-Hosted Forge (Flux)"]
    subgraph flux_node["Location: FluxNodes"]
      fj_repo["Forgejo (Third private Git mirror)"]
    end
  end

  subgraph auth0["Vendor: Auth0"]
    subgraph auth0_us["Location: Auth0 US Tenant"]
      auth0_mgmt["Auth0 Management API (product auth config)"]
    end
  end

  human -->|"HTTPS + Access login"| cf_access
  cf_access -->|"verified Access JWT"| pane
  cf_access -->|"verified Access JWT"| merger
  cf_access -->|"browser session approval"| secrets

  agent -->|"smart-HTTP push (main refused)"| secrets
  secrets -->|"verified branch pushes via agt-app"| gh_repo
  secrets -->|"verified branch pushes"| gl_repo
  pane -->|"read-only pane App JWT (/api/github/*)"| gh_repo

  gh_repo -->|"webhooks"| merger
  gh_repo -->|"webhooks"| reviewer
  merger -->|"push identical main SHA + restore stray commits"| gh_repo
  merger -->|"push identical main SHA"| gl_repo
  merger -->|"push identical main SHA"| fj_repo
  reviewer -->|"reviewer App auto-approve"| gh_repo

  merger -->|"publish landed, approved and check events"| events
  events -->|"signed webhooks"| inbox
  inbox -->|"wake the coordinating agent"| agent

  merger -->|"dispatch ready PR / main build"| runner
  runner -->|"post jimhillr/checks status"| gh_repo
  runner -->|"post jimhillr/checks status"| gl_repo
  runner -->|"upload build artifacts"| dl_r2
  runner -->|"read/write OpenTofu state"| tofu_w
  runner -->|"apply Auth0 IaC"| auth0_mgmt
  runner -->|"apply GitHub stack IaC"| gh_apps
  deploy_w -->|"release built artifacts"| cf_edge
  deploy_w -->|"read artifacts"| dl_r2
  tofu_w -->|"read/write state rows"| tofu_d1
```

## Product-plane best-practice template

Every product in the product plane runs as an independent company: it serves end users from its own Cloudflare Edge Worker and tenant-scoped storage, imports shared-plane libraries at build time rather than calling shared services, authenticates users directly against Auth0, and never calls into the dev plane.

```mermaid
flowchart TB
  accTitle: Product-plane best-practice architecture
  accDescr: Reference architecture for an independent product-plane workload showing vendor and location boxes across Cloudflare, Auth0, and optional Stripe, with zero calls into the dev plane.

  user["End User (Browser / Mobile App)"]

  subgraph cf["Vendor: Cloudflare"]
    subgraph cf_edge["Location: Global Edge (Workers / Pages Free)"]
      ui["Product Web UI (Pages or Worker Assets, imports design_system)"]
      api["Product API Worker (Rust/WASM, imports auth_sdk)"]
      do_state["Product Durable Object (optional stateful edge coordinator)"]
    end

    subgraph cf_store["Location: Cloudflare Storage (US / Auto)"]
      d1["Product D1 Database (tenant-scoped, own schema)"]
      r2["Product R2 Bucket (optional media / downloads)"]
    end

    subgraph cf_shared["Location: Global Edge (Shared Plane — justified exceptions only)"]
      telemetry["jimhillr-telemetry (Analytics Engine inbox)"]
    end
  end

  subgraph auth0["Vendor: Auth0"]
    subgraph auth0_us["Location: Auth0 US Tenant"]
      auth0_oidc["Auth0 OIDC / JWKS (end-user login)"]
    end
  end

  subgraph stripe["Vendor: Stripe (optional, monetized products only)"]
    subgraph stripe_cloud["Location: Stripe Cloud (US)"]
      stripe_api["Stripe Checkout and Billing API"]
    end
  end

  user -->|"HTTPS"| ui
  user -->|"HTTPS /api/*"| api
  user -->|"OIDC sign-in"| auth0_oidc

  api -->|"verify JWT via cached JWKS"| auth0_oidc
  api -->|"SQL queries"| d1
  api -->|"object reads/writes"| r2
  api -->|"stateful ops"| do_state
  ui -.->|"anonymous feedback / A-B events"| telemetry

  api -.->|"create checkout session"| stripe_api
  stripe_api -.->|"signed billing webhook"| api
```

## Product-plane checklist

When adding a product-specific system diagram in `<product>/docs/` (or updating this template):

- **Enclose every vendor and location** using the same `Vendor: ...` → `Location: ...` → `Workload` hierarchy.
- **No dev-plane dependencies:** nothing in the product diagram may point to `jimhillr-pane`, `jimhillr-forge-merger`, `jimhillr-secrets`, `jimhillr-operate-jobs`, or GitHub/GitLab APIs.
- **Libraries over services:** show shared libraries (`auth_sdk`, `design_system`) inside the workload label that compiles them in, not as separate network boxes.
- **Isolated data stores:** each product owns its own D1 database, R2 bucket, and Durable Object namespace (decision 0021).
- **Explicit external vendors:** every third-party API (Auth0, Stripe, game/sports data feeds) gets its own vendor and location container with directional, protocol-labeled edges.
