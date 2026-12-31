# 0002. One access pattern for every app: a sealed admin appoints access levels in the management app

- Status: Accepted (Jim chose "Approve as written" in the project thread, 2026-12-09)
- Amended by: [decision 0006](0006-admin-is-an-in-app-role.md) (accepted 2026-12-14): the admin is an in-app level, bootstrapped once, never fewer than one, and no longer a sealed grant
- Decided by: Jim
- Date: 2026-12-09
- Builds on: [decision 0001](0001-roles-in-the-repo-sealed-grants.md)
  (public role schemas, sealed grants, the `auth_sdk_authz` check), which
  this narrows; [sparkhill decision 0002](../../../sparkhill/docs/decisions/0002-blue-eel-accounts-and-roles.md)
  (Blue Eel's admin and domain experts), which this generalizes;
  [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  (modes per user, set in each project's management app);
  [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (product data in tenant-scoped tables);
  [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md)
  (post-quantum wherever feasible)

## Context

Jim, 2026-12-09: "So for cookbook, maybe we should use the exact same
architecture as blue eel where there is one admin who can give access to
other domain experts. Maybe this is just a generic authZ pattern we use
everywhere so we can have a common authZ library for handling it with
feature flags for the different levels we need."

Today the two apps with management access do it two ways:

| App | Who appoints | Where "who holds it" lives | Check |
| --- | --- | --- | --- |
| Cookbook | Jim, in the Auth0 dashboard ([runbook](../../../standards/docs/runbooks/assign-cookbook-manager-role.md)); phase 4 of decision 0001 would make each curator a sealed grant, one PR per person | Auth0 role `cookbook-manager` | The `manage:cookbook` claim in `cookbook/manage_worker` |
| Blue Eel (designed, not built) | Jim is the admin as a sealed grant; he appoints domain experts from the management app | Admin in the repo, experts in Blue Eel's D1 tenant | `auth_sdk_authz` against `sparkhill/authz/schema.zed` |

Blue Eel's shape is the better one for every app: the one person who
holds all power is reviewed in the repo, and everyone else is appointed
in seconds, without a PR, by that person. Each new app shouldn't build it
again, and the two apps shouldn't drift.

### What "feature flags for the different levels" means here

Two things in the repo are called flags, and Jim's sentence fits both:

1. **The levels an app needs are chosen per app, not fixed.** Cookbook
   needs a curator; Blue Eel needs a domain expert; a later app may need
   a viewer or a moderator. Each app declares its own levels and the
   library handles them all the same way. The library's own parts
   (sealing, appointing, the shared page) are Cargo features, so an app
   compiles only what it uses.
2. **Turning a level on for a person happens at runtime, with no git,**
   the way a mode is set for a user in decision 0018. The admin picks a
   person and a level in the management app.

What this decision does **not** do is store access levels as decision
0018 modes. Its item 7 says "modes never grant permissions", for good
reason: modes are tuned freely by app managers, can expire, fall back to
code defaults when the flags Worker is down, and are read in the browser.
Access must fail closed, be checked on the server, and have its own
history. So levels look and feel like per-user flags in the management
app, but are stored and checked as authorization.

## Options

| # | Option | Money now | Verdict |
| --- | --- | --- | --- |
| 1 | Each app keeps its own way (Cookbook on Auth0 roles or one sealed grant per curator, Blue Eel its own Experts page) | $0 | Rejected: two designs to secure and maintain, and every new app picks again |
| 2 | Access levels as decision 0018 modes in the flags Worker | $0 | Rejected: breaks 0018 item 7; a flags outage or code default could grant or drop access; modes are read client-side |
| 3 | Every person as a sealed grant in the repo (decision 0001 as written) | $0 | Rejected for appointees: a PR, Jim's review and a deploy for each curator, and it can't be done "from within the management app" as Jim asked for Blue Eel |
| 4 | **One shared pattern in `auth_sdk`: the admin is a sealed grant; the admin appoints each app's own levels in its management app; appointments are rows in the app's own D1 tenant; one schema and one check** | $0 | **Recommended** |
| 5 | A hosted authorization service now: AuthZed Cloud, Permit.io, or Okta FGA | AuthZed Cloud free under 1 million requests or relationships, then usage-based from about $2 an hour; Permit.io free to 1,000 monthly active users and 2,000 role assignments, then from about $150 a month (both unverified, from their pricing pages) | Rejected now: a new vendor (needs Jim's sign-off), user IDs at a third party, and a network call on every check, for tens of appointments. They are the SaaS seats in the vendor register |
| 6 | SpiceDB self-hosted | $0 software; a running service and a datastore, about $2 to $5 a month on FluxCloud | Rejected now, as in decision 0001; it is the self-hosted fallback, and our schema copies over unchanged |

## Decision

1. **Every app with management access uses one pattern, built once in
   `auth_sdk`.** Three kinds of relationship, one schema, one check:

   | Kind | Who holds it | Where it lives | How it changes |
   | --- | --- | --- | --- |
   | **Admin** | Jim, one per app (the owner) | One sealed grant in the repo, `<project>/authz/grants/admin/owner-1.sealed` (decision 0001 items 3 to 6) | A reviewed PR; Jim's approval as a credential change |
   | **Appointed levels** (curator, domain expert, ...) | People the admin chooses | Rows in the app's own tenant in `jimhillr-products` (decision 0021) | The admin, in the app's management app, at once |
   | **User-made relationships** (Blue Eel's guardians, educators, programs) | Users themselves | Product data in the same tenant | The product's own flows (sparkhill decision 0002); optional, only apps that need it |

   Code asks only for permissions (`appoint`, `tune`, `manage`), never a
   role name, as decision 0001 item 2 says.

2. **The admin is the only sealed grant.** Under this pattern
   `grants/` holds only `admin/`; a sealed grant for any other relation
   fails the audit (AUZ-008). The deploy writes the admin into the
   `AUTHZ_RELATIONSHIPS` Worker secret as decision 0001 item 6 says, so
   the admin can always sign in, even when D1 can't be reached, and no
   database edit can make anyone an admin.

3. **Each app declares its levels in two public files.** The schema gets
   a standard part, and a small TOML file names the levels people can be
   given, in plain words for the management app's page:

   ```zed
   definition user {}

   definition cookbook {
     relation admin: user
     relation curator: user

     permission appoint = admin
     permission manage = curator + admin
     permission view = manage
   }
   ```

   ```toml
   # cookbook/authz/levels.toml
   [[level]]
   relation = "curator"
   name = "Curator"
   description = "Edits recipes, the weekly menu and the cooking log."
   ```

   Rules, checked by `chores authz check` (new AUZ-006 to AUZ-008) and by
   the library when it loads:
   - The app's main type has `relation admin: user` and
     `permission appoint = admin`, and nothing else uses `admin` (AUZ-006).
   - Every level in `levels.toml` is a relation on that type that takes
     `user`, and `admin` is never a level (AUZ-007).
   - Adding or removing a level is a code change (the schema, its
     examples and the levels file), reviewed like any other. Giving a
     level to a person is not.

4. **The library grows by Cargo features, so each app takes only what it
   needs.** `auth_sdk_authz` stays dependency-free by default:

   | Feature | What it adds | Who turns it on |
   | --- | --- | --- |
   | (none) | Schema, relationships, `check` | Every app |
   | `seal` | Sealing and opening grants (exists) | `chores`, pane, deploy jobs |
   | `levels` | Parses `levels.toml`; the `Appointments` logic: access requests, appoint, change level, remove, history, merging appointed rows with the sealed admin into one `Authorizer`; storage behind a small trait | Management Workers |
   | `d1` | The `Appointments` store on D1 (`worker` crate), with the tables and migrations below | Management Workers on Cloudflare |

   The shared **People and access** page (requests waiting, people and
   their level, history) is a Dioxus component in a new crate,
   `auth_sdk/access_ui`, that each management app mounts. It shows only
   for someone with `appoint`. A Workers-free storage trait keeps the
   second and third vendor seats (item 10) a new adapter, not a rewrite.

5. **Appointments are rows in the app's own tenant.** Three tables, each
   prefixed with the app's tenant (decision 0021) so one export moves an
   app out:
   - `<tenant>_access_requests (sub, email, requested_at)`: written when
     a signed-in person without access presses **Request access** on the
     "no access" page (amended 2026-12-12 at Jim's ask, from "opens the
     management app": [plan](../plans/2026-12-request-access-button.md)). The email
     comes from their ID token and is only there so the admin can tell
     who is asking. A declined or stale (30 days) request is deleted.
   - `<tenant>_appointments (sub, relation, email, appointed_by,
     appointed_at)`: one row per person; the email is refreshed at each
     sign-in and deleted with the row.
     Amended 2026-12-27
     ([standards decision 0056](../../../standards/docs/decisions/0056-account-ids-not-emails.md)):
     a request may also hold the `name` they gave, and an appointment holds
     a `label` the admin wrote in place of the email, so no email is kept
     once a request is answered. Blue Eel's tables have both, and keep
     filling the email until
     [its next step](../../../sparkhill/issues/blue-eel-emails-2-stop.md).
   - `<tenant>_access_history (id, at, actor_sub, sub, before, after,
     reason, prev_hash, hash)`: append-only (SQLite triggers refuse
     updates and deletes, as decision 0018 does), holding `sub`s but no
     emails, and hash-chained with SHA-256 so a row edited through a
     deploy token breaks the chain, which the weekly digest checks.
     Amended 2026-12-30: a product may end rows three years old in its
     daily sweep, so no account ID stays for ever.
     `<tenant>_history_starts (log, id, hash)` keeps the number and hash
     of the last row that went, and the chain goes on from there. The
     delete trigger refuses a younger row, or one the start doesn't cover.

   Every change to `appointments` and its history row is one D1 batch.
   Items 9 and 10 of sparkhill decision 0002 (find by email, store by
   `sub`, no Management API credential) apply to every app.

6. **Checks fail closed and take effect at once.** A management Worker,
   on each `/api/*` call: verifies the Auth0 access token (the shared
   `auth_sdk_token_check`), reads the caller's appointment row from D1,
   adds the sealed admin from its secret, and asks `check`. No row, a D1
   error or a row naming a relation the schema doesn't have all mean
   "no", except for the admin, who comes from the secret. Removing
   someone takes effect on their next request, so decision 0001's revoke
   workflow is needed only for the admin.

7. **Only the admin appoints, for now.** `appoint = admin`. An app that
   later wants a level that can appoint others (a lead curator) adds it
   to the schema in a reviewed PR; the library reads `appoint` from the
   schema, not from code.

8. **The app manager of decision 0018 becomes an appointed level.** An
   app with modes adds a level (for example `relation app_manager: user`
   with `permission set_modes = app_manager + admin`), and the flags
   Worker's `/v1/manage/*` checks the app's `set_modes` permission through
   its management Worker instead of an Auth0 `manage:{app}` permission. So
   no app needs Auth0 roles at all, and decision 0018 item 6 is fully
   replaced.

9. **Appointments are backed up with the rest of D1, not copied into
   the repo** (Jim, 2026-12-09: "I don't see a reason to keep a
   backup..we have a database backup and disaster recovery plan
   already"). The access tables are in `jimhillr-products`, so they are
   covered by the reliability domain's plan:
   [reliability decision 0003](../../../reliability/docs/decisions/0003-backups-and-disaster-recovery.md)
   and [decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)
   (D1 Time Travel for 7 days, then nightly post-quantum encrypted exports
   in a locked R2 bucket for a year, with restore drills). That plan is
   proposed and not yet on, so each app's phase that creates its access
   tables adds `jimhillr-products` to the nightly export list if it isn't
   there yet. Until the exports are on, Time Travel is the only cover;
   losing every appointment would still leave the admin able to sign in
   (from the Worker secret) and appoint people again.

10. **Vendor seats** ([vendor register](../../../reliability/docs/vendors.md)
    row 19, Authorization). The port is the SpiceDB schema and
    relationship format plus `check(subject, permission, resource)`:
    - **SaaS A, `named`:** AuthZed Cloud (managed SpiceDB). The schema
      and relationships load unchanged.
    - **SaaS B, `named`:** Permit.io. Needs a small adapter from our
      schema to its resource roles.
    - **Self-hosted, `designed`, `on` once Cookbook moves:** our
      `auth_sdk_authz` in each product's Worker, with appointments in D1.
      It runs on whatever compute and data seats rows 3 and 4 give it,
      so it moves with them. SpiceDB on FluxCloud (`named`) is its
      fallback when a schema needs arrows or caveats.
    The triggers to turn another seat on are decision 0001's (arrows or
    caveats, more relationships than a Worker can read per request
    quickly, or a product promoted to its own company that wants a hosted
    service). Any of the three is a new vendor and needs Jim's sign-off.

11. **Post-quantum where feasible.**
    - The admin grant is sealed with X-Wing (X25519
      with ML-KEM-768) and AES-256-GCM, as decision 0001 item 4.
    - Browsers reach the management Workers over Cloudflare's TLS, which
      negotiates hybrid X25519MLKEM768 by default.
    - The history chain uses SHA-256, which needs no post-quantum
      replacement.
    - **Exception:** Auth0 signs access tokens with RS256 and offers no
      post-quantum signature. It is listed in the cryptography inventory
      as a classical-only use until Auth0 offers ML-DSA or a second
      sign-in seat (vendor register row 7) does.

## Migration

Both apps move in small phases, each its own issue file (epic "One
access pattern"). Nothing breaks in between: Cookbook keeps reading its
Auth0 claim until its new check is live.

**Shared (auth_sdk)**

1. [`levels` and `d1` features](../../authz/README.md#appointed-access-levels) (built 2026-12-09):
   `levels.toml`, AUZ-006 to AUZ-008, the `Appointments` logic and its D1
   store with migrations, tests for fail-closed, the batch write, the
   append-only triggers and the hash chain.
2. [The People and access page](../../access_ui/README.md) (built 2026-12-12):
   `auth_sdk/access_ui`, with its threat model, evals and a user guide
   section for admins. Its "no access" page records a request only once
   the Worker can read a verified email
   (`auth_sdk_token_check`'s `User.email`, built 2026-12-13).
3. Unchanged and still needed: a key per product (the `authz-key` mint, [runbook](../../../standards/docs/runbooks/authz-keys.md))
   (decision 0001 phase 3, a credential change for Jim), for the admin
   grant.

**Blue Eel** (nothing built yet, so it adopts the shared pieces as it is
built; sparkhill decision 0002 already has this shape):

- [blue-eel-manage-2](../../../sparkhill/issues/blue-eel-manage-2-infra-and-auth0.md)
  adds `sparkhill/authz/levels.toml` with `domain_expert` beside the
  schema and Jim's admin grant.
- [blue-eel-manage-3](../../../sparkhill/blue_eel_manage/README.md) (built 2026-12-12)
  mounts the shared People and access page as its Experts page instead
  of building one, and uses the `levels` and `d1` features.
- Parents, educators and schools stay Blue Eel's own product data, on the
  same check.

**Cookbook** (live today on the Auth0 role):

1. [Cookbook moves to the access pattern](../../../cookbook/issues/authz-phase-4-cookbook-grants.md)
   (replaces decision 0001's phase 4): `cookbook/authz/schema.zed`,
   `examples.txt` and `levels.toml` (curator); Jim's admin grant, sealed
   by a one-off workflow from his Auth0 `sub`; the cookbook tenant's three
   tables and its `docs/isolation.md` entry; `manage_worker` checks
   `manage` through `auth_sdk_authz` and fails closed; the "no access"
   page records a request; the People and access page.
2. Jim's curator signs in, lands on "no access", and Jim approves them on
   the People and access page: a one-time human task with a runbook,
   added in that phase's PR. Nobody types an ID.
3. The Worker stops reading `manage:cookbook`; then
   [retire Auth0 roles](../../../infra/issues/authz-phase-5-retire-auth0-rbac.md)
   (decision 0001 phase 5), the `auth0-cookbook-managers` settings check
   and the role runbook.

Item 8 (flags managers become a level) is replaced by
[decision 0007](0007-per-user-flags-and-personas.md): flags live in each
product's own D1, so there is no flags Worker with managers of its own.
Decision 0001's pane grant page (its phase 6)
is no longer needed: with one sealed grant per app, `chores authz seal`
or the one-off workflow covers it, so its issue file is deleted.

## Cost at scale

| Scale | Apps with management access | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 2 (Cookbook, Blue Eel); about 37 projects | $0 | None near: D1 free is 5 million reads and 100,000 writes a day and 5 GB; a few tens of appointment rows and one read per management call (hundreds a day). Workers free is 100,000 requests a day per account, shared by everything | About 4 sessions: library features (1), the shared page (1), Cookbook's move (1), Blue Eel's adoption inside its planned phases (under 1) |
| 5x | About 10 apps | $0 | Still D1 reads; about 10 management Workers' traffic against the 100,000 daily Worker requests, well under | About half a session per new app: a schema, a levels file and mounting the page |
| 100x | About 200 apps | $0 for authorization itself | The account's Worker requests and Worker count come first (every app's own Workers), not authorization; promoted products move to their own accounts (decision 0029) and take their tenant with them. If a hosted seat is turned on: AuthZed Cloud is free under 1 million requests or relationships a month, then about $2 an hour (unverified) | Same per app; one yearly key rotation per app by Infra Mint (decision 0001) |

## Downsides

- **A database for a feature.** Jim asked (2026-12-07) to try very hard
  not to have one. Files can't do this job: appointments must take effect
  in seconds and be made from a product's management app, and a
  product-plane Worker may not write to the forge (planes rule 4); the
  IDs can't sit in the public repo in plain text. It is the tenant Blue
  Eel already chose, backed up by the reliability plan (item 9).
- **Two homes for one answer.** The admin is in the repo and everyone
  else in D1. The People and access page shows both, with the admin
  marked "set in the repo".
- **The admin is a single point.** If Jim's Auth0 account is lost,
  nobody can appoint until a new admin grant lands by PR. That is the
  intent (no database edit can make an admin), and a passkey on Jim's
  account is the mitigation.
- **Emails of appointees and requesters are stored** in the app's tenant
  (requesters' only, since the 2026-12-27 amendment to item 5).
  They are deleted with the row and never in history; the threat model
  of each management Worker must cover them.
- **We own more authorization code.** It stays a small, tested subset
  with SpiceDB-shaped files, so the exit to a vendor seat is a copy.

## Consequences

- Every management app gets the same "no access" page, the same People
  and access page and the same history, and a new app needs only its
  schema and levels file.
- Decision 0001 is narrowed: sealed grants hold only each app's admin. Its phases 4 and 6 are replaced as above.
- Decision 0018 item 6 is fully replaced, and item 7 stands: modes still
  never grant permissions.
- No app keeps roles or permissions in Auth0; Auth0 says only who someone
  is.
