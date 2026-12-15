# Vendor budgets

One file per vendor account: how much we let it bill, and how we know
([cost decision 0002](../docs/decisions/0002-vendor-budgets.md)). Every vendor
is in one of two modes:

- `free`: on its free plan with **no payment method on file**, so it can't
  bill. `usd` is `0`. A card, a paid plan or any charge is red.
- `billed`: a payment method is allowed, and billing automation reads what
  the vendor actually billed in the current `period` (`month` or `year`, UTC)
  and goes red when it is over `usd`. Yellow past `alert_usd`, or from 80%
  when the file sets none.

`api` names the read-only check in
[`standards/scripts/billing-check.sh`](../../standards/scripts/billing-check.sh)
that reads the vendor's billing, or is empty when the vendor has no billing
API. A `billed` vendor with no `api` is **unverified**: the Billing check
shows it yellow, Jim's settings check in
[`standards/settings.toml`](../../standards/settings.toml) covers it, and
[the automation issue](../issues/vendor-budgets-without-billing-api.md) is
how it gets a real check. A vendor with no file is treated as `free`.

Only Jim sets or raises a budget or moves a vendor to `billed`, in a
`needs-human` PR that changes its file (`status = "accepted"` once he has).
Budgets are limits, not spend: they never go in the financial ledger.

Fields, each on its own line as `name = value` (the check reads them line by
line): `vendor`, `mode`, `usd`, `alert_usd` (optional: the check goes
yellow past it instead of at 80% of `usd`), `period`, `api`, `status`
(`proposed` or `accepted`), `note`.

The Billing check prints every file as a table in its run summary, so there
is no hand-kept list of them here.
