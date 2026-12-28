# 0023. Count visitors and visits on our own server, without tracking

- Status: Proposed; accepted by Jim's approval of the pull request that
  adds it
- Date: 2026-12-25
- Adds to: [design_system 0001](../../../design_system/docs/decisions/0001-privacy-and-consent.md)
  point 6 (a first-party count with no id and no storage needs no banner,
  and has an opt-out) and
  [cost 0004](../../../cost/docs/decisions/0004-per-user-cost-estimates.md)
  (costs per monthly active user, all guesses so far)

## Context

Jim, 2026-12-25: "do we have a way to track unique active users (UAR) in
our apps and user session count. These are critical metrics for
estimating cost and success of our products." We didn't, except in
Cookbook, through PostHog. He said yes to each app's own server counting
daily visitors and sessions, and signed-in users by the month, with no
tracking cookies and no new vendor. Bear Down is first.

## Decision

1. **The page says it opened, and nothing else.** Once per load it posts
   `{"starts": true}` or `{"starts": false}` to `/api/visit` on its own
   origin. A visit (a session) starts when the page opens from outside the
   site, or comes back to the screen after 30 minutes away. No cookie, no
   id, nothing kept in the browser.
2. **A visitor is an address and a browser, for one day.** The live Worker
   hashes the two with a random salt made that UTC day and folds the hash
   into a HyperLogLog sketch, which says how many different ones there
   were (within about 2%) and can't list them. The address, the browser's
   name and the hash are never stored.
3. **At midnight UTC two numbers stay**: visitors and visits. The salt and
   the sketch are deleted, so no day can be matched to another. The numbers
   are kept 800 days, to compare seasons.
4. **A month is a range.** Without matching days nobody can say how many
   of Tuesday's fans came back on Sunday. The last 30 days' different
   visitors are at least the busiest day's and at most all days added up.
   Signed-in users can be counted exactly by the month; Bear Down's fans
   have no sign-in, so it has none to count.
5. **Anyone can say no.** Do Not Track, Global Privacy Control or a no to
   measurement under **Privacy choices** and the page sends nothing; the
   Worker drops the first two again. Our own tests and known crawlers
   aren't counted either. So the numbers are a floor.
6. **The counts belong to Bear Down.** They are kept in a `Visits` Durable
   Object of its live Worker, and `GET /api/traffic` answers them to Bear
   Down's admin only. Pane may repeat one small number, never hold them.
   `/infoz`, which anyone can read, says only how many days are kept.

## What we didn't choose

- **A sketch that lasts a month** would give one number for the month, but
  its salt would let whoever runs the server test for 30 days whether an
  address had visited. Trust comes before a better number.
- **A date kept in the browser** ("last here on") counts months well, but
  it is storage for measurement, so it needs consent, and only those who
  agree would count.
- **Cloudflare Web Analytics** shows visits but no unique visitors, keeps
  the numbers with the vendor, and its script isn't on our pages today.
- **PostHog**, as Cookbook has: consent first, and a vendor's script.
- **D1** for the counts: a table and a migration for one small row a day.

## Reading the numbers

- A home behind one IPv4 address with the same browser on two phones is
  one visitor; one fan on a phone and a laptop, or moving from Wi-Fi to
  mobile data, is two.
- Every page counts since the end of December 2026: the rooting guide's own
  (picks, schedule, watch, how it works) from the app, and standings,
  injuries, stats, help and money, plain pages without it, from
  `/pages.js` (`cli/src/visits.js`). Before that, a fan who opened only
  plain pages wasn't counted.
- Visits before that are also too high: the site sent
  `Referrer-Policy: no-referrer`, which hid from our own pages that a fan
  came from one of them, so going from Standings back to Picks started a
  visit. It is `same-origin` now, which still tells other sites nothing.
  Visitors were not affected.
- Bear Down's admin has no page to sign in on
  [yet](../../issues/flags-personas-7c-admin-page.md). Counting starts now,
  so the history is there when they can.

## Cost at scale

A page load is one Worker request, one Durable Object request and one row
written; a day's end adds two rows. At a guessed 40 loads a month per
monthly active user (MAU; Bear Down, 1,000 MAU at Now):

| Scale | Loads a month | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now (1,000 MAU) | 40,000 | $0 | Durable Object requests: 4% of Workers Paid's 1,000,000 | This PR |
| 5x (5,000 MAU) | 200,000 | $0 | The same, 20% | None |
| 100x (100,000 MAU) | 4,000,000 | About $0.50 for requests, and up to about $4 if the object never sleeps | Our own cap, 50,000 loads counted a day, reached: raise it first | A small PR |

The other products cost the same per load. Every product counting this
way is one more to-do each, about half a session.

## Downsides

- **The counts are low** by everyone who opts out, and we don't know by
  how much.
- **A script can add visits.** One address gets 30 calls a minute and the
  day stops at 50,000 loads, but a determined one can still skew a day.
- **Deleted isn't gone at once.** Cloudflare can restore a Durable Object
  to any point in the last 30 days, so a day's salt and sketch could be
  brought back that long, by us only.
