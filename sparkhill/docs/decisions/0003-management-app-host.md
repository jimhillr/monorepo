# 0003. Blue Eel's management app keeps its own first-level host, `blue-eel-manage.jimhillr.com`

- Status: Proposed (accepted when Jim approves its PR)
- Decided by: Jim
- Date: 2026-12-12
- Asked by: Jim, 2026-12-12 19:09 UTC: "Do we have a routing plan for
  the blue eel app versus management app? Should the management app be a
  subdomain of blueeel.jimhillr.com or a route? Or its own subdomain. I
  think there was a limitations somewhere around only one level of
  subdomain for some reason. Can we do a deep dive and make a suggestion"
- Builds on: [standards decision 0043](../../../standards/docs/decisions/0043-project-subdomains.md)
  and the [subdomain rules](../../../standards/docs/subdomains.md) (SUB),
  [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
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
| Address today | `jimhillr-blue-eel.pages.dev` | `jimhillr-blue-eel-manage.jim-hill-r.workers.dev` |
| Address under SUB-002 | `blue-eel.jimhillr.com` (not added yet) | `blue-eel-manage.jimhillr.com` (in [zones.rs](../../../infra/src/stacks/zones.rs) since [#1469](https://github.com/jimhillr/monorepo/pull/1469)) |
| Sign-in | None, ever | Auth0, with multi-factor sign-in |
| Browser storage | Learner names, progress and place in `localStorage` (`blue_eel/src/place.rs`, `progress.rs`) | Auth0 sign-in state in session storage (`auth_sdk/src/web.rs`) |
| Content Security Policy | `connect-src 'self'` only ([_headers](../../blue_eel_cloudflare/_headers)) | `connect-src 'self'` plus the Auth0 tenant ([_headers](../../blue_eel_manage/public/_headers)) |

`blue.eel.education` is the original Blue Eel on AWS, which Jim retired on
2026-12-08; it will 301 to our Blue Eel
([issue](../../issues/redirect-blue-eel-education.md)), so it plays no part
here. The label is `blue-eel`, not `blueeel`: SUB-002 takes it from the
Pages project name.

### The one-level limit Jim remembered

It is real, and it is SUB-002: "Labels are kebab-case and one level deep:
`a.b.jimhillr.com` isn't covered by the zone's free certificate." The
cause is Cloudflare's Universal SSL, the free certificate every zone gets:
on a full-setup zone it covers `jimhillr.com` and `*.jimhillr.com` only,
so `manage.blue-eel.jimhillr.com` served through a proxied record would
fail TLS ([Universal SSL limitations](https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/limitations/#hostname-coverage)).

What checking turned up is that the limit does **not** bind a Worker.
A Workers custom domain gets its own certificate for its exact hostname,
"including multi-level subdomains such as `realms.app.example.com`", and
"no separate Advanced Certificate Manager subscription is required"
([Workers custom domains, Certificates](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/#certificates)).
The management app is a Worker, so a second-level host would cost $0.

Lifting the limit for everything else (a Pages site or a redirect on a
second-level name) costs one of:

| Way | Money | Notes |
| --- | --- | --- |
| Advanced Certificate Manager, with Total TLS | From $10 a month for the zone ([Cloudflare plans](https://www.cloudflare.com/plans/)) | A paid add-on: a vendor budget under [cost decision 0002](../../../cost/docs/decisions/0002-vendor-budgets.md) and Jim's sign-off |
| Upload our own certificate | Business plan, $200 a month | Out of the question |
| Change the zone to a CNAME (partial) setup | $0 for certificates | Partial setup needs a Business plan, and DNS would leave Cloudflare's full setup |

None is needed for this decision.

## Decision

1. **The management app keeps its own first-level host,
   `blue-eel-manage.jimhillr.com`**, a Workers custom domain, as
   [#1469](https://github.com/jimhillr/monorepo/pull/1469) already set up
   and as Cookbook's management app does at `cookbook-manage.jimhillr.com`.
   Every management app follows the same pattern: `<site>-manage`.
2. **Never a route on the learners' host.** Nothing under
   `blue-eel.jimhillr.com` (or any later learner address) signs anyone in,
   talks to Auth0 or serves an adults' page. That host stays sign-in free
   and same-origin only.
3. **No second-level hosts for now.** SUB-002 stays one level deep. Its
   reason is reworded to say the limit is Universal SSL's, that Worker
   custom domains are not bound by it, and that one level is kept so
   every host reads the same and no host looks like it belongs to another.
4. **When Blue Eel is promoted to its own domain**
   ([product lifecycle](../../../standards/docs/product-lifecycle.md)),
   both apps move together to first-level names on that domain, for
   example the learners' app at the apex or `blue.` and the management
   app at `manage.`, each free under that zone's Universal SSL. That is
   decided with the promotion, not here.
5. Moving the app's holders to the new host (Auth0 callback and allowed
   origins, `DEPLOY_URL`, threat model, guide) stays the existing issue
   [workers-dev-off-blue-eel-manage-host](../../issues/workers-dev-off-blue-eel-manage-host.md),
   a credential change that waits for Jim.

## Options considered

| | A. Route: `blue-eel.jimhillr.com/manage` | B. Second level: `manage.blue-eel.jimhillr.com` | **C. Own first-level host: `blue-eel-manage.jimhillr.com` (chosen)** |
| --- | --- | --- | --- |
| Money | $0 (a Worker route in front of the Pages site, or the app moved into the Pages project) | $0 for the Worker custom domain; $10 a month only if a Pages or redirect host ever needs a second-level name | $0 |
| Certificate | Universal SSL | The custom domain's own certificate | Universal SSL or the custom domain's own; either is free |
| Origin and storage | **Shared with the children's app.** Any script bug on the management pages could read learners' names and progress from `localStorage`, and the adults' sign-in state sits in the children's origin | Separate origin | Separate origin |
| Cookies and same-site | Same host, so any cookie either app ever sets reaches both | Separate host, but the learners' host could set a cookie for `blue-eel.jimhillr.com` that the management app receives (cookie tossing). Nothing sets one today | Separate host. All `*.jimhillr.com` hosts are same-site to the browser in every option, which SUB-005 handles by never scoping anything to `.jimhillr.com` |
| Content Security Policy | Per-path headers in one site; the children's host would have to allow Auth0 for some paths, and one wrong `_headers` rule weakens both | Each app keeps its own policy | Each app keeps its own policy |
| Auth0 | Callback and allowed origin on the learners' host, so Auth0 trusts the children's origin with adults' tokens | Callback on its own host | Callback on its own host, already planned |
| Cloudflare Access | A path-scoped Access app is possible | Host-scoped, as for pane | Host-scoped, as for pane (not used today: experts sign in with Auth0) |
| Rules | Against decision 0018 item 4, SUB-005 and the spirit of SPRK-006 (an app for children that never signs anyone in) | Needs SUB-002 and decision 0043 amended, and `zones.rs` taught dotted labels | Already what SUB-002, 0043 and #1469 say |
| Consistency | Unlike Cookbook | Unlike Cookbook, and unlike every other host | Same as `cookbook-manage` and every Worker host |
| Work | About 2 PRs: route or merged build, path-aware CSP, Dioxus base path, Auth0 change | About 2 PRs: standard change, label support, Auth0 change | Already in `zones.rs`; the one existing holders issue |

What option B buys is that the name says "this belongs to Blue Eel".
`blue-eel-manage` says the same thing in one level, at no cost and with
no change to the standard.

## Downsides

- **The two hosts don't nest**, so nothing in the browser groups them;
  people reach the management app from a link Jim sends, never from the
  learners' app, so this costs nothing in practice.
- **Long labels.** `blue-eel-manage` is longer than `manage`; that is
  the price of one level.
- **The old address lingers** until the holders issue and `workers_dev =
  false` land, as for every Worker.

## Cost at scale

"Projects" are products with a management app (Blue Eel and Cookbook now).

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (2 management apps) | $0 | DNS records in the `jimhillr.com` zone, about 13 of 200 (both management hosts are already counted) | This PR (about $1); the move itself is the existing issue, about 1 PR |
| 5x (10 management apps) | $0 | DNS records, about 64 of 200 with 0043's other hosts; Workers in the account, one per management app (decision 0018's budget) | About 1 small PR per new management app's host |
| 100x (200 management apps) | $0 for hosts; past 200 records the zone needs the router of 0043 option C or Pro at about $25 a month, which 0043 already revisits | DNS records, past 200; by then products are expected to be promoted to their own domains, each with its own free zone | Same, about 1 PR per app; option B would add nothing but $10 a month per zone if a Pages host ever went two levels deep |

## Follow-up

- SUB-002's wording is corrected in this PR (the limit is Universal
  SSL's; Worker custom domains get their own certificate).
- [jimhillr-com-phase-4-move-to-subdomain](../../issues/jimhillr-com-phase-4-move-to-subdomain.md)
  now names the learners' host `blue-eel.jimhillr.com`, as SUB-002 does.
- [workers-dev-off-blue-eel-manage-host](../../issues/workers-dev-off-blue-eel-manage-host.md)
  is unchanged and does the move.
