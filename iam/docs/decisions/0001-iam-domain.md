# 0001. An IAM domain owns every permission: approved in pane, declared in the repo, reviewed on a schedule

- Status: Proposed (Jim accepts it by approving its PR)
- Date: 2026-12-12
- Deciders: Jim
- Asked by: Jim, 2026-12-12: "I think we should put together something
  in pane such that for each token or account we have regular reviews of
  the permissions and get approval from a human that the permissions are
  safe." Then: "I guess now that I think about it secret approval is only
  one half of it, we also need permission approval. We should add a IAM
  domain and ensure that all permission changes have an approval gate in
  pane."
- Number: project-local, the first in this domain.
- Plan: [2026-12-permission-approvals-and-reviews.md](../plans/2026-12-permission-approvals-and-reviews.md)
- Related: [secrets decision 0004](../../../secrets/docs/decisions/0004-mint-and-approve-in-pane.md)
  (values approved in pane; this is the permissions half), repo decision
  [0010](../../../standards/docs/decisions/0010-credential-second-approval.md)
  (second approval for credentials, which stands in until the gate
  ships), [risk decision 0003](../../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md)
  (live writes only through IaC).

## Context

Secrets decision 0004 (landed 2026-12-12) puts every secret value behind
a passkey approval in pane. What a value can do, its permissions, has no
such gate: scopes change in `infra/docs/secrets.toml` and the `infra` stacks, Access
policies and Auth0 grants change in applies, and on 2026-12-12 Jim
edited the `jimhillr-infra-read` token's permissions in the Cloudflare
dashboard, where it showed Cloudflare's **Workers Scripts** group as
legacy. Nothing compares live permissions with what the repo declares,
and nothing asks anyone to re-approve them later. The settings checks in
`standards/settings.toml` ask Jim to look every 90 days, from a text
description, with no record of what he saw.

## Options considered

| Option | Permission changes | Regular reviews | Money now, 5x, 100x |
| --- | --- | --- | --- |
| A. Keep permissions inside the secrets domain, as an amendment to 0004 | Only scope changes on minted tokens | Yes | $0, $0, $0 |
| B. **An IAM domain: every permission declared in the repo, every change gated in pane, every token and account reviewed on a schedule, built on the secrets broker and pane** | Every permission: tokens, accounts, roles, Access policies, App permissions, grants | Yes, by level, with drift and legacy checks | $0, $0, $0 on Workers Free |
| C. A SaaS access-review tool (an identity governance vendor) | The vendor's UI, which can't see our IaC declarations or plans | Yes | Paid per user at every scale; not an approved vendor |
| D. Settings checks only, shorter cadence | None | Text descriptions in the digest, no live comparison | $0, $0, $0 |

A covers tokens but not accounts, Access policies or App permissions,
and mixes values with permissions. C adds a paid vendor that can't read
our declarations. D keeps today's gap. B is what Jim asked for.

## Decision

Adopt **B**, in the plan's phases, each one issue file under the epic
`iam / Permission approvals and reviews` in [iam/issues/](../../issues/).

1. **A dev-plane IAM domain**, in the `iam/` project, owns the
   permissions of every token and account on the systems we run: scopes,
   roles, permission groups, Access policies, App permissions and
   installations, ruleset bypass lists, machine-to-machine grants and our
   staff grants in products. The secrets domain keeps the values; a
   product keeps its own end users' roles.
2. **Every permission is declared in the repo**: in the `infra` stack
   that makes it, in a credential's `scopes` in its `docs/secrets.toml`,
   or in its `standards/settings.toml` entry until a provider covers it.
3. **Every permission change goes through an approval gate in pane**: a
   merged declaration change, an IaC apply whose plan touches a
   permission-granting resource, or a hand edit found as drift. Jim
   approves with a passkey on a card the broker computes (plain-words
   line, permission diff with explanations, scope, holders, highest
   level, end-user risk flags, hashes). A change to a value and its
   permissions is one card. Until the gate ships, decision 0010's second
   approval stands in.
4. **Every token and account is reviewed on a schedule**: `root` and
   `minting` every 30 days, `credential` 60, `write` 90, `read` 180, and
   at once on drift, a legacy or deprecated group, an unapproved write
   or long disuse. The card shows declared versus live permissions, last
   use, legacy groups with their replacements, and history. A missed
   review pages Jim and blocks widening; at a second miss, only a
   subject the vendor reports unused is revoked.
5. **Built on what we have**: the secrets broker's change log, passkey
   records, inventory and daily Worker cron (listed by `chores
   schedules`), and the settings checks and weekly digest, which stay
   the fallback channel.
6. Jim's choices in plan section 12 take their recommended options
   unless he says otherwise on the PR, including widening the broker
   rule to "the broker issues tokens and records what tokens and
   accounts may do".

## Consequences

- A permission can't change, by PR, apply or dashboard, without Jim
  seeing it in plain words and approving it, and the repo stays the one
  place that says what each token and account may do.
- Vendors' legacy permission groups and unused permissions surface
  within a day, as issue files, instead of at the next 90-day check.
- `iam/AGENTS.md` holds the rules; the root `AGENTS.md` points to it.
- The secrets plan's cards and log carry IAM's request kinds; secrets
  decision 0004 points here for permissions.

## Cost at scale

From the plan's [section 11](../plans/2026-12-permission-approvals-and-reviews.md#11-cost-at-scale).

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 37 | $0 | Jim's attention: about 15 cards a month; vendor APIs about 50 calls a day | About 6 PRs over phases 0 to 4 |
| 5x | 185 | $0 | About 110 cards a month in weekly batches | None extra: new credentials declare their scopes already |
| 100x | 3,700 | $0 | Jim's attention: `read` rows pass by policy and each product's own reviewer takes its rows; vendor calls about 2,500 a day | Same |

## Downsides

- More cards for Jim, and the chance they become rubber stamps; the card
  leads with what changed and what's flagged.
- Dashboard edits are found within a day, not prevented.
- A broker outage stops permission approvals as well as secret writes.
- Last-used data depends on each vendor reporting it.
