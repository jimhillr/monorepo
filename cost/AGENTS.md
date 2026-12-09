# cost: agent rules

Rules the `cost` project owns: vendors, free tiers, the financial ledger and money. They apply to every project, not only to work in this folder. The root `AGENTS.md` keeps a one-line pointer to each. Moved here from the root `AGENTS.md` on 2026-11-28 ("Docs live in their domains").

## Rules

- **Vendors (Jim, 2026-11-26).** When designing a system, use as few vendors
  as possible, but cost always comes first: if a non-approved vendor is
  clearly cheaper (including free tiers), cost wins over vendor count.
  - **Approved vendors:** GitHub (including Actions and Dependabot),
    Cloudflare and Squarespace. Reach for these first.
  - **Any other vendor needs Jim's sign-off.** Propose it in a decision record
    in `cost/docs/decisions/` (or the PR description for a small
    change), saying what it costs, why no approved vendor fits, and what a
    switch would take. Label the PR `needs-human` and don't merge it until Jim
    approves.
  - **Approved exceptions:**
    - PostHog, for real-user session replay (decision 0001).
    - Auth0, used by `auth_sdk` and `cahokia` for sign-in. Auth0 is for
      products' people only (end users and app managers); internal tools
      such as pane sign in with Cloudflare Access and GitHub login, so
      internal people never share a user pool with a product's users (Jim,
      2026-11-28, [pane decision 0001](../pane/docs/decisions/0001-internal-sign-in.md)).
    - RapidAPI (Zillow data), used by `homer`, **only on its free plan**. It
      must never cost money: don't add a paid plan, scheduled runs or anything
      else that could push usage past the free quota.
    - Anthropic's Claude Code, our AI coding platform (Jim, 2026-11-26).
      It is the one paid service, with a budget of $25 a month.
    - Porkbun, the registrar for our domains (Jim, infra decision 0001,
      [infra/docs/decisions/0001-domain-registrar.md](../infra/docs/decisions/0001-domain-registrar.md)):
      domain renewals only, no hosting, email or other add-ons.
    - Stripe, the first payment seat of the sponsorship portal (Jim,
      2026-12-06, [cost decision 0001](docs/decisions/0001-sponsorship-portal-and-payments.md)):
      hosted Checkout and restricted keys only, no paid add-ons and no
      card on file; fees come only out of money received.
  - **Prefer what Claude supports (Jim, 2026-11-26).** After cost, prefer
    technologies Claude knows well and vendors with a Claude Code plugin or
    MCP server, enabled read-only for context. The tech radar notes which
    have one.
  - **Cost in every decision question (Jim, 2026-11-26).** "Always include
    cost in a question like this." Every decision put to Jim (a decision
    card, an option list, a decision record) gives each option's money cost
    (usually $0 on the free tier), how close it gets to its free-tier
    limits ([standards/docs/free-tiers.md](../standards/docs/free-tiers.md)
    and the budgets in the tech radar), and the Claude Code build effort,
    which counts against the $25 a month budget.
  - **Tech radar.** [standards/docs/tech-radar.md](../standards/docs/tech-radar.md)
    lists every approved, evaluated and held technology and vendor, with its
    exemplar projects. A PR that approves, rejects or drops one, or adds the
    first project to use one, updates `standards/radar/radar.json` in the
    same PR. Every vendor there says how its billing is checked (Jim,
    2026-11-27: "the billing check should check every vendor in the tech
    radar"): a read-only API check in `standards/scripts/billing-check.sh`
    where the vendor allows it, otherwise a settings check for Jim; the
    radar check fails an approved vendor with neither (RAD-007).
- **Free with no card, or billed within a checked budget (Jim, 2026-11-26
  and 2026-12-09).** "For each vendor we are either in free tier without a
  credit card attached or we have billing automation that tracks what we
  pay and go red if we are over budget for that vendor." Every vendor has
  a budget file in [budgets/](budgets/README.md), `free` or `billed`, and
  the Billing check holds it there
  ([cost decision 0002](docs/decisions/0002-vendor-budgets.md)). Only Jim
  makes a vendor `billed`, sets or raises a budget (money in `budgets/`,
  usage in the tech radar and `limits.toml`), adds a card or turns on a
  paid plan. Agents never do, and when a limit is near, stop rather than
  pay. Anything
  automation creates on demand goes through `standards/scripts/free-tiers.sh`.
  Limits, budgets and guards are in
  [standards/docs/free-tiers.md](../standards/docs/free-tiers.md), with the
  numbers in `standards/radar/limits.toml`. Every project keeps its expected
  usage and money in `docs/cost.toml`, checked by `cost check`
  ([standards/docs/cost.md](../standards/docs/cost.md)); update it in any PR
  that adds a service, a deploy or a cost.
- **GAAP books (Jim, 2026-11-27).** "All of our cost software should
  follow GAP accounting so that everything is double counted on the ledger
  and also we should have attribution in such a way that if you sum up all
  service costs/revenue it equals total revenue/costs." Cost, money and
  ledger code is double-entry (every entry's postings sum to zero), books
  costs in the months they serve, and attributes every cent to exactly one
  project by a stated rule, so the projects sum to the totals with no
  remainder. The rules are under "Accounting rules" in
  [standards/docs/cost.md](../standards/docs/cost.md)
  ([decision 0016](../standards/docs/decisions/0016-holding-and-handling-money.md)).
- **Actual money only, Jim paid back (Jim, 2026-11-28).** "Until we get
  the actual financial accounts everything will be paid by me so we should
  have some accounting of that so I can get paid back eventually. Also, 1%
  of all revenue should be paid to me as salary with a ceiling of 1
  million dollars per year. 1% for the planet as well. ... A budget is not
  actual spend. Our accounting should only count actual spend." The
  financial ledger books only actual spend and revenue, never a budget or
  estimate; what Jim pays is owed back to him; 1% of revenue accrues as
  his salary (capped at $1,000,000 a year) and 1% to 1% for the Planet
  ([money.md](../standards/docs/money.md)).
