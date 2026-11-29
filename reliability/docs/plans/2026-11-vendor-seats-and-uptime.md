# Vendor seats and uptime: the plan

- Status: proposed, 2026-11-29
- Asked by: Jim, 2026-11-29 19:18 UTC (quoted in [decision 0002](../decisions/0002-two-saas-one-self-hosted.md))
- Decisions: [0001 a reliability domain](../decisions/0001-reliability-domain.md) (accepted), [0002 two SaaS seats and one self-hosted seat](../decisions/0002-two-saas-one-self-hosted.md) (proposed)
- Rules: [vendor-redundancy.md](../vendor-redundancy.md), [uptime.md](../uptime.md). Register: [vendors.md](../vendors.md)

## Where we are

```mermaid
flowchart TB
  U[End users] --> DNS[DNS: Cloudflare only]
  DNS --> PAGES[Sites: Cloudflare Pages only]
  DNS --> W[Services: Cloudflare Workers only]
  W --> D[(Data: D1 and Durable Objects only)]
  U --> AUTH[Sign-in: Auth0 only]
  subgraph work[How we work]
    GH[GitHub] --- GL[GitLab]
    GC[Gate coordinator: Cloudflare only]
    AI[Claude Code only]
  end
  GC --> GH
  GC --> GL
```

The forge is the only dependency with two seats on. Everything an end user touches depends on one Cloudflare account and one Auth0 tenant. The failure we have actually had was an account suspension, and the same event on the Cloudflare account would take down every site, every service, DNS and merges together, with a recovery measured in days.

## Where we are going

```mermaid
flowchart TB
  U[End users] --> DNS[DNS: two hosts, one zone definition]
  DNS --> SA[Seat A: Cloudflare]
  DNS --> SB[Seat B: a second vendor]
  DNS -.-> SH[Self-hosted on Flux: ready, off]
  SA --> PORT[One port per job]
  SB --> PORT
  SH -.-> PORT
  P[pane Vendors page] -- switch --> PORT
  O[Probes from two vendors] --> SA
  O --> SB
```

## Order of work

The order follows two things: what would hurt most (failure domains 4 and 6 in [uptime.md](../uptime.md)) and what is cheapest to fix.

| Phase | What | Why now | Build effort | Money |
| --- | --- | --- | --- | --- |
| 0 | The domain, the standard, the register and the uptime rules (this change) | Jim asked | 1 thread day | $0 |
| 1 | `chores vendors check`, and a reliability class in every project's `project.toml`. Jim set the class targets on 2026-11-29 | The register must not drift, and effort follows class | 1 | $0 |
| 2 | Probes from each forge's CI schedule, and uptime against targets in pane (with operate) | We can't manage what we don't measure, and today the watcher shares a vendor with what it watches | 2 | $0 |
| 3 | DNS research, then a second seat for static sites to `ready` | Class A, the cheapest second seat, and it uses vendors we have | 2 to 3 | $0 |
| 4 | Pane's Vendors page: read-only, then switches for the first dependency with two `ready` seats | The switch Jim asked for | 2 to 3 | $0 |
| 5 | Ports: `auth_sdk` trusts several issuers with our own user ids; one Worker split into a portable core as a pilot; products move data access to `luggage` | The long poles. Cheaper before there are many users and services | 4 to 6 | $0 |
| 6 | Self-hosted seats to `ready` on FluxCloud for what holds no secret or user data: static sites, encrypted backups, probes, and Forgejo with the forge | Ready before a vendor changes its price | 2 to 3 | $0 while off; about $10 to $15 a month if all are turned on |
| 7 | Our own nodes, then self-hosted seats for sign-in, data and secrets | Needs hardware we control (forge decision 0002, years 1 to 3) | Later | Hardware and colocation |

Each phase is its own change, and the first issues are in [docs/issues](../issues).

## What each phase needs from Jim

- Phase 1: nothing. He set the class A and B targets on 2026-11-29.
- Phase 3: sign-off only if the second seat turns out to need a vendor we don't already use.
- Phase 4: the admin endpoints are credential changes, so they need his second approval (decision 0010).
- Phase 5: sign-off on a second sign-in provider, if one is chosen.
- Phase 6: turning any seat on, since it costs money.

## Cost

| | Now | 5x | 100x |
| --- | --- | --- | --- |
| Phases 0 to 5 | $0 | $0 | $0, watching GitLab CI minutes for probes and catch-up jobs |
| Workers requests added by switches and health checks | Under 1,000 a day of 100,000 | About 5,000 | Batch them; about 50,000 |
| Phase 6, seats off | $0 | $0 | $0 |
| Phase 6, seats on | About $10 to $15 a month | About $30 to $60 | Our own nodes |
| Build effort | 13 to 18 thread days in all, against the $25 a month Claude Code budget | The same | The same |

## Downsides

- This is months of work that adds no feature a user sees. The plan keeps it behind product work: phases 1 to 3 are small, and phase 5 is done one service at a time when that service is being changed anyway.
- Free plans and prices of the candidate vendors are unverified. Each row's first issue checks them, and a candidate that turns out to cost money goes back to Jim.
- The DNS question in phase 3 may have no free answer. If so, hosting failover becomes a name-server change at the registrar, which takes hours, and class A's one-hour recovery target isn't met for a Cloudflare-wide loss until a paid option is approved.
- Two seats double the places a security header, a redirect or a secret can be wrong. The conformance suites carry that weight.
