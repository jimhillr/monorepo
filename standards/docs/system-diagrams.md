# System diagrams

Living architecture maps of every deployed workload, its vendor and infrastructure location, and how workloads interact. Every diagram follows [Diagrams in documentation](./diagrams.md) (`DIA-101` to `DIA-206`) and [Planes and kinds](./planes.md).

## Nesting and maintenance rules

1. **Three-level containment.** Every vendor is an outer box (`Vendor: <name>`), every infrastructure location is a box inside its vendor (`Location: <region or edge>`), and every deployed workload or data store lives inside its location box.
2. **As-Implemented and As-Designed pairs.** Each plane or product keeps both an **As Implemented** diagram (what runs live today) and an **As Designed** diagram (the target architecture) so migration progress is visible at a glance (Jim, 2026-12-17).
3. **Same-PR updates and PR screenshots (`DIA-206`).** Whenever a PR changes network traffic patterns or adds, removes, or changes a workload or vendor dependency, it must update the matching system diagram in the same PR **and** include a screenshot of the diagram changes in the PR's `## Screenshots` section (Jim, 2026-12-17).
4. **One-way plane boundary.** The dev plane may deploy to or check the shared and product planes; shared-plane and product-plane workloads **never** call into the dev plane (`planes.md`, rule 4).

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
      dl_r2["R2 Buckets (jimhillr-artifacts + jhr-os-p1-qkefkb4y job reports)"]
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
