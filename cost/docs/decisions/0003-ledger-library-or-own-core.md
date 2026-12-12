# cost 0003. Keep the financial ledger's own core and export it as Beancount

- Status: Accepted (Jim chose option A in the project thread, 2026-12-12 05:17 UTC)
- Decided by: Jim
- Date: 2026-12-12
- Asked by: Jim (project thread, 2026-12-12: "Also, are we doing a custom
  accounting implementation. I think there are several Rust based
  libraries that handle double counting accounting practices we should
  consider using.")
- Code: [cost/model/src/money.rs](../../model/src/money.rs), run by
  `cost money` ([money.md](../money.md))
- Rules it must keep: "Accounting rules" in [cost.md](../cost.md#accounting-rules)
  ([standards decision 0016](../../../standards/docs/decisions/0016-holding-and-handling-money.md))
  and Jim's money rules in [money.md](../money.md)

## Context

Yes, the financial ledger is our own code. `cost money` reads
`standards/money/actuals.toml`, `runway.toml` and each project's
`[[revenue]]` and writes one JSON statement per month. It runs offline in
the `cost` CLI; no Worker posts to it at runtime.

The core is small. A ledger `Line` moves whole cents from one account to
another, so every entry has two postings that sum to zero by
construction, in one currency (US cents). Most of `money.rs` (about 700
lines with no tests, 1,164 with them) is our own policy, which no
library offers:

- spend Jim pays is `liability:owed-to-jim:expenses`, his cash is a loan;
- 1% of revenue accrues as his salary, capped at $1,000,000 a calendar
  year, and 1% to 1% for the Planet, with fixed rounding directions;
- shared costs split across projects by merged PRs, largest remainder,
  so projects sum to the totals to the cent;
- money held in Jim's account for the project, offsets and the runway.

What a library would add is the generic part: a parser for a standard
ledger file, balance assertions, multi-currency and lots, and standard
reports. Today we need only the first two, and only so someone other
than our own code can check the books.

## Options

Survey on 2026-12-12 from the crates.io API (latest version, last
release, all-time downloads, license); every option costs $0 a month.

| Option | What it is | License, activity | Fit | Money a month | Effort |
| --- | --- | --- | --- | --- | --- |
| **A. Keep our core, also write a Beancount file, check it with `beancount-parser` (recommended)** | Our policy stays; `cost money` writes `ledger.beancount` beside the JSON, and a test parses it and checks every transaction balances and the closing balances match `runway.json` | [beancount-parser](https://crates.io/crates/beancount-parser) 2.6.0, Unlicense, Feb 2026, 64k downloads | Parse only, small, no heavy dependencies; any Beancount tool (Fava, rustledger, hledger import) or an accountant can read the books | $0 | About 1 session |
| B. Rebuild the books on [tackler-core](https://crates.io/crates/tackler-core) | Plain-text accounting engine with Git storage, balance and register reports | 0.19.0, Apache-2.0, Oct 2026, 11k downloads; ten years of Scala before the Rust rewrite | Mature, but always pulls in gitoxide (`gix`), `mimalloc` and its own journal format; the audit builds the `cost` CLI, so every audit gets slower. Not a wasm target | $0 | 2 to 3 sessions; our policy stays custom on top |
| C. Rebuild the books on [beankeeper](https://crates.io/crates/beankeeper) | A `Transaction` can only be built balanced (debits equal credits, one currency), i128 minor units; its CLI adds SQLCipher | 0.7.0, MIT OR Apache-2.0, Nov 2026, about 120 downloads, first release Mar 2026, one maintainer | Nice types, small library, but very young; its CLI's database store goes against "files before databases" | $0 | About 2 sessions; our policy stays custom |
| D. [rustledger](https://crates.io/crates/rustledger) | Full Beancount rewrite in Rust, native and wasm | 0.25.0, **GPL-3.0-only**, Dec 2026, very active | Ruled out as a dependency: GPL is off the [license policy](../../../standards/licenses.toml) | $0 | n/a |
| E. [doublecount](https://crates.io/crates/doublecount) | Beancount-inspired library | 0.8.2, MIT, last release 2020 | Unmaintained | $0 | n/a |
| F. Keep as is | Our JSON statements only | n/a | Nothing outside our code checks the books | $0 | None |

[ledger-parser](https://crates.io/crates/ledger-parser) (8.0.0, Unlicense,
Nov 2026) would do for option A with the Ledger format instead; Beancount
is chosen because its accounts are typed (Assets, Liabilities, Income,
Expenses, Equity) like ours, and its tools are the most widely used.

## Decision

Option A.

1. The ledger's core stays in `cost/model/src/money.rs`. It is our
   policy, and the generic double-entry part is a few dozen lines that
   balance by construction.
2. `cost money` also writes `ledger.beancount`: one `open` per account
   (our `asset:bank` becomes `Assets:Bank`, and so on), one transaction
   per `Line` with its project and source as metadata, and a `balance`
   assertion per account at each month's close. Amounts are `USD` with
   two decimals, converted from whole cents with no float.
3. A test reads that file back with `beancount-parser` and fails when a
   transaction doesn't balance or a closing balance differs from
   `runway.json`. So the books are checked by a parser we didn't write,
   and Jim or an accountant can open them in any Beancount tool.
4. **Revisit** (a new decision) when any of these happens: the ledger
   needs a second currency, a Worker must post to it at runtime (the
   sponsorship portal booking live), or a real bank account needs
   statement reconciliation. Then compare tackler-core and beankeeper
   again; neither is ruled out, only not worth the weight today.

The work is
[cost/issues/ledger-double-entry-balance-check.md](../../issues/ledger-double-entry-balance-check.md), which now asks for Beancount instead of hledger.

## Downsides

- We keep owning the double-entry core, so a bug in it is ours to find.
  The Beancount check is the mitigation: an independent parser re-sums
  every transaction.
- Two outputs (JSON and Beancount) must stay in step; the test that
  compares them is what holds them together.
- If revenue grows into many currencies, option A becomes a rewrite
  anyway; the revisit trigger is there so that happens on purpose.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (one financial ledger, a few dozen lines a month) | $0: runs in the `cost` CLI on CI runners already paid for | None; a few KB more output per run | About 1 session for the export and its test |
| 5x the projects | $0 | None; the file grows linearly with lines, still under 1 MB a year | None beyond upkeep |
| 100x the projects | $0 (promoted products keep their own books, as separate companies) | CI minutes for `cost money` stay under a second of parse | Revisit trigger likely fires (currencies, live posting); a new decision then |
