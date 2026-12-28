---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Flags and personas / Phase 7: Bear Down"
order: 72
added: 2026-12-28
---

Let someone who signed in to Bear Down delete their account, **before anyone but Jim is asked to sign in** ([auth_sdk decision 0008](../../auth_sdk/docs/decisions/0008-delete-my-account.md), [decision 0029](../docs/decisions/0029-the-admin-page-is-its-own-bundle.md)). Follow "How to add Delete my account to an app" in [auth_sdk's guide](../../auth_sdk/docs/user/README.md), and copy Blue Eel's `sparkhill/blue_eel_manage_worker/src/closing.rs`:

- **The live Worker:** answer the account service's calls, and refuse a closed account in `live/src/glue/staff.rs`. It needs the `ACCOUNT` binding, `auth_sdk_account::product::route` and a migration (take the next free number; 0008 is PR 2156's).
- **The account service:** Bear Down in `PRODUCTS` and a `[[services]]` entry in `auth_sdk/account_worker/wrangler.toml`.
- **The page (`admin`):** **Delete my account** and **Keep my account** (`DeleteAccount`, `AccountGate`), then replace the "You don't have access" words in `admin/src/views.rs` with the shared `NoAccess`, which has **Request access**.
- Update `docs/privacy.toml`, the user guide's admin section and Privacy, and BEAR-T18.
