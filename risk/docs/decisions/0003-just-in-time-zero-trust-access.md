# 0003. Just-in-time zero trust access to every live system, and agents change live systems only through IaC

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-07
- Asked by: Jim, 2026-12-07: "Lets add a standard for our software that
  any live system requires just in time access via zero trust. No agent
  can ever write to a live system without using IaC."
- Builds on: [the zero-trust dev plane plan](../../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md)
  (Cloudflare Access in front of every dev-plane endpoint, which this
  decision widens to every live system and makes time-bound),
  [decision 0007](../../../standards/docs/decisions/0007-infrastructure-as-code.md)
  (infrastructure as code), [decision 0010](../../../standards/docs/decisions/0010-credential-second-approval.md)
  and [0011](../../../standards/docs/decisions/0011-mint-secrets-by-workflow.md)
  (credentials), the [secrets stance](../../../secrets/docs/stance.md) and
  the [break-glass DR plan](../../../reliability/docs/plans/2026-12-break-glass-dr.md)
- Domain: risk (end users' privacy, data and security). Owner:
  `risk-reviewer` (today still named `threat-reviewer`, Jim). The
  secrets domain builds the access path; infra and deploy own the change
  path.

## Context

Most of the pieces exist, but not as one rule:

- Settings go into `infra` when a provider covers them (decision 0007),
  code reaches production only from `main` through Push Main CI/CD, and
  only the gate writes `main`.
- The secrets broker already hands agent sessions a one-hour GitHub
  token instead of a standing one, and the
  [zero-trust plan](../../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md)
  puts every dev-plane Worker behind Cloudflare Access.

What is missing is the rule itself, so nothing yet says that an agent
calling a vendor API by hand, a long-lived deploy token, or a dashboard
login that never expires is a defect. Every one of those is a way an
attacker, or a confused agent, reaches users' data or the services they
depend on. That makes this a risk decision: it protects end users.

## Decision

### Words

- A **live system** is anything deployed or hosted that serves people or
  runs our work: Workers, Pages projects, their D1, R2, KV and Durable
  Object data, DNS and registrar settings, the Auth0 tenant, every vendor
  account's settings and secrets, each forge's settings (rulesets,
  environments, secrets, apps) and each forge's `main` branch. The repo's
  other branches, pull requests and issue files are not live systems:
  they are how a change is proposed.
- **IaC** (infrastructure as code) here means the one change path: the
  change is committed to the repo, reviewed and landed by the gate, and
  then applied by automation that runs code from `main`. Today that is
  OpenTofu in [`infra`](../../../infra/README.md) for settings, Push Main
  CI/CD for code, schema migrations and deploy-time configuration, and
  the Infra Mint workflow for secrets (which must not be in state).
- **Just-in-time access** is access granted for one task, to one
  identity, for a short time, that expires on its own. There is no
  standing access to a live system: nobody, person or machine, holds a
  credential or a session that can change one between tasks.
- **Zero trust** means every request proves who is making it, with a
  signed, short-lived identity checked at the edge and again by the
  service, whatever network it comes from. There is no trusted network
  and no shared password.

### Rules

1. **Agents change live systems only through IaC.** No agent writes to a
   live system by hand: no vendor write API call, no `wrangler deploy`,
   `wrangler secret put` or `d1 execute --remote`, no connector write
   action, no dashboard click on its own. An agent that needs a live
   change writes it as code in a pull request. Reading a live system to
   debug it is fine, through read-only credentials.
2. **Every live system needs just-in-time, zero trust access.** People
   and machines reach a live system only through an identity-checked,
   time-bound grant:
   - **Machines** (CI jobs, agent sessions, scheduled tasks) get a
     credential minted for the job and expiring within hours, by workload
     identity (forge OIDC) or the secrets broker, in the preference order
     of the [zero-trust plan](../../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md#zero-trust-design-requirements).
     No new long-lived token is added for a live system; the existing
     ones are gaps, retired by the secrets roadmap.
   - **People** reach our own operator surfaces (pane, the broker's
     admin pages, the merger and gate) through the zero trust access
     seat (Cloudflare Access today), with short sessions; a page that can
     change a live system also asks for an approval that expires
     (Access temporary authentication, at most 24 hours). Vendor
     dashboards are used only for what no provider can express, with
     passkeys, and are the break-glass path for everything else.
3. **The only exception is a break-glass procedure.** The procedures in
   the [break-glass DR plan](../../../reliability/docs/plans/2026-12-break-glass-dr.md)
   are the only way to write to a live system outside IaC. Jim, and only
   Jim, starts one; an agent may carry out its steps inside an incident;
   each use leaves its record; and back-to-normal puts the change into
   the repo. Anything not on that list is an incident to ask Jim about,
   not a shortcut.
4. **A gap is an issue, and the count only goes down.** Every place
   that breaks rule 1 or 2 today is an issue file in its owning project,
   and new work never adds one. A check (`chores live-writes`, planned)
   fails a workflow, task file, script or skill that writes to a live
   system outside the allowed change path.

### Vendor seats

Access is a vendor dependency, so it gets three seats
([vendor register](../../../reliability/docs/vendors.md) row 18). The
port is a signed, short-lived identity token (OIDC/JWT) that each
service verifies through the shared `secrets_access` crate, so a second
seat is a second verifier configuration, not a rewrite.

| Seat | Candidate | State | Cost now, at 5x, at 100x |
| --- | --- | --- | --- |
| SaaS A | Cloudflare Access (Zero Trust Free) | `on` for pane and the broker's admin pages | $0 at every scale: the free plan allows 50 users, and seats count people, not projects ([pricing](https://www.cloudflare.com/plans/sase-zero-trust/), checked 2026-12-07) |
| SaaS B | Tailscale or Pomerium Zero | `named`, unverified, not approved | Free personal tiers as last known (unverified); Jim's sign-off before use |
| Self-hosted | Pomerium Core (open source) on FluxCloud | `named` | About $1 to $2 a month on FluxCloud when turned on; it can't run where secrets can't (REL-110) |

## Consequences

- An agent that today would fix a live setting with one API call writes
  a pull request instead, and waits for the gate. That is slower on
  purpose.
- Long-lived tokens that exist now (the deploy token, the tofu state
  passwords, the agent key, the forge tokens GitLab can't make
  short-lived) are known gaps, not violations to fix today; the
  [zero-trust plan](../../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md)
  and [secrets phase 3](../../../secrets/docs/issues/secrets-phase-3-write-and-credential-levels.md)
  retire them.
- The gaps found when this decision was written are issue files:
  [just-in-time approval on operator writes](../../../secrets/issues/zero-trust-phase-4-just-in-time-approval.md),
  [the Cloudflare connector's standing access](../../../secrets/issues/cloudflare-connector-standing-access.md),
  [people's standing vendor admin access](../../issues/standing-human-access-inventory.md)
  and [the `chores live-writes` check](../../../chores/issues/live-writes-check.md).

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | about 30 | $0. Cloudflare Access free plan; short-lived tokens cost nothing. | Cloudflare Zero Trust Free: 50 users (we use 1 person and a few service tokens) | This PR, then about 4 thread-days for the gap issues on top of the zero-trust plan |
| 5x | about 150 | $0. Seats count people, not projects. | Same, still far under 50 users | One Access application and policy per new live service, written by its construct in `infra` |
| 100x | about 3,000 | $0 for Access while operators stay under 50 people; past that, Cloudflare's paid per-user plan (price to be checked when near). | 50 Zero Trust users, if we ever have that many operators; Access applications per account (to be checked) | Same per service; a second approver for break-glass (reliability plan) |

## Downsides

- Slower fixes. A wrong setting in production waits for a pull request,
  CI and the gate, unless Jim calls a break-glass.
- More moving parts on the access path. If Cloudflare Access is down,
  so are our operator pages; the second and self-hosted seats are only
  named.
- Some vendors can't do short-lived credentials (GitLab service account
  tokens, Auth0 Management API clients). Those stay standing until the
  broker fronts them, listed as gaps.
- The deploy pipeline uses `wrangler` with committed config rather than
  OpenTofu. This decision counts it as IaC, because the change is code
  from `main` applied by automation; if Jim means OpenTofu only, the
  deploy domain needs its own plan.

## Questions for Jim

1. Accept this decision, with "IaC" meaning any change committed,
   landed by the gate and applied by automation from `main` (OpenTofu,
   Push Main CI/CD and Infra Mint), not OpenTofu alone?
