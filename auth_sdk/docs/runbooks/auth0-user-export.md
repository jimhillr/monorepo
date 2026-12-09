# Export every user from Auth0, and what users notice after

How to get the jimhillr account's users out of the shared Auth0 tenant
(`auth0-tenant`, [infra guide](../../../infra/docs/auth0-user-pool.md)),
and the design for what breaks when they land somewhere else. Nothing here
is built or run yet: it is the exit path, written down before we need it
(Jim, 2026-12-09: "We probably should backlog a migration plan off of
Auth0 if we ever needed to. How are users exported?"). The vendor it goes
to is [decision 0004](../decisions/0004-backup-sign-in-vendor.md).

- **Who:** an agent writes and runs the export workflow; Jim approves the
  run (it reads every user's personal data) and, for password hashes,
  files the support request.
- **When:** moving all users to the backup vendor (decision 0004), moving
  one product to its own tenant (the infra guide's migration guide), or a
  yearly drill on test accounts only.
- **Cost:** $0 for profiles. Password hashes need a paid Auth0 plan for
  at least the month of the request (Essentials, about $35 a month at our
  size, unverified).
- **Permissions:** a Management API token with only `read:users`,
  which covers the export job. It is minted per run by the infra mint path, never stored
  (rule 7 to 9 in [security.md](../../../standards/docs/security.md#rules)).

## What Auth0 gives us, and what it doesn't

| Data | How it comes out | Free plan? |
| --- | --- | --- |
| Profiles: `user_id`, email, `email_verified`, name, picture, `identities` (connection and provider), `app_metadata`, `user_metadata`, created and last-login times | A bulk export job: `POST /api/v2/jobs/users-exports`, then `GET /api/v2/jobs/{id}` until it is done, then download the gzipped file from the job's `location` URL (it expires in about a minute) | Yes |
| Format | `json` (newline-delimited JSON, one user per line) or `csv`; we use `json`, because `identities` and metadata are nested | Yes |
| Password hashes of database users (bcrypt, `$2b$10$...`) | Only by an Auth0 **support ticket**, delivered PGP-encrypted as NDJSON, with no promised date. Users who never signed in since being imported may have none | **No**: Auth0 does not take the request on the Free plan |
| MFA enrollments (TOTP secrets, SMS numbers, WebAuthn keys) | Only through the same support request; WebAuthn keys can't be used elsewhere anyway (below) | No |
| Passkeys | Never usable elsewhere: a passkey is bound to the domain that made it (`dev-jdadpn4pckxevrv5.us.auth0.com` today) | n/a |
| Social sign-in (Google and so on) | Nothing to export: the user signs in with Google again and the new vendor links the account by verified email | n/a |
| Roles and permissions | Nothing that matters: authorization lives in the repo and each app's D1 tenant ([decision 0001](../decisions/0001-roles-in-the-repo-sealed-grants.md), [decision 0002](../decisions/0002-one-admin-appoints-access-levels.md)) | n/a |

Sources (read 2026-12-09): [Auth0 bulk user exports](https://auth0.com/docs/manage-users/user-migration/bulk-user-exports),
[Auth0 export data (hashes by support ticket, not on Free)](https://auth0.com/docs/troubleshoot/customer-support/manage-subscriptions/export-data),
[Auth0 support: using the password hashes export](https://support.auth0.com/center/s/article/How-to-Use-the-Password-Hashes-Export-from-Auth0).

## Steps (once the export workflow exists)

1. **Open the run** as a `workflow_dispatch` of the export workflow (an
   issue: [auth0-export-workflow](../../issues/auth0-export-workflow.md)),
   with `connection` (default: the password database) and `fields`.
   Jim approves the environment, because the job reads personal data.
2. **Export profiles.** The workflow starts the job with
   `format: json` and the fields `user_id`, `email`, `email_verified`,
   `name`, `identities`, `created_at`, `last_login`, polls it, and
   downloads the file.
3. **Never commit it.** The file is personal data: it goes straight to the
   import step as a short-lived workflow artifact (1 day retention),
   encrypted with the run's key, and is deleted after the import.
   It never enters git, OpenTofu state, logs or a chat.
4. **Hashes, only when moving for good.** Jim upgrades the tenant to a
   paid plan, opens the support ticket, receives the PGP file and passes
   it to the import step in the same encrypted way; then he downgrades.
   Skip this and every password user resets their password instead
   (below). Weigh it then: at a few hundred password users, resets are
   cheaper than a month of a paid plan.
5. **Verify** the count of exported users against the tenant's user count
   on the dashboard, and that no file is left in the run's artifacts.

## Fallout design: what changes for users and for us

### Passwords

- **With hashes** (step 4): the new vendor imports bcrypt as is, so the
  user signs in with the same password and never notices. Both candidate
  vendors in decision 0004 accept bcrypt.
- **Without hashes:** the user is imported with no password. On their
  first sign-in, the new vendor's page says "We've moved the jimhillr
  account. Check your email to set a new password" and sends a reset or
  a one-time code. The release notes and each product's user guide say so
  a week before the switch, and an email goes out to every password user
  the day of it (written by an agent, sent only with Jim's go-ahead).
- Never ask users to send us a password, and never run a "just-in-time"
  migration that sends their password to Auth0 from the new vendor:
  it keeps Auth0 alive and puts their password through one more system.

### Passkeys

A passkey only works on the domain it was made for. Today that is Auth0's
own `*.us.auth0.com` domain, so **every passkey made there is lost on any
move**. Two rules keep the loss small:

1. **Put sign-in on our own name before turning passkeys on:**
   `account.jimhillr.com` as the Auth0 custom domain, and the same name
   pointed at the new vendor after a move. A passkey made for
   `account.jimhillr.com` keeps working after the move only if the new
   vendor can also import the public keys, which neither candidate does
   today, so plan for re-enrollment anyway. The issue:
   [own-sign-in-domain](../../issues/own-sign-in-domain.md).
2. **Re-enroll on first sign-in.** After the move the user signs in with
   email (code or reset) and is offered "Add a passkey" right away. No
   one is locked out, because email is always a way back in.

### Multi-factor

TOTP secrets and SMS numbers are not worth a support request: on their
first sign-in after the move, a user who had MFA is asked to set it up
again, after an email code proves it is them. Until they do, products
that need MFA (management apps) refuse them, which fails closed.

### Our user ids (`sub`) and the D1 access store

Everything we store about a user is keyed by Auth0's `sub`, such as
`auth0|65f...` or `google-oauth2|10...`: the access tables in each app's
D1 tenant (`{t}_appointments.sub`, `{t}_access_requests.sub`,
`{t}_access_history.actor_sub` and `.sub`), sealed grants (the subject
inside each grant), and product data keyed by `sub` (rule 2 of
[decision 0027](../../../standards/docs/decisions/0027-one-jimhillr-account.md)).
A new vendor gives a new `sub` unless it lets us import the old id.

The design, in order of preference:

1. **Keep the old `sub` where the vendor allows it.** Zitadel's user
   import takes a `userId` (per its migration docs); we set it to the Auth0 `user_id`, so nothing else
   changes. Logto Cloud refuses an `id` on import, so it can't.
2. **Otherwise remap once, with a table the import writes.** The import
   step writes `old_sub, new_sub` pairs (matched by the exported
   `user_id`) into one mapping file per run, encrypted like the export.
   A `chores authz remap` command (to be written) then:
   - re-seals each app's admin grant for the new subject (a normal
     reviewed PR, since the grant is in the repo);
   - runs one D1 migration per app tenant that updates
     `{t}_appointments.sub` and `{t}_access_requests.sub` in one
     transaction;
   - **does not rewrite `{t}_access_history`**: it is append-only by
     trigger, and its hash chain would break. Instead it appends one row
     per remapped user, `reason = "subject moved from <old> to <new>"`,
     so the history stays true and readable across the move.
3. **Long term, stop depending on any vendor's `sub`** (the "our own user
   id" note on row 7 of the [vendor register](../../../reliability/docs/vendors.md#7-sign-in)):
   each product keys data by its own id, linked to one or more issuer
   `sub`s by verified email. With that, a move is one new row per user in
   a link table, and Accept-any (both issuers on at once) becomes
   possible. The issue:
   [own-user-id](../../issues/own-user-id.md).

Until (3) lands, every app checks `iss` and `sub` together, never `sub`
alone, so a `sub` from a second issuer can't match someone else's row.

### What the user notices

- A sign-in page on the same `account.jimhillr.com` name, branded the same.
- Password users without imported hashes: one reset email.
- Passkey and MFA users: set them up again after an email code.
- Google users: nothing.
- Their access levels, curator roles and product data: nothing, if the
  remap ran before the switch.
