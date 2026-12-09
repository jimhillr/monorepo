# Notes on auth_sdk's issues

## Native sign-in

Sign-in for desktop and mobile apps (RFC 8252), so cahokia's desktop and
mobile Login buttons work. The plan, its phases and why is in
[docs/plans/2026-11-native-sign-in.md](../docs/plans/2026-11-native-sign-in.md).
Phases 1 (the shared flow and `native::NativeAuthClient`) and 2 (the
desktop listener, `native::loopback`) are done. Phases 3,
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
