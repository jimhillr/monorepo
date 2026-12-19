# 0003. Blue Eel's management app is served at `manage.blue-eel.jimhillr.com`

- Status: Accepted (Jim, 2026-12-12 22:10 UTC: "Lets do nested hosts")
- Amended: 2026-12-14 by
  [standards decision 0044](../../../standards/docs/decisions/0044-one-app-per-product.md)
  (accepted): item 3 no longer holds, since a guardian signs in to Blue
  Eel itself (decision 0006 items 4 and 13), and this host retires once
  every role's pages are in Blue Eel
- Decided by: Jim
- Date: 2026-12-12
- Asked by: Jim, 2026-12-12 19:09 UTC: "Do we have a routing plan for
  the blue eel app versus management app? Should the management app be a
  subdomain of blueeel.jimhillr.com or a route? Or its own subdomain. I
  think there was a limitations somewhere around only one level of
  subdomain for some reason. Can we do a deep dive and make a suggestion"
- Amends: [standards decision 0043](../../../standards/docs/decisions/0043-project-subdomains.md)
  item 2 and SUB-002 in the [subdomain rules](../../../standards/docs/subdomains.md),
  to allow `<role>.<site>.jimhillr.com` for Worker hosts
- Builds on: [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  item 4 (management pages stay out of the product),
  [sparkhill decision 0002](0002-blue-eel-accounts-and-roles.md) (adults
  sign in, learners never do), [SPRK-006](../requirements.md) (nothing a
  learner types or draws leaves their device), the
  [management app plan](../plans/2026-12-blue-eel-management-app.md) and
  the [Workers off workers.dev plan](../../../infra/docs/plans/2026-12-workers-dev-off.md)

## Context

Two apps make up Blue Eel, and they are built to be opposites:

| | Blue Eel (learners) | Blue Eel management app (adults) |
| --- | --- | --- |
| Who uses it | Children, signed out | Jim, domain experts, later educators and parents (decision 0002) |
| Served by | Pages project `jimhillr-blue-eel` | Worker `jimhillr-blue-eel-manage` with static assets |
| Address today | `jimhillr-blue-eel.pages.dev` | `jimhillr-blue-eel-manage.jim-hill-r.workers.dev`, and `blue-eel-manage.jimhillr.com` since [#1469](https://github.com/jimhillr/monorepo/pull/1469) |
| Address from now on | `blue-eel.jimhillr.com` (SUB-002, not added yet) | `manage.blue-eel.jimhillr.com` |
| Sign-in | None, ever | Auth0, with multi-factor sign-in |
| Browser storage | Learner names, progress and place in `localStorage` (`blue_eel/src/place.rs`, `progress.rs`) | Auth0 sign-in state in session storage (`auth_sdk/src/web.rs`) |
| Content Security Policy | `connect-src 'self'` only ([_headers](../../blue_eel_cloudflare/_headers)) | `connect-src 'self'` plus the Auth0 tenant ([_headers](../../blue_eel_manage/public/_headers)) |

`blue.eel.education` is the original Blue Eel on AWS, which Jim retired on
2026-12-08; it will 301 to our Blue Eel
([issue](../../issues/redirect-blue-eel-education.md)), so it plays no part
here. The label is `blue-eel`, not `blueeel`: SUB-002 takes it from the
Pages project name.

### The one-level limit Jim remembered

It was SUB-002: "Labels are kebab-case and one level deep:
`a.b.jimhillr.com` isn't covered by the zone's free certificate." The
cause is Cloudflare's Universal SSL, the free certificate every zone gets:
on a full-setup zone it covers `jimhillr.com` and `*.jimhillr.com` only
([Universal SSL limitations](https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/limitations/#hostname-coverage)).

The limit does **not** bind a Worker. A Workers custom domain gets its
own certificate for its exact hostname, "including multi-level
subdomains such as `realms.app.example.com`", and "no separate Advanced
Certificate Manager subscription is required"
([Workers custom domains, Certificates](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/#certificates)).
The management apps are Workers, so a second-level host costs $0.

It still binds Pages sites and redirect hosts, which are proxied records
under Universal SSL. Lifting it for them costs one of:

| Way | Money | Notes |
| --- | --- | --- |
| Advanced Certificate Manager, with Total TLS | From $10 a month for the zone ([Cloudflare plans](https://www.cloudflare.com/plans/)) | A paid add-on: a vendor budget under [cost decision 0002](../../../cost/docs/decisions/0002-vendor-budgets.md) and Jim's sign-off |
| Upload our own certificate | Business plan, $200 a month | Out of the question |
| Change the zone to a CNAME (partial) setup | $0 for certificates | Partial setup needs a Business plan |

So a nested host must stay a Worker: a management app that ever moved to
Pages, or a nested redirect, would need one of these first.

## Decision

1. **Blue Eel's management app is served at
   `manage.blue-eel.jimhillr.com`**, a Workers custom domain, and every
   product's management app follows the same shape:
   `manage.<site>.jimhillr.com`. Cookbook's moves to
   `manage.cookbook.jimhillr.com` with it.
2. **SUB-002 allows a second level for Worker hosts only:**
   `<role>.<site>.jimhillr.com`, where `<site>` is a host label the
   project already owns (or will own) and the Worker is
   `jimhillr-<site>-<role>`. Pages and redirect hosts stay one level
   deep, since Universal SSL can't serve them deeper for free.
3. **Never a route on the learners' host.** Nothing at
   `blue-eel.jimhillr.com` (or any later learner address) signs anyone
   in, talks to Auth0 or serves an adults' page. That host stays sign-in
   free and same-origin only.
4. **Each host stays its own origin (SUB-005).** Nesting makes it
   possible to scope a cookie to `blue-eel.jimhillr.com` so that both
   apps receive it. Nothing is ever scoped wider than the host that sets
   it, so the learners' app can never hand the adults' app a cookie, or
   the reverse.
5. **When Blue Eel is promoted to its own domain**
   ([product lifecycle](../../../standards/docs/product-lifecycle.md)),
   the shape carries over: the management app becomes `manage.` on that
   domain, free under that zone's Universal SSL.
6. **The move is infra work, filed as
   [infra/issues/nested-manage-hosts.md](../../../infra/issues/nested-manage-hosts.md)**:
   `zones.rs` has to tell a host's label from its Worker's name, and
   forgetting the two first-level hosts needs a `removed` block, which
   the synth can't write yet (IaC never destroys). The holder moves
   (Blue Eel, done 2026-12-13 in [#1507](https://github.com/jimhillr/monorepo/pull/1507) and its follow-up,
   Cookbook's retires instead, [one-app-with-authz](../../../cookbook/issues/one-app-with-authz.md))
   now name the nested hosts.

## Options considered

| | A. Route: `blue-eel.jimhillr.com/manage` | **B. Second level: `manage.blue-eel.jimhillr.com` (chosen)** | C. Own first-level host: `blue-eel-manage.jimhillr.com` |
| --- | --- | --- | --- |
| Money | $0 | $0 for the Worker custom domain; $10 a month only if a Pages or redirect host ever needs a second level | $0 |
| Certificate | Universal SSL | The custom domain's own certificate | Universal SSL or the custom domain's own |
| Origin and storage | **Shared with the children's app.** A script bug on the management pages could read learners' names and progress, and adults' sign-in state sits in the children's origin | Separate origin | Separate origin |
| Cookies and same-site | Same host, so any cookie either app sets reaches both | Separate host; a cookie scoped to the parent would reach both, which SUB-005 forbids. Nothing sets one today | Separate host. All `*.jimhillr.com` hosts are same-site to the browser in every option |
| Content Security Policy | Per-path headers in one site; the children's host would have to allow Auth0 for some paths | Each app keeps its own policy | Each app keeps its own policy |
| Auth0 | Callback on the learners' host, so Auth0 trusts the children's origin with adults' tokens | Callback on its own host | Callback on its own host |
| Cloudflare Access | Path-scoped app | Host-scoped, as for pane | Host-scoped, as for pane |
| Reads as | Part of the learners' app | Part of Blue Eel, and maps to `manage.<domain>` on promotion | A separate site |
| Work | About 2 PRs, and against decision 0018 item 4 and SPRK-006 | This decision, then about 1 infra PR and the holder moves | Already in `zones.rs` |

Option C was recommended first because it needed no change to a standard
accepted the same morning. The technical differences between B and C are
small, and Jim preferred the cleaner names of B.

## Downsides

- **Nested hosts must stay Workers.** Moving a management app to Pages, or
  pointing a nested redirect at it, would first need Advanced Certificate
  Manager (from $10 a month) or a move back to one level.
- **A wider cookie scope becomes possible.** SUB-005 forbids it, but a
  careless `Domain=blue-eel.jimhillr.com` would now reach both apps.
- **The two first-level hosts from #1469 linger** until the infra issue
  forgets them and the cleanup plan retires them.

## Cost at scale

"Projects" are products with a management app (Blue Eel and Cookbook now).

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (2 management apps) | $0 | DNS records in the `jimhillr.com` zone, about 15 of 200 while old and new hosts overlap | This PR (about $2) and the infra issue (about 1 PR) |
| 5x (10 management apps) | $0 | DNS records, about 64 of 200 with 0043's other hosts; one Worker per management app (decision 0018's budget) | About 1 small PR per new management app's host |
| 100x (200 management apps) | $0 for the Worker hosts; past 200 records the zone needs 0043's router or Pro at about $25 a month, which 0043 already revisits | DNS records, past 200; by then products are expected to be promoted to their own domains | Same, about 1 PR per app. If any nested host had to be Pages, $10 a month for Advanced Certificate Manager |

## Follow-up

- [infra/issues/nested-manage-hosts.md](../../../infra/issues/nested-manage-hosts.md)
  moves both management apps' hosts.
- [issues/one-app-per-product-with-authz.md](../../../issues/one-app-per-product-with-authz.md)
  keeps Jim's idea of one app per product with strong authorization in
  place of a separate management app, for later.
- [jimhillr-com-phase-4-move-to-subdomain](../../issues/jimhillr-com-phase-4-move-to-subdomain.md)
  names the learners' host `blue-eel.jimhillr.com`, as SUB-002 does.
