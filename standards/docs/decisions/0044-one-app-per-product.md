# 0044. One app per product: every role's pages inside it, gated by authorization

- Status: Accepted (Jim chose "Approve as written" on a decision card, 2026-12-14)
- Date: 2026-12-14
- Asked by: Jim, 2026-12-12: "At some point we may want to revisit just
  having one app and handling it all through strong authZ." Then
  2026-12-14: "I suppose if we have the guardian stuff in the app why
  not everything. I'm increasingly certain we can likely only have one
  app with all the functionality guarded by our authz."
- Amends: [decision 0018](0018-feature-flags.md) item 4 (each project
  has its own management app) and
  [sparkhill decision 0003](../../../sparkhill/docs/decisions/0003-management-app-host.md)
  item 3 (nothing on the learners' host signs anyone in)
- Builds on: [auth_sdk decision 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)
  (admin is an in-app role),
  [auth_sdk decision 0002](../../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md)
  (one access pattern),
  [sparkhill decision 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
  (Blue Eel's guardians, learners and experts),
  [cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)
  (each product's API Worker)
- Issue: [cookbook/issues/one-app-with-authz.md](../../../cookbook/issues/one-app-with-authz.md) (Blue Eel is done)

## Context

Decision 0018 gave every product a separate management app, so that
managers' pages never ship to every user and can have a stricter Content
Security Policy. Blue Eel and Cookbook each have one, on
`manage.<site>.jimhillr.com`.

Since then the roles have grown past "managers". Blue Eel's guardians
sign in to Blue Eel itself to start a learner's timed session (sparkhill
decision 0006 item 4), but add their learners on the management app's My
learners page, and decision 0006 put approvals and data rights there
too. A parent would need two apps, two addresses and two sign-ins for
one child. Admin is already an in-app role (auth_sdk decision 0006), and
the Worker, not the page, decides what anyone may do.

## Decision

1. **One app per product.** Every role a product has (learner or user,
   guardian, expert, educator, admin) uses the product's one app on its
   one host. A role's pages appear only when the signed-in person holds
   it, and only while no locked session (such as a learner's) is running.
2. **Authorization is on the server, never in the page.** The product's
   Worker checks the token and the access store (auth_sdk decision 0002)
   on every call, as today. Hiding a page is for clarity, not safety:
   the code for every role may be downloaded by anyone, so it holds no
   secret, no hidden endpoint and no data until the Worker answers.
3. **Tokens live in memory only.** An adult's access token is never
   written to `localStorage`, `sessionStorage`, IndexedDB or a cookie on
   the product's origin; a reload signs them in again. Only a sign-in on
   its way to Auth0 and back keeps a PKCE verifier in `sessionStorage`.
   So a learner or user sharing the device never finds an adult's token.
4. **One Content Security Policy, the union of what the roles need,**
   named host by host: the product's API Worker and the Auth0 tenant in
   `connect-src`, nothing wider, no third-party script. A role that would
   widen it more (an upload host, a payment page) needs its own decision.
5. **Bundle budget.** The roles' pages share the product's download and
   its performance budget (PERF-703, WEB-307). When the pages only
   adults use pass 20% of the compressed bundle, the product splits them
   into a second bundle on the same host, loaded only after sign-in (a
   lazy wasm module or a second Dioxus app under `/adult/`), rather than
   a second host.
6. **The management Worker becomes the product's API Worker.** Its
   routes stay; its static assets and its host retire once the app is
   folded in, under the resources rules (`standards/resources.toml`, with
   Jim's approval).
7. **Order per product:** move a role's pages into the app, switch them
   on, then remove them from the management app; fold the expert and
   admin pages last; retire the management host. Blue Eel goes first;
   Cookbook follows the same steps.

## Options

| # | Option | Money now, 5x, 100x | Verdict |
| --- | --- | --- | --- |
| 1 | Keep a management app per product (decision 0018 item 4) | $0, $0, $0 | Rejected: guardians and educators need two apps for one child; two deploys, two policies and two user guides per product |
| 2 | **One app, every role's pages in it, gated by the Worker's authorization; split the adults' pages into a lazy second bundle on the same host when they pass 20% of it** | $0, $0, $0 | **Recommended** |
| 3 | One app, but the adults' pages always a second bundle on the same host | $0, $0, $0 | Not now: more build work before any product needs it; it is what item 5 moves to |
| 4 | One host, two apps by path (`/manage`) | $0, $0, $0 | Rejected: the same origin as option 2 with two builds, two guides and a path-scoped policy that Pages can't express cleanly |

## What it weighs

| Concern | Two apps today | One app |
| --- | --- | --- |
| What a signed-out visitor downloads | The product only | The product plus every role's pages: code and wording, no data |
| Content Security Policy | Product: same-origin; manage: Auth0 | One: Auth0 and the API Worker. Blue Eel already allows both for the learner session and sharing |
| Storage shared with a child or user | None | The same origin, so item 3 keeps every token in memory |
| Deploys | Two per product (a Pages site and a Worker with assets) | One app deploy, plus the API Worker |
| Sign-ins | Two clients, two callbacks | One client, one callback |
| User guide | Two | One, with a section per role |

## Cost at scale

"Projects" are products with a management app (Blue Eel and Cookbook now).

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (2 products) | $0; it removes 2 static-asset deploys and 2 hosts | Workers per account (100 on Workers Free): one fewer app per product, the API Worker stays | This decision with Blue Eel's first step (1 PR), then about 4 PRs for Blue Eel and 3 for Cookbook |
| 5x (10 products) | $0 | Same, 10 Workers instead of 20 | About 3 PRs per new product less than two apps would take |
| 100x (200 products) | $0 | 200 Workers instead of 400; Workers Paid ($5 a month) is needed past 100 either way | The same per product; a lazy adults' bundle (item 5) may be needed for the larger apps, about 2 PRs each |

## Downsides

- **Everyone downloads every role's pages.** More bytes for a phone on a
  slow connection, and the adults' wording is readable in the bundle.
  Item 5 caps it; item 2 keeps it harmless.
- **One origin for a child and an adult.** A script bug on an adult's
  page runs where a learner's progress lives. Item 3 and the
  no-third-party-script policy limit what it could take.
- **The learners' host now talks to Auth0.** Sparkhill decision 0003
  item 3 kept it sign-in free; the learner session already changed
  that, and this decision makes it the rule.
- **A wider app to test.** Each role needs its own end-to-end tests,
  which the personas from auth_sdk decision 0007 make cheap.
