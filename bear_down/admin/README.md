# bear_down_admin

Bear Down's admin page, <https://bear-down.jimhillr.com/admin>: what is wrong
with the live service right now, each with its fix, then the shared **People
and access** and **Flags** pages ([auth_sdk/access_ui](../../auth_sdk/access_ui/README.md))
and **Visitors**, how many people came ([decision 0023](../docs/decisions/0023-count-visitors-without-tracking.md)).
How to use it is in the [user guide](../docs/user/README.md#for-the-people-who-run-bear-down).

It is a bundle of its own, beside the fans' pages in [`../web`](../web/README.md),
so a fan never loads sign-in code or calls Auth0
([decision 0029](../docs/decisions/0029-the-admin-page-is-its-own-bundle.md)).
[`../cloudflare`](../cloudflare/README.md) puts it in the site as
`admin.html` and `admin/assets/`.

- `src/session.rs`: the sign-in, only when someone presses the button. The token stays in memory, so a reload signs out.
- `src/account.rs`: what the live Worker's `/api/me` or a stopped sign-in means.
- `src/problems.rs`: the live service's `problems`, from its `/api/problems`, which answers only an admin.
- `src/traffic.rs`: the counts, from the live service's `/api/traffic`, which answers only an admin.
- `src/views.rs`: the page, drawn from the above.
- `design/theme.css`: a copy of `../web/design/theme.css`, because `asset!` takes only files in its own crate; a test keeps the two equal.
- `tests/`: Playwright tests with a pretend Auth0 and live service, under the headers Cloudflare sends.

The Worker decides who may do what; this page only shows it.
How to build and test it is in [CONTRIBUTING.md](CONTRIBUTING.md).
