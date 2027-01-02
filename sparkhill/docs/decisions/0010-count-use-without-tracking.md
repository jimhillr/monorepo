# 0010. Count Blue Eel's use without tracking anyone, and never a learner's session

- Status: Proposed; accepted by Jim's approval of the pull request that
  adds it
- Date: 2026-12-30
- Follows: [Bear Down 0023](../../../bear_down/docs/decisions/0023-count-visitors-without-tracking.md)
  (daily visitors and visits with no cookie or ID) and
  [design_system 0001](../../../design_system/docs/decisions/0001-privacy-and-consent.md)
  point 6 (such a count needs no banner, and has an opt-out)
- Settles: item 13 of
  [deploy 0005](../../../deploy/docs/decisions/0005-safe-to-deliver.md)
  (Blue Eel's crash reports wait for a privacy look)

## Context

Blue Eel promised "no analytics", so we couldn't say how many people use
it or what it costs per person, and a page that breaks for a grown-up is
never heard of. Jim, 2026-12-30:

- "We can count anything done by an adult. So it's okay to do normal
  things while an adult profile is active. [...] So we can track what we
  want as long as we disclose it."
- "For unauthenticated users, lets only track what we need to estimate
  costs and general usage (mau, etc). For unauthenticated users, we should
  err on the side of caution for children and copaa."

Children use Blue Eel, and someone who isn't signed in may be one.

## Decision

1. **Anyone's visit: one yes or no.** Once per page load, and again after
   30 minutes away, the page posts `{"starts": true}` or `false` to
   `/api/visit` on Blue Eel's own origin. The Worker hashes the address
   and the browser's name with a random salt made that UTC day into a
   sketch that says how many different ones there were and can't list
   them. At midnight UTC two numbers stay, visitors and visits, for 800
   days; the salt and sketch are deleted. A month is a range.
2. **Signed-in adults: exactly, by the month.** Blue Eel already keeps the
   date each guardian or educator was last seen. The Worker counts those
   dates: how many adults were seen in the last 30 days, kept as one
   number a day. Nothing new is kept about anyone. **On since January
   2027** (`COUNT_ADULTS`), when the learner notice, which says what that
   date is for, said this too (version 17); a test fails if the
   notice stops saying so. It includes an adult in the native app or whose
   browser asks not to be tracked, because nothing is read from either, and
   the privacy page says that.
3. **A crash on a signed-in adult's page: three facts.** See below.
4. **A learner's session sends nothing.** No visit and no crash, from the
   moment the session starts, or a class's pictures show, until it ends,
   also while a grown-up has paused it. The page first reads whether a
   session is running, and looks again before each send. Children's own
   profiles aren't counted at all: that needs a new notice version and
   every family agreeing again
   ([to-do](../../issues/blue-eel-count-learners-practice.md)).
5. **Anyone can say no** to being counted as a visitor: Do Not Track, Global Privacy Control, or **Don't
   count this browser** on the privacy page. Our own tests and crawlers
   aren't counted either.
6. **The native app sends none of this** ([decision 0009](0009-native-apps.md)
   item 12).
7. **Only the admin sees the numbers**, on **Usage**. No other company gets
   them, and pane may repeat one number, never hold them.
8. **The counting is a shared library**,
   [`telemetry/visits`](../../../telemetry/visits/README.md): Blue Eel is the
   second product to count this way. Bear Down moves onto it next
   ([to-do](../../../cookbook/issues/count-visitors-on-our-own-server.md)).

### What a crash report holds

| Sent | Example | How words are kept out |
| --- | --- | --- |
| The page's name | `sharing` | One of a fixed list. Never the address, so no invitation code, link secret or query |
| The line of code | `src/grants.rs:88`, or `js:TypeError` | Letters, digits and `_-./` ending in `.rs` and a line number, or one of eight error names |
| Blue Eel's version | `0.1.0` | Three numbers |

**Never sent:** what the error said (it can quote something typed, such as
a learner's name), what is on the page, who is signed in, the token, or
any ID. The browser itself always shows the server an address and its
name; the Worker uses the address only for the rate limit and stores
neither. The Worker refuses a report with any other field or shape, so a
later mistake in the page can't widen it.

**Kept:** how often each happened on each day, for 90 days, for the admin.
One report a page load; 20 different crashes and 500 reports a day.

## Children's privacy (COPPA)

An IP address counts as personal information under COPPA. The rule lets a
site use one without a parent's consent when it collects nothing else and
uses it only for its own internal operations. Since the 2025 amendments the
site must still say in its privacy notice which operations those are and
how the address is kept from being used to contact or profile anyone
([Perkins Coie](https://perkinscoie.com/print/pdf/node/9535),
[Latham & Watkins](https://www.lw.com/en/insights/ftc-publishes-updates-to-coppa-rule);
read in search results on 2026-12-30, the rule's own text not re-read).
The privacy page says both. Here the address is hashed for one day's count
and never stored. This is our reading, not a lawyer's: it is question 9 of
the
[lawyer's review](../../../standards/docs/runbooks/review-blue-eel-guardian-consent-with-a-lawyer.md)
(HUM-EQXE; pending, not blocking).

## What we didn't choose

- **Crash reports from everyone**: an unsigned page may be a child's.
- **The error's message, scrubbed**: a scrubber misses things, and the
  line of code finds most bugs.
- **An ID or a date in the browser** to count months exactly: storage for
  measurement, which needs consent.
- **An outside service**: its script, its copy of the data.

## Reading the numbers

- A home behind one IPv4 address with the same browser on two tablets is
  one visitor; a phone and a laptop are two.
- Coming back from the sign-in isn't a new visit; coming back from signing
  out is.
- Adults without a guardian's or educator's role (experts, the admin)
  aren't in the adults' number.
- A page left within a few seconds, before it is idle, isn't counted.

## Cost at scale

A page load is one Worker request, one Durable Object request and one row
written; a day's end adds a few. At a guessed 40 loads a month per monthly
active user (MAU):

| Scale | Loads a month | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now (under 100 MAU) | 4,000 | $0 | Durable Object requests: under 1% of Workers Paid's 1,000,000 | This PR |
| 5x (500 MAU) | 20,000 | $0 | The same, 2% | None |
| 100x (10,000 MAU) | 400,000 | $0 | The same, 40%, shared with Bear Down's | None |

## Downsides

- **"No analytics" was a simpler promise.** It is now a paragraph.
- **The counts are low** by everyone who opts out, every learner's session
  and every page left at once.
- **A script can add visits or false crashes.** One address gets 60 posts
  a minute and the days are capped, but a determined one can skew a day.
  The Worker can't check that a crash came from a signed-in adult: asking
  for the token would say who.
- **A line number without the message** leaves some crashes unexplained,
  and the version rarely changes, so the day says which build it was.
- **Deleted isn't gone at once.** Cloudflare can restore a Durable Object
  to any point in the last 30 days, so a day's salt and sketch could be
  brought back that long, by us only.
