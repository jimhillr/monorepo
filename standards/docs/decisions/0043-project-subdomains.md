# 0043. Any deployed app may have a `<project>.jimhillr.com` host, managed only as code

- Status: Accepted (Jim, 2026-12-12)
- Date: 2026-12-12
- Asked by: Jim, 2026-12-12 14:28 UTC: "We can now add a standard that
  says any app that is deployed can have a dns entry to
  {project}.jimhillr.com"
- Standard: [subdomains.md](../subdomains.md) (SUB rules)
- Builds on: [0031](0031-jimhillr-com.md) (every web app lands on a
  jimhillr.com subdomain), [0021](0021-tenant-scoped-product-data.md)
  (products are separate companies),
  [0029](0029-product-promotion-path.md) (promotion to its own domain)

## Context

Decision 0031 said every web app would land on a `jimhillr.com`
subdomain once the zone was on Cloudflare and its records were code. Both
are now true: the zone moved on 2026-12-09, and PR
[#1404](https://github.com/jimhillr/monorepo/pull/1404) (2026-12-12) made
its records, Pages custom domains, redirects and TLS settings code in
`infra/src/stacks/zones.rs`. Until now each host was Jim's call, so there
was no rule saying when a project may add one, what it is called, or what
else the PR must change.

## Decision

1. Any app deployed from `main` may add `<project>.jimhillr.com`
   without asking Jim first; the PR is reviewed like any infra change.
2. The label is the deploy name without `jimhillr-`, kebab-case and one
   level deep (the free certificate covers `*.jimhillr.com` only). Amended
   2026-12-12 by [sparkhill decision 0003](../../../sparkhill/docs/decisions/0003-management-app-host.md):
   a Worker `jimhillr-<site>-<role>` may take `<role>.<site>.jimhillr.com`,
   since a Workers custom domain brings its own certificate at any depth.
3. The record exists only as a `Host` in `zones()`; nobody edits the zone
   by hand.
4. The apex, `www`, `me` and `app` stay reserved for the jimhillr site,
   and labels naming something other than the project are not used.
5. Each host is its own origin: nothing is scoped to `.jimhillr.com`.
6. The PR claims the host in the project's threat model and isolation
   guide in the same change.

## Options

| Option | Money | Free tier | Jim's part | Claude Code effort |
| --- | --- | --- | --- | --- |
| **A. Any deployed app may add its host by PR (chosen)** | $0 | 200 DNS records on the free zone | Reviews each PR, as for any infra change | One small PR per app |
| B. Jim picks each host | $0 | Same | A decision per app | Same, plus a wait per app |
| C. A wildcard record and a router Worker | $0 until Workers' 100,000 requests a day | Router requests count against every app | None per app | About 2 PRs, and every app's traffic passes through one shared Worker, against 0021 |

## Consequences

- Hosts grow one PR at a time; the zone has 4 of its 200 records today.
- Workers take a host through `zones.rs`'s Worker custom domain target
  (added 2026-12-12 with every live Worker's host,
  [infra plan](../../../infra/docs/plans/2026-12-workers-dev-off.md)).
- The threat model's live checks see each host as soon as it is claimed;
  teaching `threat surfaces` to fail on an unclaimed record is
  [infra/issues/public-hosts-outside-iac.md](../../../infra/issues/public-hosts-outside-iac.md).

## Cost at scale

Projects now: about 30, of which 9 deploy a Pages site.

| Scale | Hosts | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | about 9 | $0 | DNS records, about 13 of 200 (7%) | One small PR per app, about $0.20 each |
| 5x | about 60 | $0 | DNS records, about 64 of 200 (32%); Pages projects pass the account's 100 first (0031) | Same |
| 100x | about 1,200 | $0 with option C, or about $25 for Cloudflare Pro (3,500 records) | DNS records, 1,204 of 200: past the free zone, so this decision is revisited (0031's plan stops rather than pays) | About 2 PRs to switch to a router |
