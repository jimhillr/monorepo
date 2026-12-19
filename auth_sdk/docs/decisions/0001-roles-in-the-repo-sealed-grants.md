# 0001. Authorization: public role schemas, sealed grants in the repo

- Status: Proposed (Jim's direction in the project thread, 2026-12-07; accepted when he approves its PR)
- Amended by: [decision 0006](0006-admin-is-an-in-app-role.md) (accepted 2026-12-14), which moves the admin into the app and retires sealed grants
- Amended: 2026-12-15, item 1: Auth0 Free includes no MFA factor, so the
  MFA Action asks for none (`infra/src/stacks/auth0_mfa.rs`). Sign-in is
  protected instead by a passkey, which is free (Jim, 2026-12-15: "It
  appears passkeys are free"), or the password plus the 60-minute token
  cap until someone has made a passkey (`infra/src/stacks/auth0_passkeys.rs`)
- Decided by: Jim
- Date: 2026-12-07
- Builds on: [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  item 6 (app managers are appointed outside git), which this replaces;
  [decision 0019](../../../standards/docs/decisions/0019-review-roles.md)
  (relationships in a file, read by a small Rust function);
  [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md)
  (post-quantum wherever feasible)

## Context

Jim, 2026-12-07, after giving himself and his wife the `cookbook-manager`
role by hand
([runbook](../../../standards/docs/runbooks/assign-cookbook-manager-role.md)):
"I noticed that our authZ permissions were not stored as IaC for privacy
reasons. I think this is reasonable, but we should probably design some
way to include this as IaC without exposing it publically." Then: <!-- spellchecker:disable-line -->
"Something simpler where I only need to change a role for a user and
everything works. Rather than fine grained permissions in auth0." And:
"We use spicedb at my workplace for this. Maybe something similar?"

Today the pieces of "who may do what" live in three places:

| Piece | Where | Reviewed? | Public? |
| --- | --- | --- | --- |
| The API, permission `manage:cookbook` and role `cookbook-manager` | Auth0, from the `infra` auth0 stack | Yes, by PR and Jim's credential approval | Yes, and fine to be |
| Who holds the role | Auth0 dashboard only | No; a 90-day settings check asks Jim to look | No |
| What the role lets you do | The `manage:cookbook` claim, checked by the shared [`auth_sdk_token_check`](../../token_check/src/token.rs) crate in `cookbook/manage_worker` | Yes | Yes |

So the one piece that matters most, who holds power, has no review, no
history and no drift check, and each new permission means new Auth0
resources and a credential change. The repo is public on both forges
(and GitHub stays public for now, forge decision 0009), so a plain list of
user IDs can't go in it, and plan output in Actions logs is public too.

## Options

| # | Option | Money now | What it needs | Verdict |
| --- | --- | --- | --- | --- |
| 1 | Keep assigning in the Auth0 dashboard | $0 | Nothing | Rejected: not IaC, no review or history, Jim's ask |
| 2 | Auth0 RBAC as today, with user-role assignments added to the `infra` stack from an encrypted input | $0 | Sensitive tofu variables, user IDs in (encrypted) state, an IAC-002 exception | Rejected: keeps fine-grained permissions in Auth0, which Jim asked to move away from, and ties authorization to one vendor |
| 3 | **Role schema public in the repo, grants sealed in the repo, checked by a small Rust library** | $0 | A Rust module, a key per product, one deploy step | **Recommended** |
| 4 | SpiceDB, self-hosted | $0 software, but it needs a running service and a datastore (PostgreSQL or CockroachDB; its in-memory store is for tests only) | A container (Cloudflare Containers is a paid plan) and a hosted database, the last resort under decision 0004 | Rejected for now: a service and a database for a handful of grants, as decision 0019 found. Option 3 uses SpiceDB's schema and relationship syntax, so moving is a copy, not a redesign |
| 5 | AuthZed Cloud (managed SpiceDB) | Paid; price not published, a sales call | A new vendor and Jim's sign-off | Rejected: a paid vendor for tens of grants |
| 6 | A private repo or private GitLab project for grants | $0 | A second repo the gate, CI and agents must know about | Rejected: splits IaC across repos, keeps the IDs in plain text on a forge, and adds GitHub dependence Jim wants to cut |
| 7 | One forge or Worker secret holding the whole list | $0 | Nothing | Rejected: no review, no diff, no history; it is the dashboard again |

## Scope (added 2026-12-08)

Sealed grants are for roles staff appoint, a handful per product. Where a
product lets its own users sign up and create things other users may
reach (a parent's learners, an educator's programs), those relationships
are product data in its tenant (decision 0021), checked by the same
schema and `auth_sdk::authz` check; this is the "relationships on its own
objects at runtime" trigger below. Blue Eel is the first such product:
[sparkhill decision 0002](../../../sparkhill/docs/decisions/0002-blue-eel-accounts-and-roles.md).

Narrowed 2026-12-09 by [decision 0002](0002-one-admin-appoints-access-levels.md)
(accepted): every app with management access uses one pattern, where
the only sealed grant is the app's admin, and the admin appoints the
app's other levels from its management app.

## Decision

Authorization becomes role-based and lives in the repo. Auth0 only says
who someone is; the repo says what they may do.

1. **Auth0 is identity only.** Products stop using Auth0 roles,
   permissions and RBAC. A management API stays only as a token audience.
   The multi-factor Post-Login Action asks for MFA whenever a sign-in
   requests a management API audience (`event.resource_server`), instead of
   reading a role, so it needs no role either.
2. **Each product owns a public role schema** at `<project>/authz/schema.zed`,
   written in a subset of SpiceDB's schema language (definitions,
   relations, and permissions built with `+`), so it reads the way Jim
   knows from work and moves to SpiceDB unchanged:

   ```zed
   definition user {}

   definition cookbook {
     relation manager: user
     relation editor: user

     permission manage = manager
     permission edit = editor + manager
     permission view = edit
   }
   ```

   Code checks permissions (`manage`, `edit`), never role names, so a new
   role is a schema change, not a code change.
3. **Grants are one sealed file each**, at
   `<project>/authz/grants/<relation>/<handle>.sealed`. The folder is the
   role and is public; the file holds only the person's subject
   (`auth0|…`), sealed. The handle is a short label with no personal
   meaning (`curator-1`), checked by an audit rule. So:
   - **Changing a user's role is one `git mv`** from
     `grants/editor/curator-2.sealed` to `grants/manager/curator-2.sealed`,
     and it reviews in plain words. Removing access deletes the file.
   - Nobody needs the private key to add, move or remove a grant: sealing
     uses only the product's public recipient, committed at
     `<project>/authz/recipient.pub`.
   - Each file is its own item, so parallel PRs never collide
     ("Small files" in AGENTS.md).
4. **Sealing is hybrid post-quantum.** The X-Wing KEM (X25519 with
   ML-KEM-768) wraps a one-time key, and AES-256-GCM seals the subject,
   padded to a fixed 256 bytes so lengths reveal nothing, with the
   product name and the format version as associated data so a file can't
   be replayed into another product. We use maintained pure-Rust crates
   (RustCrypto `x-wing`, `ml-kem`, `aes-gcm`) because the same code must
   run natively, in a Worker and in pane's browser page, where `aws-lc-rs`
   doesn't build. Phase 2 confirms the crates are maintained and adds
   their uses to the cryptography inventory; if they aren't, sealing runs
   only in CI on `aws-lc-rs` and pane posts the subject to a Jim-only
   sealing job instead.
5. **The opening key is a credential.** Each product has its own key pair
   (products are separate companies). Infra Mint makes it, stores the
   private half only as a secret in the product's deploy environment and
   commits the public half; it is never in state or git, and minting or
   rotating it waits for Jim's approval (decision 0010). Rotating opens
   every grant with the old key and reseals it with the new one in one
   workflow run that opens a PR; the old key is then destroyed, so grants
   deleted earlier, still in git history, can no longer be opened
   (crypto-shredding). Rotation is yearly and on any suspicion.
6. **A deploy turns grants into a Worker secret.** The product's deploy
   job opens every grant, builds SpiceDB-syntax relationships
   (`cookbook:main#manager@user:auth0|…`), and writes them as the Worker
   secret `AUTHZ_RELATIONSHIPS`, never printing them. A grant that fails
   to open fails the deploy; a Worker without the secret grants nothing
   (fails closed).
7. **One small library checks.** `auth_sdk::authz` parses the schema and
   the relationships and answers `check(subject, permission, resource)`,
   with tests that run every schema's examples. It is a shared-plane
   library, not a service, so each product checks for itself.
8. **Grants are reviewed like credentials.** A change under
   `*/authz/grants/` or `*/authz/recipient.pub` needs Jim (or the
   project's credential reviewer in `standards/reviewers.toml`); the
   reviewer account never approves one.
9. **Fast revoke.** An "AuthZ revoke" workflow takes a product and a
   handle (both public), drops that grant from the live Worker secret at
   once and opens the PR that deletes the file, so cutting someone off
   never waits for a review.
10. **New grants come from pane.** A person who signs in to a management
    app without access sees their own account ID on the "no access" page
    and sends it to Jim. Jim pastes it into a pane page, which seals it in
    the browser with the product's public recipient and opens the PR. The
    first grants (today's two curators) are brought in by a one-off
    workflow that reads the current Auth0 role holders and seals them, so
    nobody types an ID.

### What it means for "SpiceDB, or something similar"

The model, schema and relationship syntax are SpiceDB's; only the engine
is ours, because a few grants per product don't need a service. SpiceDB
(self-hosted) and AuthZed Cloud become the second and third seats in the
[vendor register](../../../reliability/docs/vendors.md) when a trigger
fires: a product needs relationships on its own objects at runtime
(sharing a recipe with a person), more grants than one Worker secret holds,
or schema features the subset lacks (`->` arrows, caveats). Then the
schema file is copied as is and the sealed grants are opened into
SpiceDB's relationships.

## Consequences

- Jim changes a role by moving or adding one file, in a PR, and everything
  else follows on deploy. Auth0 holds no authorization at all, so a second
  identity provider needs only a new subject prefix.
- The settings check `auth0-cookbook-managers` and the role-assignment
  runbook are retired once cookbook moves over: the repo is the record.
- The Auth0 roles, permission and role-permission resources are retired
  in `standards/resources.toml`, with Jim's approval, after cookbook stops
  reading the `manage:cookbook` claim.
- Decision 0018 item 6 ("appoint managers in Auth0, never in git") is
  replaced by this decision.

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 1 product with grants (cookbook), ~37 projects | $0 | Worker secrets: 5 KB each, so about 80 relationships of ~60 bytes per secret; cookbook has 2 | Build: about 5 sessions (library, sealing, mint, cookbook move, pane page) |
| 5x | ~5 products with grants | $0 | Same per product; Actions minutes for one extra deploy step, under a minute each | About half a session per product to adopt |
| 100x | ~100 products | $0 | A product past ~80 grants splits relationships across several secrets (64 per Worker on Free) or moves to SpiceDB, a trigger above; one key per product means ~100 secrets to rotate yearly, all by Infra Mint | Same per product; rotation is one workflow run each |

## Downsides

- **Ciphertext stays public forever.** If a product's private key leaks,
  every grant ever sealed for it can be read, including deleted ones in
  git history. What leaks is a pseudonymous Auth0 subject and its role,
  not an email; yearly rotation with crypto-shredding limits the window,
  and the hybrid KEM covers "harvest now, decrypt later".
- **Some metadata is public:** how many people hold each role, their
  handles and when grants change. That is acceptable; handles must not
  identify anyone, and the audit checks their shape.
- **Granting is slower than a dashboard click:** a PR, Jim's review and a
  deploy, minutes rather than seconds. Revoking is not, because of the
  revoke workflow.
- **We own a small authorization engine.** It is a subset with tests,
  and the SpiceDB-shaped files keep the exit cheap.
- **Pre-standard crypto pieces.** X-Wing is still an IETF draft and the
  pure-Rust crates are unaudited; risk decision 0002 accepts that where a
  maintained implementation exists, and the inventory lists it.

## Follow-up

Issue files, one per phase (epic "Grants in the repo"):

1. auth_sdk: schema and check (done 2026-12-08: the [`auth_sdk_authz`](../../authz/README.md) crate)
2. auth_sdk: sealed grants (done 2026-12-08: [`seal`](../../authz/README.md#sealed-grants) and `chores authz`)
3. infra: mint a key per product (done: the `authz-key` mint, [runbook](../../../standards/docs/runbooks/authz-keys.md); rotation is [infra/issues/authz-rotate-keys.md](../../../infra/issues/authz-rotate-keys.md))
4. [cookbook: move to the shared access pattern](../../../cookbook/issues/authz-phase-4-cookbook-grants.md) (replaced by [decision 0002](0002-one-admin-appoints-access-levels.md): Jim is the admin grant, curators are appointed in the app)
5. [infra: retire Auth0 roles and permissions](../../../infra/issues/authz-phase-5-retire-auth0-rbac.md)
6. pane: grant and revoke page (dropped by [decision 0002](0002-one-admin-appoints-access-levels.md): with one sealed grant per app, `chores authz seal` covers it)
