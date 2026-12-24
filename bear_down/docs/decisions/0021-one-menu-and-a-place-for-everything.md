# 0021. One menu, and a place for everything

- Status: Proposed; accepted by Jim's approval of the pull request that
  adds it
- Date: 2026-12-20
- Adds to: [0018](0018-what-a-fan-needs-beyond-the-guide.md) (the four
  sections a fan needs beyond the guide) and
  [0011](0011-any-team.md) (any team's guide on the same site)
- Requirement: [BEAR-022](../requirements.md#bear-022-one-menu-on-every-page)

## Context

Jim, 2026-12-20: "The bear down page is getting really busy and
confusing. We have 5 different pages linked without a menu and our
algorithm knowledge just smacked at the bottom of the first page. It's
hard to find things and everything has really verbose language. Can we
have fable do a deep dive and redesign of the entire site? Lets not
remove functionality but redesign the user experience to be much cleaner
and refined?"

The site grew one feature at a time, and each feature added its own link
or section where there was room. We built the whole site from `main` on
2026-12-20 and walked every page on a 390 px phone and a 1280 px laptop.

### What the site holds

| Place | Where it was | How a fan got there |
| --- | --- | --- |
| This week's rooting guide | `/` | The page the site opens on |
| The week ahead | `/?view=schedule`, top half | A link above the games named "Full schedule and streaming guide: $37.97 to watch every remaining game in market" |
| The watch plan | `/?view=schedule`, bottom half | The same link, then scrolling past the week ahead |
| Standings | `/standings` | An orange text link under the scoreboard |
| Injuries | `/injuries` | A second orange text link |
| Stats | `/stats/<team>`, `/stats` | A third orange text link |
| What the model uses, what it can't see, its record | The bottom of `/` and of `/?view=schedule` | Scrolling past every game |
| Past weeks | A picker under the games | Scrolling past every game |
| Help and privacy | `/help` | The footer |
| Where the money goes | `/money` | Inside "Support Bear Down" in the footer |

### What we found

1. **No menu.** Seven places, and the only way to them was a text link
   wherever one had been added. The static pages had one link each,
   "Back to this week's rooting guide", so a fan on Standings could not
   reach Injuries or Stats without going back first.
2. **Two sites in one.** The standings, injuries, stats, help and money
   pages had no name, masthead, team colors, dark mode or footer: plain
   black-on-white pages that look like another site.
3. **The model notes sat under everything.** About 500 words and five
   tables followed the games on the rooting guide and again on the
   schedule view, so both pages ended in the same wall of text.
4. **One view held two jobs under one long name.** "Full schedule and
   streaming guide" was the week's games and then the plan for what to
   subscribe to, and the phrase appeared three times on the rooting
   guide.
5. **The masthead held a control for one page.** In market or out of
   market, with its help button, sat beside the team on every page, but
   it only changes the watch plan.
6. **Every card says everything.** Each of a week's 14 to 16 games has a
   "Why it matters: N reasons" row and a "Disagree? Tell us why" button,
   whether the game matters or not, so the list is mostly furniture.
   Games that don't matter and games already played take as much room as
   the two that do.
7. **Long pages, many words.** On a phone:

   | Page | Height | Words |
   | --- | --- | --- |
   | Rooting guide | 6,835 px | 1,268 |
   | Schedule view | 5,015 px | 1,110 |
   | Standings | 6,186 px | 765 |
   | Injuries | 32,869 px | 3,003 |
   | A team's stats | 2,986 px | 336 |
   | Help | 20,501 px | 5,103 |

   The words describe controls beside the controls ("Change in market or
   out of market at the top of the page"), repeat what a heading already
   says, and put sources, dates and caveats in front of the thing they
   qualify.

## Decision

### 1. One menu, the same on every page

Seven places, in this order and in these words, under the site's name on
every page, with the one being read marked:

**Picks · Schedule · Watch · Standings · Injuries · Stats · How it works**

| Place | Its one job | Address |
| --- | --- | --- |
| Picks | Which games to root for this week, and how much each matters | `/` |
| Schedule | Every game of the week in kickoff order, with its channel | `/?view=schedule` |
| Watch | The cheapest way to watch the team's remaining games | `/?view=watch` |
| Standings | Divisions, seeding and who is in or out | `/standings` |
| Injuries | This week's injury reports | `/injuries` |
| Stats | The team's season, last game and leaders | `/stats/<team>` |
| How it works | What the model uses, what it can't see, how it has done | `/?view=how` |

- The menu is one list in one module (`bear_down_core::nav`). The app
  draws it, and the prerendered guide and every static page write the
  same HTML from it, so the pages can't drift apart.
- It is a row of plain links that needs no script. On a phone it stays
  on one line and scrolls inside itself; nothing opens or closes.
- Picks, Schedule, Watch and How it works change in place inside the
  app, each with an address to share, and the browser's Back button
  follows them. Old `?view=schedule` links still work.
- The menu keeps the fan's team: Stats and Injuries open on it, and the
  app's places keep `?team=`. *Added 2026-12-24:* the links to the static
  pages carry it too (`/standings?team=DET`), and `/pages.js` puts it back
  into their links. It is only in the address; nothing is stored, and with
  script off those links are the plain ones. The team's picks are at
  `/teams/DET`, a page of their own (decision 0011).
- Help, Privacy and where the money goes stay in the footer, which every
  page now has.

### 2. Everything has one home

- A place the menu reaches is not also linked from the rooting guide.
  The three text links and the schedule line above the games go. The one
  exception is in context: the team's own game still says its channel
  and links its watch plan.
- A control lives on the page it changes. In market or out of market
  moves from the masthead to the top of Watch. The masthead keeps the
  name, the team and its star, and light or dark.
- What the model uses, what it can't see and its record are How it
  works, not a section under other pages. It leads with how the model
  works, then how accurate it has been.
- Schedule and Watch are two places: one for "what is on", one for "what
  do I pay".

### 3. Quiet until it matters

The rooting guide's job is the few games that matter. Later steps:

- A card shows the matchup, when, the pick and its size. Why, and
  "Disagree? Tell us why", open from one row.
- Games that don't matter to the team fold into one line ("9 games that
  don't matter to the Bears"), open on a tap. Played games fold the same
  way.
- The guide's footer is one line: when it was updated, and How it works.
- Past weeks move up to the week's name, where a fan looks for them.
- Injuries opens on the fan's game, with the other games closed.

### 4. Fewer, plainer words

Rules for every page, applied as each step touches it:

1. **A label names the thing in at most three words.** "Watch", not
   "Full schedule and streaming guide".
2. **One name per thing, everywhere.** The menu's words are the words:
   Picks, Schedule, Watch (the page is "the watch plan"), Standings,
   Injuries, Stats, How it works.
3. **At most one line of help per section, 15 words or fewer**, and
   never a sentence that describes a control beside it.
4. **Say a thing once per page.**
5. **Sources, dates and caveats follow the thing they qualify**, small,
   or sit behind a tap. They stay: the trust rules of decisions 0015 and
   0018 don't change.
6. **Numbers before sentences.** A table or a number, then at most a
   line about it.

### 5. One look

The static pages take the app's look in a later step: its fonts and
colors, the team's colors on its stats page, light and dark. Until then
they carry the name, the menu and the footer in the plain style they
already have.

## Steps

Nothing is removed in any step: each thing a fan can do today is still
there, in its one place.

| Step | What | State |
| --- | --- | --- |
| 1 | The menu on every page; Schedule, Watch and How it works as their own places; the in-market choice on Watch; the footer on static pages | The pull request that adds this record |
| 2 | Quieter game cards and a one-line footer (part 3) | Done: each card's why and feedback behind one row, the games that don't matter and the played ones folded, the footer one line, Past weeks beside the week's name. On a 390 px phone on a game-day morning the guide is 1,682 px and 232 words (from 5,427 and 796), and the top two picks show without scrolling |
| 3 | The static pages in the app's look; Injuries opens on the fan's game (parts 3 and 5) | Done: standings, injuries, stats, help and money wear the app's masthead, fonts and colors (`pages.css` imports the sheets `dx bundle` wrote), a team's stats page its colors, and the fan's light or dark choice (`pages.js`, the design system's theme script as a file); tables look like the calibration tables. Injuries lists the week's games closed and opens the one the address names: 1,683 px on a phone closed, 2,761 px open on the Bears' game (from 32,998) |
| 4 | The words, page by page (part 4) | Done: How it works leads with one sentence and its Brier score, the record and past seasons behind a tap each (640 words on a phone to 181); sources and dates follow the standings and injuries tables; labels shortened ("Why it matters (6)", "Played, updating soon", "(betting line)"); Schedule 403 to 318 words, Picks 342 to 308. Game data, not prose, is most of what is left on Picks, Schedule and Standings |
| 5 | Each place a page of its own in the HTML (`/schedule`, `/watch`, `/how-it-works`), so it reads before the app runs | Done: `bear_down page` writes `schedule.html`, `watch.html` and `how-it-works.html`, each the bundled index with its place prerendered in the app's markup (How it works with the published record) and its own title and canonical address; the menu links them, older `?view=` links open the same place and the address bar shows its own address, and the three are in `sitemap.xml` and `llms.txt` (with how accurate the published picks have been). The app swaps each in with nothing moving (`tests/prerender.spec.ts`) |

The help page is split into pages (`/help`, `/help/rooting-guide`,
`/help/watching`, `/help/standings-injuries-stats`) by its own to-do,
which already existed; the rooting guide shows the game cards in
phone screenshots (Dec 21).

After step 1, on a phone, the rooting guide is 4,460 px and 656 words
(from 6,835 and 1,268) and the schedule 2,581 px and 478 words (from
5,015 and 1,110), with nothing taken away.

## Options

| Option | What a fan sees | Why not |
| --- | --- | --- |
| **A. A row of links under the name, the same on every page (chosen)** | Every place, always in view, one tap away | |
| B. A menu button that opens a drawer | A cleaner bar, places hidden until asked | The complaint is that things are hard to find; a drawer hides them again, and it needs script the static pages don't have |
| C. A bar of five icons along the bottom on phones | The familiar app pattern | Seven places don't fit five slots, the design system has no icons for them yet, and the static pages would need their own copy |
| D. Keep the links, tidy them into a list under the scoreboard | The least change | Still no way between the static pages, and the model notes stay under everything |
| E. One long page with every section and jump links | No page loads | It is the busy page Jim described, made longer, and breaks decision 0018's rule that the guide's first paint doesn't grow |

## Cost at scale

Scales are monthly active users per product
([cost decision 0004](../../../cost/docs/decisions/0004-per-user-cost-estimates.md)).
The redesign moves markup between pages that are already static files
on Cloudflare Pages, whose static requests and bandwidth are free and
unmetered. It adds no vendor, Worker, database or request.

| Scale | MAU | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 1,000 | $0 | Pages files per deployment (20,000 on Free): step 5 adds three files | About one session per step, so five |
| 5x | 5,000 | $0 | Same; fans don't change the file count | None more |
| 100x | 100,000 | $0 | Same | None more |

Nothing here is booked in the financial ledger: these are estimates.

## Downsides

- **The masthead is taller by one row** (about 50 px) on every page. On
  a phone it is three rows: the name, the team, the menu.
  *Changed 2026-12-20 (Jim: "two rows for the header is a poor use of
  space"):* the crest is gone, the team opens the row where it was and
  the star sits with light or dark. A phone has one row and the menu
  (106 px, from 158); from 1100 px wide the menu is in that one row
  (57 px, from 134).
- **The last places sit off the edge on a narrow phone** until the fan
  swipes the menu. The cut-off word shows there is more; if fans miss
  it, the fallback is shorter words, not a drawer.
- **The total cost to watch no longer shows above the games.** It is one
  tap away on Watch; the team's own game still names its channel.
- **Until step 3 the static pages still look plain.** They gain the
  name, the menu and the footer now, so a fan is never stranded, but the
  two looks remain for one more step.
  *Done 2026-12-20 (step 3):* one look on every page. The static pages
  now load a small script file of the site's own for light or dark;
  with script off they still read in full and follow the device.
- **Until step 5, Schedule, Watch and How it works are drawn by the
  app**, so with JavaScript off they show the rooting guide
  (as `?view=schedule` did before).
  *Done 2026-12-21 (step 5):* each is a page of its own that reads in
  full with JavaScript off. Watch shows the in-market plan until the
  app runs, since the fan's answer is kept in the browser.
- **A/B results span the change.** The arms and what they measure don't
  change, but the page around them does; the weekly counts should note
  the date.
