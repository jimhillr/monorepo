# 0005. Three alarm levels: high pages at any hour, low pages in working hours, warnings are lights on pane

- Status: Proposed (accepted when Jim approves the PR that adds it)
- Decided by: Jim
- Date: 2026-12-26
- Asked by: Jim, 2026-12-24 and 2026-12-25 (quoted below)
- Amends: [operate decision 0002](0002-observability.md) parts 3 and 4 (two
  urgencies, GitHub Mobile as the pager) and
  [operate decision 0001](0001-incident-process.md) point 7 and its
  urgency column. Where they differ, this record wins.
- Changed 2026-12-28: a public answer says only `live` or `degraded`
  ([security rule 12](../../../standards/docs/security.md#rules)), so the
  watchdog reads `problems` over a service binding (item 5), not at a
  public address.
- Related: [planes](../../../standards/docs/planes.md) rules 4 and 5,
  [what belongs in pane](../../../pane/docs/mission.md#what-belongs-in-pane),
  [vendor redundancy](../../../reliability/docs/vendor-redundancy.md),
  [cost decision 0002](../../../cost/docs/decisions/0002-vendor-budgets.md)
  (free with no card, or billed within a budget)

## Context

Jim, 2026-12-24:

> I definitely want a light on pane and we should design a system for high
> priority pages, but nothing right now is high priority. We likely need to
> design a system for high priority 24/7 pages, low priority 9-5 M-F pages,
> and warnings (just lights in pane).

and, minutes later:

> This is another situation where product specific alerts and monitors
> belong with the product and pane should just surface a way to deal with
> them

### What we have

- **A light, and nothing that sends.** Bear Down's live service lists what
  is wrong in its own words, with what to do, for its admin only
  ([`watch.rs`](../../../bear_down/live/src/watch.rs)). Pane asks only when
  someone opens pane, so nobody hears of a problem while pane is closed,
  and nothing remembers a problem that came and went.
- **One page that works today, at any hour.** The merger mentions Jim on
  a pull request when the gate has been broken for 30 minutes
  ([how](../../../forge/merger/README.md#paging-when-the-gate-is-broken)),
  and GitHub Mobile pushes it.
- **An older plan, not built.** Decision 0002 has two urgencies and pages
  through issues on GitHub.

### Why the older plan no longer fits

- **GitHub is only a forge (Jim, 2026-12-06).** Paging is not forge work.
- **It has failed us before.** On 2026-11-28 GitHub suspended our agent
  account. A pager that needs a GitHub account goes down with it.
- **The page would be public.** The repository is public, so an issue
  tells everyone what is broken while it is still broken.
- **No mail to a personal inbox.** Our mail standard forwards nothing
  there ([email](../../../standards/docs/email.md)), so the email backup of
  decision 0001 point 7 goes too.

## Decision

### The levels

| Level | Reaches Jim | For | Today |
| --- | --- | --- | --- |
| **High** | A page at any hour, repeated until he acknowledges it | People using a product are being harmed now, or their data, accounts or money are at risk, and waiting until morning makes it worse | Nothing |
| **Low** | A page Monday to Friday, 9:00 to 17:00 his time | Something needs a person, and it can wait for working hours | One: the gate broken for 30 minutes, which Jim asked to be paged for on 2026-12-08 |
| **Warning** | A light on pane, never a page | Everything else | Everything else |

1. **A check starts as a warning.** A check with no level is a warning.
2. **A check moves up only when all of these are true.** The PR that
   raises it says so, and Jim approves it.

   | Question | Low | High |
   | --- | --- | --- |
   | Does it need a person, because neither the software nor an agent can fix it? | yes | yes |
   | Does it say what to do, in words Jim can follow on his phone? | yes | yes |
   | Has it run for 14 days as a lower level without a false alarm, or been proven by a drill? | yes | yes |
   | Is someone harmed now, and worse off if it waits for 9:00? | | yes |
   | Is there something Jim can do about it at 3:00? | | yes |

3. **A false page moves it back down.** Two false pages in 30 days, and
   the next PR to that check lowers it or fixes it. Lowering a level also
   needs Jim's approval, because a quiet alarm looks the same as a healthy
   product.
4. **Incidents use the same three levels.** SEV1 is high, SEV2 is low and
   SEV3 is a warning. Decision 0001 paged SEV2 as high in working hours;
   that is what low now means. An agent that declares an incident still
   tells Jim in one message, as the runbook says, and until phase 5 below
   that message is all a SEV1 has at night.

### Who owns what

The product says what is wrong and how much it matters. The watchdog only
asks, remembers and sends, and pane only shows it and takes the Acknowledge.

```mermaid
flowchart LR
    accTitle: How a problem in a product reaches Jim
    accDescr: Each product says what is wrong with it and sets the level of each check in its own problems file. The watchdog in operate asks every product and our own dev-plane services every five minutes and keeps the open problems. It gives pane the list for its lights and sends high and low pages to Jim's phone. Tapping a page opens pane, which shows the problem and links to the product's admin page.
    B[Bear Down<br/>checks, words, levels] -- asked every 5 min --> W[watchdog<br/>operate]
    O[Other products<br/>checks, words, levels] -- asked every 5 min --> W
    D[Dev plane<br/>gate, jobs, deploys] -- asked every 5 min --> W
    W -- every open problem --> P[pane<br/>lights, Acknowledge]
    W -- high: any hour<br/>low: working hours --> J[Jim's phone]
    J -- tap --> P
    P -- small link --> A[the product's<br/>admin page]
```

5. **The product owns the check, the words, the fix and the level.** Its
   service answers `problems` to the watchdog over a Cloudflare service
   binding, which no public address reaches, with the same list Bear Down's
   admin page shows now. In public it says only `live` or `degraded`. Beside
   that service's `wrangler.toml` it keeps a `problems.toml`:

   ```toml
   # The Worker to ask, bound to the watchdog, and what no answer means.
   ask = "jhr-sv-p1-q190wfq5"
   no_answer = "warning"
   # Where a person deals with it. Optional: the product's admin page.
   open = "https://bear-down.jimhillr.com/admin"

   [[problem]]
   key = "scores-late"
   level = "warning"
   ```

   The product's own test fails when its code can report a key the file
   doesn't list. A dev-plane service, such as the merger, does the same.
6. **The watchdog in `operate` asks, remembers and sends.** It is the
   Worker decision 0002 already planned, with no product's rules in it.
   Its build reads every `problems.toml`, the way the event hub's build
   reads subscriptions, so a new product needs no change in `operate`. A
   key it doesn't know is a warning, and the audit catches it.
7. **A product never calls the watchdog or pane** (planes rule 4). They
   ask it. A product that moves to its own company takes its checks and
   its `problems.toml` along and points its own pager at them.
8. **Pane shows and acknowledges, and decides nothing.** One **Problems**
   list, open ones first and then the last 90 days, each with the
   product's words, what to do, **Acknowledge** and a small link to the
   product's admin page. The lights read the same list, so a light and a
   page never disagree.

### When a page is sent, repeated and ended

| | High | Low |
| --- | --- | --- |
| **Opens** | Seen on two looks in a row, 5 minutes apart. No answer needs three | The same |
| **Sent** | At once | At once from 9:00 to 17:00 on a weekday, otherwise at the next 9:00, and only if still open |
| **Repeats** | Every 15 minutes until acknowledged | Once more at the next working day's 9:00, until acknowledged |
| **After Acknowledge** | Quiet. Once more if it is still open 4 hours later | Quiet until it ends |
| **Ends** | Missing from two looks in a row. The page on the phone is replaced by a silent "over" | The same |

9. **One page for each product, not one for each check.** Several problems
   at once are one page that counts them. When more than five projects
   break together, one page says so for all of them, because the cause is
   likely shared.
10. **A problem that returns within an hour is the same problem.** It
    reopens with its acknowledgement, so a check that flips on and off
    can't page over and over.
11. **What happened overnight stays quiet.** A low problem that opened and
    ended outside working hours sends nothing. It is in pane's list.
12. **Working hours are one setting in `operate`:** Monday to Friday, 9:00
    to 17:00, `America/Los_Angeles`, by zone name so daylight saving is
    right. Holidays are not special.
13. **A page holds no personal data, team, score or name,** the rule
    `/infoz` already has because it is public.

### How a page reaches Jim's phone

Prices are from the search results of each vendor's pages and of recent
reviews on 2026-12-26. The vendors' own sites could not be opened from
the session, so check a price again before relying on it.

| Option | Money | New vendor | Wakes someone at night | Verdict |
| --- | --- | --- | --- | --- |
| **Web Push from pane**, installed on the phone as an app | $0 | No account. The phone's browser maker carries it (Google for Chrome) | Unproven: needs an exception in the phone's Do Not Disturb settings | **Chosen, enough for low** |
| PagerDuty Free | $0, no card (5 users, about 100 texts and calls a month) | Yes | Yes: it phones, and its app can pass Do Not Disturb | **Named second path, needed before the first high check** |
| Pushover | $4.99 once | Yes, with a card | Yes: repeats until acknowledged, and can pass Do Not Disturb | Runner-up to PagerDuty |
| ntfy.sh | $0 | Yes | On Android | Its terms rule out being the main path for critical alerts (decision 0002) |
| ntfy on our own server | About $1 a month on FluxCloud | No | On Android | Named self-hosted seat, off |
| GitHub Mobile (today's plan) | $0 | No | If GitHub passes Do Not Disturb | Dropped: see "Why the older plan no longer fits" |
| Email | $0 | No | No | Dropped: no mail to a personal inbox |

14. **Low pages use Web Push.** It adds no vendor and no account, and
    Jim said yes to a free push service for Bear Down's fans on
    2026-12-22. The message is encrypted between the watchdog and the
    phone, so the carrier can't read it. That encryption is classical
    (P-256, fixed by the standard), so it gets an entry in the
    cryptography inventory and rule 13 keeps the text harmless.
15. **High needs three more things before the first check gets it:**
    - a second path that shares nothing with the first. PagerDuty Free is
      recommended, and it is a new vendor, so Jim signs it off then;
    - a watcher outside Cloudflare that pages when the watchdog itself
      stops, because a watchdog on Cloudflare can't report Cloudflare
      down. It is not a job on a forge;
    - a drill at night that wakes Jim, at an hour he picks.

    Until then the audit refuses `level = "high"`, so nobody can believe
    in a night page that doesn't exist.
16. **The pager proves itself.** Every Monday at 9:00 a quiet page says
    paging works and how many problems are open. Pane has a light for the
    watchdog's last look and for whether a phone is connected.

### Seats

One port: `send(page)` with the page's key, level, words and link. Row 10
of the [vendor register](../../../reliability/docs/vendors.md) holds the
three seats. High pages go to every seat that is on; low pages go to the
first one that takes them.

| Seat | Vendor | State | Now | 5x | 100x |
| --- | --- | --- | --- | --- | --- |
| SaaS A | Web Push | `designed` | $0 | $0 | $0 |
| SaaS B | PagerDuty Free | `named`, not approved | $0 | $0 | $0 for one person, about $21 to $25 a person once several share the duty |
| Self-hosted | ntfy on FluxCloud | `named` | $0 (off; about $1 if on) | about $1 | about $1 to $3 |

## Phases

Each is one PR. Phases 1 to 4 give Jim warnings and low pages. Phase 5
waits until something deserves to wake him.

1. [`problems.toml` and its check](../issues/operate-problems-file.md),
   with Bear Down live's file first.
2. [The watchdog](../issues/operate-phase-1-watchdog-worker.md): asks,
   remembers, and pane's lights read from it.
3. [Pages](../issues/operate-pages-to-the-phone.md): the rules above, Web
   Push, and pane's Problems list with Acknowledge.
4. [The gate as the first low page](../issues/operate-page-gate-broken-30-min.md),
   which ends the merger's mentions on GitHub.
5. [Before the first high page](../issues/operate-before-the-first-high-page.md):
   the second path, the outside watcher and the night drill.

## Cost at scale

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 30 projects) | $0 more, inside Workers Paid | Workers requests: 288 looks a day at about 30 addresses is about 260,000 a month of the 10 million included | 4 PRs for phases 1 to 4, then 1 or 2 for phase 5 |
| 5x (about 150 projects) | $0 more (about $1 if the self-hosted seat is on) | The same: about 1.3 million a month | One `problems.toml` for each new project |
| 100x (about 3,000 projects) | About $5 for requests past the included 10 million (26 million at $0.30 a million), plus about $25 a person if a rota replaces Jim | One person can't answer for 3,000 projects | Splitting a look over several calls, and a rota: 2 PRs |

## Options considered for the rest

- **Keep two urgencies and call the third "log only".** Rejected: Jim
  asked for lights as a level of their own, and today it is the main one.
- **Set levels in one list in `operate`.** Easier to read in one place,
  but it is a central list of products' rules, which planes rule 5 and
  "no centralized directories" rule out. `chores` prints the whole list.
- **Put the level in the `/infoz` answer.** One place fewer, but a product
  that is down can't say how much that matters, and the audit couldn't
  see a level change in code.
- **Let products push problems to the watchdog.** Faster than 5 minutes,
  but a product would call the dev plane, which planes rule 4 forbids.
- **Give PagerDuty all of it, low pages and hours included.** Less to
  build, but a new vendor would hold our rules for pages that can wait.

## Downsides

- Up to 10 minutes pass before a page is sent, by design: one bad look is
  not a page.
- Web Push is best effort. A phone that is off or offline gets the page
  when it is back. That is fine for low and is why high needs a second
  path.
- The watchdog now keeps state (open problems and acknowledgements), where
  decision 0002 used the GitHub issue for that. It is a small Durable
  Object, like the event hub's, because it changes at runtime.
- Until phase 5 a real emergency at night reaches Jim only as a light. He
  accepted that on 2026-12-24: "nothing right now is high priority".

## Revisit

- When a check first meets every row for high, start phase 5.
- If Jim misses a low page, or Web Push proves late on his phone, bring
  the second path forward.
- When a second person shares the duty, working hours and phones become
  settings for each person.
