# Privacy promises are features

Every promise a privacy page makes is kept by software, never by a
person reading mail. The design is
[risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md);
the rules below put it into effect. They sit under
[user trust comes first](user-trust.md), so they outrank cost and speed.

Jim, 2026-12-23: "If it is one click to create an account, it should be
one click to remove it. Then our deletion practices would be something
like, soft delete for 90 days, then full delete after that."

## Words

- **Soft-deleted**: the person asked to delete; nothing of theirs is
  served to anyone, and they can undo by signing in within 90 days.
- **Erased**: every copy in live systems and vendor accounts is gone.
  Only what `[[kept_after_delete]]` lists remains.

## Rules

| ID | Rule | Enforcer | State |
| --- | --- | --- | --- |
| PRIV-101 | Every promise on a privacy page or notice names the feature, sweep or check that keeps it in the app's `docs/privacy.toml`; a promise without one isn't shown. | Review; `chores privacy check` | Open: [privacy-promises-check](../../chores/issues/privacy-promises-check.md) |
| PRIV-102 | `chores privacy check` fails an app with sign-in or server-side personal data that has no delete-account, delete-data and export route in `privacy.toml`, and warns on a browser-only app without the device-data button. | Audit | Open: same to-do |
| PRIV-201 | **Delete my account** is one button and one confirm screen on the account page and under **Privacy choices**: no form, no reason asked, no email, no person. A sign-in older than an hour signs in again first. | Review; persona e2e test | Blue Eel: met for every adult. Others: built in `auth_sdk` ([how](../../auth_sdk/docs/user/README.md#how-to-add-delete-my-account-to-an-app)), added when a product first keeps data for an account |
| PRIV-202 | Deleting the jimhillr account deletes the person's data in every product through handlers registered with `auth_sdk`, and erases the Auth0 user only after every product answered. | Unit tests in `auth_sdk` | `auth_sdk`: built ([decision 0008](../../auth_sdk/docs/decisions/0008-delete-my-account.md)). Blue Eel is registered ([how](../../sparkhill/blue_eel_manage_worker/README.md)); the others follow |
| PRIV-203 | A person can delete what one product holds and keep the jimhillr account. | Review | Blue Eel: met. Others: open |
| PRIV-204 | A browser-only product offers **Delete this site's data on this device**, clearing every key in its `privacy.toml`. | Test against `privacy.toml` | Open: [delete-this-device-data](../../design_system/issues/delete-this-device-data.md) |
| PRIV-205 | The delete confirm screen offers the export first wherever we hold data. | Review | Blue Eel: met for guardians; educators and experts have no export yet ([to-do](../../sparkhill/issues/blue-eel-export-for-every-adult.md)) |
| PRIV-301 | Soft delete takes effect at once: signed out everywhere, nothing served to anyone, only one confirmation email. | `product_db` default filters; tests | `product_db`: built ([soft delete](../../product_db/docs/user/README.md#soft-delete)). Blue Eel: met. Other products: open, through the to-dos below |
| PRIV-302 | Signing in within 90 days shows **Keep my account**, which restores everything. The confirm screen also offers **Erase now instead**. | Tests | `product_db`: built (`undo`, `erase_now`, `pending`). Screens: built in `auth_sdk` ([how](../../auth_sdk/docs/user/README.md#how-to-add-delete-my-account-to-an-app)). Blue Eel: met |
| PRIV-303 | A daily sweep erases accounts 90 days after the request (or at once after **Erase now instead**), in bounded batches inside the free limits; the Auth0 user goes last. | `product_db` sweep; tests | `product_db`: built (`sweep`, at most half the daily budget). The account service runs it for registered products, the Auth0 user last: built ([how](../../auth_sdk/docs/user/README.md#how-to-add-delete-my-account-to-an-app)) |
| PRIV-304 | What stays after erasure is listed under `[[kept_after_delete]]` and shown on the privacy page: payment records the law requires, and a deletion record with a random ID, the product, the dates and a SHA-256 of the account ID (so a restore can erase it again, PRIV-402), never a name or email. | `chores privacy check` | Blue Eel: on its privacy page. The check: open |
| PRIV-305 | Children's profiles erase at the next sweep, with no undo window. | Tests | Blue Eel: met (learners erase at once) |
| PRIV-306 | An account unused for 24 months is warned at 21 months and then deleted like **Delete my account**. | Each product's sweep | Blue Eel: removed for now (Jim, 2026-12-27; [to-do](../../sparkhill/issues/blue-eel-school-nobody-opens.md)). Others: open |
| PRIV-307 | What people send as feedback is kept 2 years, then deleted by a daily sweep, and the product's privacy page says so (Jim, 2026-12-24: "We need plenty of time to incorporate it"). What was sent under a shorter promise keeps that promise. | Each product's sweep; tests | Bear Down and Blue Eel: met, through [the shared sweep](../../feedback/worker/src/retention.rs) |
| PRIV-401 | Nightly backup exports skip soft-deleted rows. | [Job engine](../../operate/job_engine/README.md) tests on Blue Eel's real tables | Built into the nightly backup ([not on yet](../../reliability/docs/issues/backups-turn-on.md)), for every table with `deleted_at` or an account's `sub` |
| PRIV-402 | Every restore replays the deletion records before the product serves again. | Restore drill | Blue Eel: met ([restore/README.md](../../sparkhill/blue_eel_manage_worker/restore/README.md)). Others: same to-do |
| PRIV-403 | The privacy page states the longest time a deleted person's data can sit in a locked backup. | `chores privacy check` | Open: same to-do |
| PRIV-501 | Mail to `privacy@` never reaches a personal inbox: an Email Worker auto-replies with in-app instructions, stores the request long-term and shows it in pane as a human task, answered within 30 days. | Review; [privacy_inbox](../../design_system/privacy_inbox/README.md) tests | Built ([design_system 0005](../../design_system/docs/decisions/0005-privacy-inbox.md)); shows in pane once [bind-privacy-inbox](../../pane/issues/bind-privacy-inbox.md) lands |

## How to add a promise

1. Build the feature, sweep or check first.
2. Add the promise to the app's `docs/privacy.toml`, naming it.
3. Only then may the privacy page or a notice say it.
