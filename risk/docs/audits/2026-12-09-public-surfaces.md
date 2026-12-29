# Public surfaces audit, 2026-12-09

Jim, 2026-12-09: "With our architecture moving to deny by default with
1353 we should inventory every public domain and its API surface and audit
that those surfaces are within the safety of our risk and privacy
standards." Then: "Don't just do the task, create a process to have it run
and be a part of our badges / dashboard."

The inventory itself is generated, never committed: `threat surfaces`
prints it from the IaC and the threat models, and a weekly
run compares it with the Cloudflare account, with its light on
pane's Health page (a GitHub workflow until 2026-12-29, since then on our
[job engine](../../../operate/job_engine/README.md)). The rules are under
[Public surfaces](../../../standards/docs/security.md#public-surfaces).
This file is the record of the first audit: what was checked, against
what, and where each finding went.

## Method

1. Every host the IaC makes public: 18 `wrangler.toml` files (9 Workers, 9
   Pages projects, the gate Worker off workers.dev) and the `infra` stacks
   (two Access applications, no DNS records yet), plus the domain names in
   [infra/docs/domains/](../../../infra/docs/domains/README.md).
2. The Cloudflare account, read-only on 2026-12-09: 8 Workers with their
   workers.dev and preview URL settings, 10 Pages projects with their
   domains, 3 Access applications, no zones.
3. Every route each Worker answers, read from its router, written into its
   project's threat model as `[[surface.endpoint]]` entries where the
   project has one.
4. Each surface against [security.md](../../../standards/docs/security.md)
   rules 1 (no non-public data on a public surface), 2 (sign-in), 3
   (headers), 7 to 9 (zero trust, IaC only, minted credentials) and
   [user-trust.md](../../../standards/docs/user-trust.md) (collect the
   least, with consent).

## Surfaces

| Host | What it exposes | Verdict |
| --- | --- | --- |
| 9 Pages sites (`jimhillr-*.pages.dev` and their previews) | Static public content | Within the standards. Previews are public, and so is their data. |
| `jimhillr-cookbook-manage` | Static app files, `/api/health`, `/api/me` (Auth0, curator role) | Within the standards. Preview URLs off. |
| `jimhillr-pane` | Jim's dashboard behind Access; `/version.json` bypassed | Within the standards. The Worker also checks the Access JWT on `/api/*`. |
| `jimhillr-sponsor` | Static pages, `POST /go` to Stripe Checkout | Within rules 1 and 2. Headers are sent by the Worker but not recorded (fixed 2026-12-12: `headers` now points at `sponsor/src/routes.rs`). |
| `jimhillr-telemetry` | `POST /event`, `/version.json` | Within the privacy rules: DNT and GPC dropped, IP used only for the rate limit, notes scrubbed of emails and phone numbers. Preview URLs on ([issue](../../../issues/workers-preview-urls-off.md)). |
| `jimhillr-tofu-state` | `/states/*` behind Basic auth | Within rule 1. The static passwords are already scheduled for retirement by the [zero-trust plan](../../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md). |
| `jimhillr-forge-merger` | `/v1/coordinator` and `/v1/parity` open to anyone; lease, report and webhook routes signed | **Breaks rule 1**: repo state, commit messages and author emails to anyone ([issue](../../../forge/issues/merger-coordinator-state-behind-access.md)). No threat model ([issue](../../../forge/issues/threat-model-merger-reviewer-workers.md)). Preview URLs on. |
| `jimhillr-forge-reviewer` | Signed webhook, bearer sweep | No threat model (same issue). Preview URLs on. [#1353](https://github.com/jimhillr/monorepo/pull/1353) moves the sweep to a service binding. |
| `jimhillr-secrets` | Device flow, `/admin/*` behind Access, `/mint` and `/stop` with a key or session | No threat model ([issue](../../../secrets/issues/threat-model-secrets-broker.md)). The Access application was made by hand ([issue](../../../secrets/issues/admin-access-app-in-infra.md)). Preview URLs on, outside Access. |
| The old Blue Eel Pages project | Its first site, replaced by `jimhillr-blue-eel` | Retired in [resources.toml](../../../standards/resources.toml), delete after 2026-12-13. |
| `jimhillr.com` (Netlify), `blue.eel.education` (AWS) | Old sites | Outside every inventory until their zones move ([issue](../../../infra/issues/public-hosts-outside-iac.md)). |

## Findings

| Finding | Issue |
| --- | --- |
| The merger serves its coordinator state publicly | [forge](../../../forge/issues/merger-coordinator-state-behind-access.md) |
| Four Workers have public preview URLs on; nothing held the IaC to deny by default | [repo](../../../issues/workers-preview-urls-off.md), now enforced by THR-013 |
| The secrets broker has no threat model | [secrets](../../../secrets/issues/threat-model-secrets-broker.md) |
| The broker's Access application is not in IaC | [secrets](../../../secrets/issues/admin-access-app-in-infra.md) |
| The forge Workers have no threat model | [forge](../../../forge/issues/threat-model-merger-reviewer-workers.md), with endpoints added |
| Sponsor's headers aren't recorded | [sponsor](../../../sponsor/docs/threat.toml), fixed 2026-12-12 |
| Netlify and AWS hosts are outside the inventory | [infra](../../../infra/issues/public-hosts-outside-iac.md) |
| pane shows only the badge, not the inventory | [pane](../../../pane/issues/public-surfaces-page.md) |

No personal data is served on a public surface, and no product surface
collects more than it needs.
