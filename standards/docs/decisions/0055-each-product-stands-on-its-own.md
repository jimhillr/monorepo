# 0055. Each product stands on its own: its own name on sign-in, privacy, feedback, sponsorship, mail and admin, built from shared libraries

- Status: Accepted (Jim approved [PR 2121](https://github.com/jimhillr/monorepo/pull/2121), 2026-12-24)
- Date: 2026-12-24
- Deciders: Jim
- Asked by: Jim, 2026-12-24: "I want every product to look/feel as though
  it is it's own thing as much as possible. So a privacy concern should be
  related to a specific product unless a user wants it all deleted from
  every product. ... we should have everything we do be treated as though
  products are individual entities even when they share infrastructure.
  ... each sponsorship page should be it's own, each login, each privacy
  flow, each feedback mechanism, each everything. Now we can reuse code
  for this all over the place with whitelabeling. A good thought
  experiment would be, 'what would it take to move blue-eel.jimhillr.com
  to app.blue-eel.com for example. It should be a pretty easy move.' ...
  I think the privacy emails ending up in pane is likely not right, they
  should end up in the blue-eel admin interface. ... Pane is really just
  the portal for the dev plane, not really intended to do admin work for
  products. Consider what my user experience could be such that pane also
  surfaces just enough information to let me know something needs action
  in a product admin portal."
- Builds on: "Products are separate companies" in `AGENTS.md`,
  [0021](0021-tenant-scoped-product-data.md) (one database per product),
  [0026](0026-project-isolation.md) (project isolation),
  [planes](../planes.md) (few shared-plane services, libraries first,
  nothing calls into the dev plane),
  [0044](0044-one-app-per-product.md) (one app per product),
  [0048](0048-every-name-can-change.md) (every name can change),
  [auth_sdk 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)
  (admin is a role inside the app)
- Changes: [0027](0027-one-jimhillr-account.md) item 2,
  [design_system 0005](../../../design_system/docs/decisions/0005-privacy-inbox.md)
  items 1, 5 and 8, PRIV-201, PRIV-202 and PRIV-501 in
  [privacy-promises.md](../privacy-promises.md), "Receiving email" and
  EML-102 in [email.md](../email.md), and the privacy line in `AGENTS.md`.
  The full list is under [Rules that change](#rules-that-change).

## Context

The architecture already treats products as separate companies: each has
its own origin, API Worker, database and Auth0 application. What a person
sees and does has drifted the other way. The newest shared pieces all
speak as "jimhillr":

| Surface | Today | What a Blue Eel user meets |
| --- | --- | --- |
| Sign-in | One Auth0 tenant, one page at `account.jimhillr.com`, button "Sign in with jimhillr" (0027) | A jimhillr page in the jimhillr look; Blue Eel is named in one line |
| Sign-in email | From `sign-in@jimhillr.com`, name `jimhillr account`; Auth0 Free can't change the text | An email that never says Blue Eel |
| Privacy contact | One address, `privacy@jimhillr.com`, one shared Worker and database, listed in pane (design_system 0005) | A jimhillr address; Jim answers in pane, the dev plane's portal |
| Delete my account | One button deletes in every product at once (PRIV-202) | Leaving Blue Eel also empties Cookbook |
| Privacy page | One standard policy, operator "jimhillr" | Mostly fine: it is rendered per app from the app's `privacy.toml` |
| Feedback and help | Libraries; each product stores its own (feedback 0001) | Already Blue Eel's own |
| Sponsorship | One portal at `sponsor.jimhillr.com`; the sponsor picks an app | Leaves Blue Eel for a jimhillr site |
| Product mail | `blue-eel@jimhillr.com`, name `Blue Eel` | Close, but the address is jimhillr's |
| Admin | Roles and pages inside the app (auth_sdk 0006); privacy requests in pane | Jim does product admin work in two places |

So the libraries are in good shape and the live services have crept
toward the middle. The shared-plane services running today are the
account service, the privacy inbox, the sponsor portal and telemetry.

### The test: move blue-eel.jimhillr.com to app.blue-eel.com

What it would take today, from reading the repo:

1. The host is written out in about 40 files outside docs and tests (70
   lines in `sparkhill` alone, plus `infra`, `sponsor/apps.toml`,
   `standards/resources.toml`, `feedback` and `chores`). There is no one
   place that says what Blue Eel's address is.
2. A new zone, hosts and redirects in `infra` (already a known recipe,
   NAM-205 and SUB-006).
3. Auth0 callback and origin changes, a credential change Jim approves.
4. The Content Security Policy and `API_ORIGIN` for `api.blue-eel.com`.
5. Mail: `blue-eel@jimhillr.com` and `privacy@jimhillr.com` are on the
   wrong domain and the second isn't Blue Eel's to take along.
6. Privacy requests sit in a shared database beside every other
   product's, and are answered in pane.
7. Sponsorship stays behind on `sponsor.jimhillr.com`.
8. **Data on the device does not move.** A browser keeps a guest
   learner's practice under the old origin. A new origin starts empty.
   This needs a hand-over page whatever else we do, and nothing covers
   it today.

Items 1, 5, 6 and 7 are the drift this decision removes. Items 2 to 4
are already small. Item 8 is new work.

## Decision

Each item is a default Jim can change by PR.

### 1. The rule

**A product is its own entity in everything a person sees or does.** Its
name, look, address, mail, sign-in words, privacy contact, feedback,
sponsorship page and admin area are the product's. jimhillr is named in
two places only: as the operator ("Blue Eel is made by jimhillr", in the
footer and the privacy page, because the law wants the operator named),
and where something really is shared with other products, said once and
plainly ("Blue Eel uses a jimhillr account, so you may already have
one").

Sharing happens in code. A shared-plane library is whitelabeled: it
takes the product's identity and runs inside the product. A shared-plane
service is allowed only where a library can't do the job, and each one
left is listed in item 9 with its reason.

### 2. One identity file per product

Each product gets `docs/product.toml`: its display name, its site host,
its API host, its mail domain, its public addresses (privacy, help,
security), its sender name, its theme and its operator line. Everything
that shows or uses one of these reads it from there at build time:
the app, its Worker, `infra`'s hosts and mail rules, the privacy page,
the sponsor page, the evals.

`chores isolation` gains a check that fails a product whose own files
write out its host or a `@jimhillr.com` address anywhere else. Blue Eel
goes first. After that, moving its address is a change to one file, an
infra apply and the Auth0 callback approval.

This is a separate file from `docs/project.toml` on purpose: that file
decides who may approve a change, so it stays small and in the minting
review domain.

### 3. Each product has its own addresses, in the plus form

A product's mail address is `jimhillr.com`'s with the product's name as a
tag: `privacy+blue-eel@jimhillr.com`. A product with its own domain drops
the tag: `privacy@blue-eel.com`, and the old address keeps working for a
year.

This was the fallback. The first choice was an address on the product's
host, and its test mail got no answer (below).

| Form | Example | For | Against |
| --- | --- | --- | --- |
| Host (tried first) | `privacy@blue-eel.jimhillr.com` | Reads as Blue Eel's own; same shape as the site; each product gets its own sending reputation | **The test mail got no answer.** At most 30 mail domains in one zone |
| **Plus (chosen; Jim's example)** | `privacy+blue-eel@jimhillr.com` | **The test mail was answered.** A rule for the exact address can go to the product's own Worker, with no switch to turn on | Reads as jimhillr's inbox with a label; some forms refuse a `+` |
| Hyphen | `blue-eel-privacy@jimhillr.com` | A plain rule, like `privacy@` today | Reads as jimhillr's; 200 rules a domain |

**The trial, 2026-12-25.** A throwaway Email Worker answered mail to the
first two forms from the address each came to
([PR 2131](https://github.com/jimhillr/monorepo/pull/2131),
[PR 2213](https://github.com/jimhillr/monorepo/pull/2213)). Jim sent one
mail to both from an outside mailbox, about 10 minutes after the routing
went live.

| | Plus | Host |
| --- | --- | --- |
| Cloudflare took the setup | Yes | Yes, and the site kept serving. `MX` and SPF records appeared on the name although its own record is a proxied `CNAME` |
| An answer came back | Yes | No, within a few minutes |
| SPF, DKIM and DMARC on the answer | Not read one by one. It arrived, and `jimhillr.com` publishes `p=reject` | No answer to read |

Why the host form got no answer is unknown: the Worker kept nothing, so
we can't tell whether the mail or the answer was lost. Slow DNS is
possible, because the records were new. So is a refused answer: the name
had no DKIM record at `cf2024-1._domainkey`, where `jimhillr.com` has
one. Look there first if the host form is ever tried again.

What Cloudflare's docs say, read at the source on 2026-12-24:

- A subdomain can have Email Routing, with a rule per address and no
  catch-all ([subdomains](https://developers.cloudflare.com/email-service/configuration/subdomains/)).
- On a name with a proxied `CNAME`, "queries for other record types on the
  same name are not supported"
  ([record types](https://developers.cloudflare.com/dns/manage-dns-records/reference/dns-record-types/#proxied-cname-records)).
  In the trial, `MX` and `TXT` queries on such a name did answer.
- The subaddressing switch makes `user+anything@` match the `user@` rule. A
  rule for the exact plus address is separate and wins over it
  ([subaddressing](https://developers.cloudflare.com/email-service/configuration/email-routing-addresses/#subaddressing)).
  The trial's rule worked without the switch. If we ever want it, the
  provider has it as `support_subaddress` on
  `cloudflare_email_routing_settings`; we haven't set it from code.
- An answer sent with `reply()` must come from the domain that got the
  mail, and the mail must have passed DMARC
  ([email handler](https://developers.cloudflare.com/email-service/api/route-emails/email-handler/#reply-to-emails)).

**`blue-eel.jimhillr.com` stays on for Email Routing, with no rule**, so
mail to it bounces. It can't be deleted safely: in provider 5.30.0 the
delete call leaves the name out
([source](https://github.com/cloudflare/terraform-provider-cloudflare/blob/v5.30.0/internal/services/email_routing_dns/resource.go)),
and without a name it turns Email Routing off for all of `jimhillr.com`,
`privacy@` included. `infra` refuses any plan that tries.

No page shows a product's address until that product's own inbox answers
there ([to-do](../../../design_system/issues/privacy-inbox-as-a-library.md)).

### 4. Privacy belongs to the product

1. **The inbox is a library.** `privacy_inbox` stops being one shared
   Worker. Its code (the door checks, the store, the automatic answer,
   the sweep) becomes a library a product's own API Worker mounts, with
   the messages in the product's own database. Cloudflare routes
   `privacy+<product>@jimhillr.com` straight to that Worker.
2. **Requests are answered in the product's admin area**, by a person
   holding the product's admin role. Pane no longer lists, opens or
   closes them.
3. **The automatic answer and the help page are the product's**: its
   name, its buttons, built from its own `[rights]` table in
   `docs/privacy.toml` (risk decision 0005, in review).
4. **Delete starts with this product.** In Blue Eel the button is
   **Delete my Blue Eel account**. It removes everything Blue Eel holds
   and leaves other products alone. The confirm screen then says which
   of two cases the person is in:
   - They use no other product: "This also deletes your sign-in." The
     jimhillr account goes too, so nothing is left behind.
   - They use others: "Your sign-in also works in Cookbook, so it stays.
     **Delete everything in every jimhillr app instead**" is offered as
     the second, explicit choice. That is today's PRIV-202 path.
   The 90 days to undo and the sweep stay as they are.
5. **A request about another product still counts.** One operator is one
   controller in law, so mail sent to Blue Eel's address about Cookbook
   is answered, not refused. Jim is admin of both, so he answers it
   where it arrived and acts in the other product's admin area. Products
   never pass requests to each other.
6. **`privacy@jimhillr.com` stays** for what belongs to no product: the
   shared account itself and the jimhillr site. It is the only inbox the
   shared Worker keeps. Where Jim answers those is question 3 below.

### 5. Sign-in names the product

The user base stays shared (0027 stands: one account, one free plan, one
sign-on). What changes is whose name is on it.

| Stage | When | What the person sees | Cost |
| --- | --- | --- | --- |
| **A. Words** | Now, on Auth0 Free | In the app: **Sign in to Blue Eel**, with "Blue Eel uses a jimhillr account. You may already have one." On the hosted page: the title and text name Blue Eel through Auth0's `${clientName}`; the look is neutral, not the jimhillr site's | $0 |
| B. Look | If Auth0 is ever paid for another reason | A page template that picks the product's logo and colors from the application | From about $35 a month (Essentials, unverified) |
| C. Own sign-in | When a product is promoted to its own domain | Its own tenant and `login.<its domain>`, by the existing [migration guide](../../../infra/docs/auth0-user-pool.md) | $0 on its own free plan |

What Free can't give, checked 2026-12-24: the page address stays
`account.jimhillr.com` (several custom domains in one tenant is an
Enterprise feature), the logo and colors are one set for the tenant
(page templates answered 402 on 2026-12-15), and the text of
verification and reset emails can't be edited. So in stage A the page
and its emails are honestly the shared account's, and the product's name
is in the words around them. We don't pay $35 a month for looks alone
(auth_sdk decision 0005 item 3 already says so).

The daily account cleanup (auth_sdk decision 0009) is unchanged: it is
about the shared account, and no product needs to know about it.

### 6. Sponsorship is a page of the product

Each product has its own **Sponsor Blue Eel** page on its own host, in
its own look, from the `sponsor` library mounted in its API Worker. One
Stripe account stays behind it, because a Stripe account belongs to one
legal entity and that is jimhillr.

The page keeps Jim's 2026-12-08 rule and says so in one line: "Blue Eel
is one of the jimhillr apps. Sponsorships pay for all of them for now."
The sponsor's choice of app is still recorded. `sponsor.jimhillr.com`
stays as the page for the whole suite. No live key is turned on by this
(Jim, 2026-12-09).

### 7. Feedback and help

Already right: libraries, mounted per product, stored per product
(feedback 0001). One change: the staff inbox for feedback and support
requests sits in the product's admin area beside privacy requests
(item 8), not anywhere shared.

### 8. One admin area per product, one strip in pane

**In each product:** an **Admin** area, the same in every product
because it is one library: an inbox with Privacy requests, Support
requests, Feedback and Access requests (and, in a product with experts,
their answers and notes), then the product's own pages
(Experts, Flags and so on). Jim learns it once. His one jimhillr account
holds the admin role in each product, and single sign-on means opening
a second product's admin area doesn't ask for a password again.

**Between products and pane:** each product's API Worker answers one
private call, `attention()`, with counts and dates only:

```json
{ "privacy": { "open": 2, "oldest_due": "2027-01-05" },
  "support": { "open": 1 }, "feedback": { "new": 3 }, "access": { "open": 0 } }
```

No names, addresses or text ever cross. Pane calls it (the dev plane may
call into a product; a product never calls pane, planes rule 4) over a
service binding, so the call has no public address.

**In pane:** Today gets one strip, **Products**, with a row per product
that has anything open:

| Product | Needs you | Oldest due | |
| --- | --- | --- | --- |
| Blue Eel | 2 privacy requests, 1 support request | Jan 5 | Open Blue Eel admin |
| Cookbook | 1 access request | | Open Cookbook admin |

A row turns red when something is late. The button opens the product's
admin inbox. Pane shows that something needs him and where; it never
shows what, and nothing is done in pane. If pane is down, every product
still works and Jim can open any admin area directly. A product that
leaves takes its admin area with it and pane loses one row.

The privacy light Jim approved on 2026-12-24 becomes the red state of
this strip, one per product.

### 9. The shared-plane services that remain

| Service | Why it can't be a library | What a user sees of it |
| --- | --- | --- |
| Auth0 tenant and `account.jimhillr.com` | One account and one free plan across products (0027) | The sign-in page, named for the product in words (item 5) |
| Account service | It alone holds the Auth0 key that can delete users; no product should (auth_sdk 0008) | Nothing |
| Stripe account | One legal entity | The product's own sponsor page in front of it |
| Cloudflare account and the `jimhillr.com` zone | Cost: one free account | Nothing |
| Telemetry Worker | Existing; not reviewed here | Nothing; an existing [to-do](../../../telemetry/issues/planes-decide-telemetry-plane.md) asks whether it should become a library |
| `privacy@jimhillr.com` inbox | Only for the account and the jimhillr site | The jimhillr site's own contact |
| `sponsor.jimhillr.com` | The suite's own page | The jimhillr site's own sponsor page |

Leaving: the privacy inbox as the inbox for every product, and pane as
the place product requests are answered.

### 10. Where the shared code lives

Jim, 2026-12-24: "auth_sdk is intended to be a generic library for doing
auth against any idp and intended to be used within products/applications,
not the landing ground for all auth concerns in our shared plane."

`auth_sdk` has grown four jobs. They split into four shared-plane
projects, one job each:

| Project | Kind | Holds | From `auth_sdk` today |
| --- | --- | --- | --- |
| `auth_sdk` | Library | Signing in against any OpenID provider, and checking its tokens. Nothing about jimhillr, Auth0's management API, roles or flags | `src/` (web and native flows), `token_check/` |
| `account` (new) | Service, with a library products mount | The shared jimhillr account: the account service, Delete my account, first sign-in and the daily cleanup, changing an email, the Auth0 tenant choices and the way out of Auth0 | `account_worker/`, `account/`, decisions 0004, 0005, 0008, 0009, the `first-sign-in-*`, `delete-account-*`, `auth0-*`, `second-factor-*`, `self-hosted-sign-in-selection` and `own-user-id` to-dos |
| `access` (new) | Library | Who may do what inside a product: access levels, the admin role and its pages, and the Admin area of item 8 | `authz/`, `access_ui/`, decisions 0001, 0002, 0003, 0006, the `admin-in-app-*`, `cedar-*` and `access-*` to-dos |
| `flags` (new) | Library | Per-user flags, personas and rollout | `edge_flags/`, the flags reader in `src/`, decision 0007, the `distribute-*` to-dos |

`account` is the one service, for the reason in item 9. `access` and
`flags` are libraries a product runs itself. `iam` stays what it is: the
dev plane's permissions for our own tokens and accounts.

Order, so open branches aren't broken:

1. **From now, nothing new that isn't sign-in goes into `auth_sdk`.**
   Work already open there (PR 2110, the first sign-in build, admin
   roles in the app) lands where it is.
2. **`account` is created by the first new piece of account work**, the
   decision on changing an account's email, as its decision 0001, with
   the project files a new project needs.
3. **Move the account records**: decisions and to-dos, once PR 2110 has
   landed. A pure move with links fixed; moved decisions take the next
   `account` numbers and say what they were.
4. **Move the account code** (`account_worker/`, `account/`) when no open
   branch touches it. A pure move: Worker names, resource IDs and crate
   names stay, so nothing redeploys differently. Crates are renamed
   later, one PR.
5. **`access`**, the same way, after admin roles in the app lands.
6. **`flags`**, the same way, when the rollout work is quiet.

Each move is its own PR with no change in behavior, and the coordinator
picks the moment. The to-dos this decision adds under `auth_sdk/issues/`
are carried by moves 3 and 5.

`own-user-id` moves to `account` and matters more now: a product that
keys its data by its own user id, with a table linking it to the account
ID, can change sign-in vendor or leave the shared account without
touching its data. It links by account ID, never by email, because an
email can change hands.

Jim, 2026-12-24: "it is pretty important that we don't use emails as
keys or references anywhere in our databases." So no table in any
product, and no request or inbox item in the Admin area, is keyed by or
refers to a person by email; it holds the user id, and a name or email
shown beside it is looked up for display and never trusted as the
reference. The identity check in `chores isolation` (item 2) is where a
check for this belongs.

## What the move takes after this

**New address, same accounts** (`blue-eel.jimhillr.com` to
`app.blue-eel.com`): buy the domain; change `docs/product.toml`; one
infra apply adds the zone, hosts, mail and year-long redirects; Jim
approves the Auth0 callback change; the old host serves a hand-over page
that carries a guest learner's practice across
([to-do](../../../sparkhill/issues/blue-eel-move-drill.md)). About 2 PRs
and 15 minutes of Jim's time. The privacy inbox, admin area, sponsor
page and feedback come along because they are already Blue Eel's.

**Its own company**: the existing migration guides for the Cloudflare
account and the Auth0 tenant, unchanged, plus its own Stripe account.

We prove the first one with a drill on a spare host before anyone needs
it.

## Rules that change

| Rule | Today | Becomes |
| --- | --- | --- |
| 0027 item 2 | "Sign in with jimhillr"; hosted page says "jimhillr account" | "Sign in to <product>", with the shared-account note; items 1, 3, 4 and 5 stand |
| design_system 0005 items 1, 5, 8 | One address, one shared Worker, pane is the task list | An address and inbox per product, answered in its admin area; the shared Worker keeps only `privacy@jimhillr.com` |
| PRIV-201, PRIV-202 | Delete my account deletes in every product | Delete this product first; everywhere is the explicit second choice; the sign-in goes when no product is left |
| PRIV-203 | A person can delete one product's data and keep the account | Becomes the default path, so it merges into PRIV-201 |
| PRIV-501 and the privacy line in `AGENTS.md` | Mail shows in pane as a human task | Mail shows in the product's admin area; pane shows a count |
| email.md "Receiving email", EML-102 | One public address for every product | An address per product, in the plus form |
| risk 0005 (PR 2105, in review) | One inbox, lanes and a light in pane, one test | Lanes, clock and test per product; the light is the pane strip |
| subdomains.md | A host is a line in `zones.rs` | The line is generated from `docs/product.toml` |
| sponsor requirements | One portal | A page per product from the library, plus the suite page |
| pane user guide | "privacy@ requests" on Today and Human issues | The Products strip |

Not changed: Jim's sponsorship rule (money is for the whole suite), the
one shared account, one app per product, and "nothing calls into the dev
plane".

## Options

| Option | Money now, 5x, 100x | For | Against |
| --- | --- | --- | --- |
| A. Keep shared services, give each a product skin | $0, $0, $0 | Least to build | One database holding every product's requests; a move still leaves things behind; pane keeps doing product admin |
| **B. Libraries run inside each product; a short named list of shared services** | **$0, $0, $0** | **A product carries everything it shows; the move is small; fits the planes rules** | **About 12 PRs; each product's Worker grows a little** |
| C. Separate vendors per product now (own Auth0 tenant, own Cloudflare account) | $0, $0, $0 in fees | Fully separate today | One account per product for every user, no single sign-on, a set of tokens to rotate per product; Jim asked to keep one login |

## Cost at scale

Scale is products with users. Everything here is inside plans the
account already has (Workers Paid, Auth0 Free).

| Scale | Products | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 5 | $0 | None near. No new Workers: the inbox and sponsor page ride in each product's API Worker | About 12 PRs in all |
| 5x | 25 | $0 | Cloudflare allows 200 mail rules a domain; at two addresses a product that is 50 | About 1 PR per new product, from the libraries |
| 100x | 500 | $0 for this design, plus about $1 a month per product that has its own domain | The 200 mail rules and the zone's 200 DNS records are long passed: products with users have their own domains and zones by then (decision 0029). Auth0's shared 25,000 users is the first real bill | The same per product |

Jim's time is the other cost. Today: one list in pane. After: one strip
in pane and an inbox per product, one tap apart. At 25 products that is
still one strip.

## Questions for Jim

Approving the PR takes the default for each.

1. **Address form.** Default: `privacy@blue-eel.jimhillr.com`, falling
   back to your `privacy+blue-eel@jimhillr.com` if the test mail fails.
   It got no answer on 2026-12-25, so it is the plus form (item 3).
2. **Sign-in look.** Default: stay on Auth0 Free with the product named
   in words and a neutral page. The other choice is about $35 a month
   for a page that wears each product's logo and colors.
3. **Where you answer `privacy@jimhillr.com`** (the account and the
   jimhillr site). Default: it stays in pane for now, as the one
   exception, until the jimhillr site has an admin area of its own.
4. **Delete.** Default: this product first, as in item 4. Each product
   then needs its handler before the button shows there.
5. **The sponsor line.** Default: "Blue Eel is one of the jimhillr apps.
   Sponsorships pay for all of them for now."

## To-dos

In order. The first three unblock the rest. The folder moves of item 10
are sequenced by the coordinator and have no to-do files.

1. [product-mail-address-spike](../../../infra/issues/product-mail-address-spike.md):
   tried 2026-12-25, result in item 3; the address itself waits for 4
2. product-identity-file: done, every product people use has its
   [`docs/product.toml`](../product-identity.md)
3. admin-attention-counts: done, the [`access`](../../../access/README.md)
   library, in Blue Eel first
4. [privacy-inbox-as-a-library](../../../design_system/issues/privacy-inbox-as-a-library.md)
5. [delete-this-product-first](../../../auth_sdk/issues/delete-this-product-first.md)
6. [sign-in-names-the-product](../../../auth_sdk/issues/sign-in-names-the-product.md)
7. products-strip: done, [`pane/model/src/products.rs`](../../../pane/model/src/products.rs)
8. [sponsor-page-per-product](../../../sponsor/issues/sponsor-page-per-product.md)
9. [blue-eel-move-drill](../../../sparkhill/issues/blue-eel-move-drill.md)

Telemetry already has its own to-do,
[planes-decide-telemetry-plane](../../../telemetry/issues/planes-decide-telemetry-plane.md).

## Downsides

- **More places for Jim to look**, softened by the strip but real.
- **The sign-in page and its emails still say jimhillr** until a product
  has its own tenant. Stage A is words, not a full costume.
- **The delete flow is harder to explain** than "everything, everywhere".
  The confirm screen has to say which case the person is in, and tests
  must cover both.
- **A product address changes once more** when the product gets its own
  domain. The old one keeps working for a year.
- **Each product's Worker holds more**: an inbox, a sponsor page, the
  attention call. All library code, but a bug in the library is now in
  every product at once.
- **The address still says jimhillr** until a product has its own domain.

## Sources

Read 2026-12-24 through search, because Cloudflare's and Auth0's docs
don't open from an agent session; each figure should be re-read at the
source by the to-do that relies on it.

- Cloudflare, [subaddressing in Email Routing](https://developers.cloudflare.com/changelog/2025-07-21-subaddressing/):
  off by default, turned on in Email Routing settings; a rule for the
  exact `user+detail@` address wins over the `user@` rule.
- Cloudflare, [Email Service limits](https://developers.cloudflare.com/email-service/platform/limits/):
  200 routing rules a domain, 30 mail domains a zone.
- Auth0, [multiple custom domains](https://auth0.com/docs/customize/custom-domains/multiple-custom-domains):
  Enterprise only, in Early Access.
- Auth0 page templates on Free: our own 402 on 2026-12-15
  (`infra/src/stacks/auth0_branding.rs`).
- Auth0 Essentials price: $35 a month for 500 users on most pricing
  pages, $23 on one; unverified.
