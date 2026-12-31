# Notes on auth_sdk's issues

## Native sign-in

Sign-in for desktop and mobile apps (RFC 8252), so cahokia's desktop and
mobile Login buttons work. The plan, its phases and why is in
[docs/plans/2026-11-native-sign-in.md](../docs/plans/2026-11-native-sign-in.md).
Phases 1 (the shared flow and `native::NativeAuthClient`) and 2 (the
desktop listener, `native::loopback`) are done, and so is the way back to a
phone's or tablet's app (`native::app_link`). Phases 3,
4 and 5 live in `infra/issues/`, `cahokia/desktop/issues/` and
`cahokia/mobile/issues/`. Phase 3 is a credential change that waits on Jim's
approval in `infra-credentials`; phase 4 needs phases 2 and 3.

## Grants in the repo

Role-based authorization with a public SpiceDB-style schema per product
and one sealed (post-quantum hybrid) grant file per person, so changing a
role is a reviewed `git mv` and Auth0 keeps identity only:
[decision 0001](../docs/decisions/0001-roles-in-the-repo-sealed-grants.md).
Phases 1 (the check) and 2 (sealed grants, `chores authz`) are the [`authz`](../authz/README.md) crate; phases 3 and 5 are in `infra/issues/`, phase 4 in
`cookbook/issues/` and phase 6 in `pane/issues/`. Phase 3 is a credential
change that waits on Jim; phase 4 needs phases 1 to 3, phase 5 needs 4.

## One access pattern

Every app with management access works like Blue Eel: the app's admin
(Jim) is the one sealed grant, and the admin appoints the app's own
levels (curator, domain expert, ...) from its management app, stored in
the app's D1 tenant and checked by `auth_sdk_authz`:
[decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md).
Phases 1 and 2 are done ([`authz`](../authz/README.md#appointed-access-levels) and [`access_ui`](../access_ui/README.md)); phase 2b, a verified email on requests, is here. Cookbook's move is in `cookbook/issues/`, Blue
Eel adopts it in its management app phases in `sparkhill/issues/`. Cookbook and
Blue Eel need phases 1, 2 and 2b, and Cookbook also `infra`'s authz phase 3 (a
credential change that waits on Jim).

## Auth0 exit path

Auth0 stays the only sign-in vendor that is on. Zitadel Cloud is the
backup seat, off and holding no user data, with a migration plan; how
users are exported and what they notice after a move is in a runbook:
[decision 0004](../docs/decisions/0004-backup-sign-in-vendor.md),
[export runbook](../docs/runbooks/auth0-user-export.md). The issues, in
order: our own sign-in domain before passkeys, the export workflow, our
own user id, and the self-hosted seat's selection (Rauthy and Kanidm are
candidates; not picked yet). Where people sign in stays Auth0's hosted page on
our own address, not a login page of our own:
[decision 0005](../docs/decisions/0005-keep-universal-login-on-our-domain.md).

## Admin in the app

An app's admin becomes a level kept in the app like any other: Jim is
bootstrapped once from a short-lived Worker secret written after his
approval, admins then grant admin to others in the management app, the
library and the database refuse to leave an app with no admin, and
nothing about admins stays in the repo:
[decision 0006](../docs/decisions/0006-admin-is-an-in-app-role.md).
Phase 1 (the library and page) is here, phase 2 (Blue Eel's move) in
`sparkhill/issues/`, then phase 3 retires sealed grants and phase 4 adds
the admin review and weekly report. Cookbook's move bootstraps instead of
sealing.

## Flags and personas

One pattern for every app: flags are set per user in the app's own
management app and stored in the product's D1, and an admin or tester
turns a declared persona (new fan, guardian, sponsor) on for their own
account, narrow-only and on sample data, with the same personas run by
the tests:
[decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md).
Phases 1 (library and API), 2 (pages, banner, tester level), 3 (test
personas) and 5 (sign-in at the edge) are here; phase 4 (Blue Eel) is in
`sparkhill/issues/`, phase 6 (www off `/preview`) in `jimhillr/issues/`
and phase 7 in `bear_down/issues/`.

## A better first sign-in

A sign-in that doesn't finish says what happened, in the same words in
every product, and a new account whose email isn't confirmed gets one
limited day instead of a refusal, then can only confirm or delete
itself, gets one reminder at day 7 and is removed at day 14 by one daily job
for every jimhillr account, with no person and no app in the loop:
[decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md).
Step 1 (the messages, in [`access_ui`](../access_ui/README.md#a-sign-in-that-didnt-finish) and Blue Eel) is done. Steps 2 to 4 are here, Blue
Eel's pages in `sparkhill/issues/`, and the last step (the Auth0 Action
and the mail's words) and the sign-up code trial in `infra/issues/`.
The Action changes only after every product holds back.

## jimhillr account

See [standards/docs/plans/2026-11-jimhillr-account.md](../../standards/docs/plans/2026-11-jimhillr-account.md)
and [decision 0027](../../standards/docs/decisions/0027-one-jimhillr-account.md):
every sign-in says "jimhillr account" and every product shares one Auth0
user pool. Jim accepted decision 0027 on 2026-11-28. Phases 2 and 3 are in
`infra/issues/`; phase 3's apply waits for his approval in
`infra-credentials`.
