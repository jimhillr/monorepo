# Bear Down user guide

## Who it's for

Bear Down is for Chicago Bears fans who watch the rest of the NFL on a
Sunday and wonder whom to cheer for. For every game on this week's slate it
tells you which team to root for to give the Bears the best chance of
winning the Super Bowl, and how much that game really matters. Fans of any
other NFL team can pick theirs and get the same guide for their team.

It works this out by playing the rest of the season and the playoffs
100,000 times on a computer, once with each result of each game, and
comparing how often the Bears win it all. While games finish on game days
the site checks for new final scores every 10 minutes, so a final usually
reaches the odds within an hour. Those checks can start late, and some
games end outside them, so a final can take until the next game night to
show ([how fast the odds update](#how-fast-the-odds-update-after-a-final)
says when the checks run).

## Getting started

1. Open <https://bear-down.jimhillr.com> in a browser on your phone,
   tablet or computer. Nothing needs installing and there is no sign-in.
2. The top of the page shows the Bears' record, the week and season, and
   their odds of winning the Super Bowl, making the playoffs, reaching the
   divisional round, and all four NFC North teams reaching the divisional
   round. A header above it, in your team's colors, follows the
   schedule: on game day it shows the opponent, the kickoff time and your
   team's rallying cry, then "Game on!" once it kicks off. For three days
   after a win it celebrates it with the score and a line or two about
   where things stand now, such as their place in the NFC North, how much
   the win moved their Super Bowl odds, a winning streak or the next
   playoff round. Other days it shows your team's next game.
3. Below that is this week's list of games, the most important first.
4. The menu under the name is the same on every page: **Picks** (this
   week's games to root for), **Schedule**, **Watch**, **Standings**,
   **Injuries**, **Stats** and **How it works**. On a phone, swipe it
   sideways to reach the last ones.

The page opens on the Bears. To follow another team, see "How to pick your
team" below.

## How to pick your team

The team at the top left of the page opens a list of all 32 NFL teams (on
a phone it shows just your team's short name, such as CHI; tap it). Choose yours
and the page shows that team's guide: its record and odds, and which games
to root for to help that team win the Super Bowl or make the playoffs,
with every explanation written for that team.

- The address changes to include the team (for example `?team=DET` for
  the Lions), so you can bookmark it or send the link to a friend and it
  opens on that team.
- Picking a team doesn't stick: next time the page opens on the Bears. To
  make it open on your team every time, tap the star (☆) at the top right,
  beside the light or dark button; it fills in (★) and your browser remembers it. Tap it again
  to go back to the Bears.
- The page takes on your team's colors: the scoreboard at the top and the
  buttons and highlights change to match. They are adjusted where needed so
  text stays easy to read in light, dark and accessible mode.
- The heading at the top and the tab title change to your team's fan
  rallying cry, such as "Who Dey" for the Bengals or "Go Pack Go" for the
  Packers. The Bears keep "Bear Down". If you think your team's should be
  different, tell us (see "Getting help").
- The **NFC North** button and the "all four NFC North teams" odds appear
  only for the Bears, Lions, Packers and Vikings.
- **Past weeks** and the "I disagree" button are on every team's guide.

## How to read this week's rooting list

Each game in the list shows:

- **The matchup**, written "away team at home team", with the day and
  kickoff time in US Eastern time ("Sun, Nov 29 · 4:25 PM ET") and the home
  team's chance of winning. That chance comes from the betting line when the
  game has one ("from the betting line") and from team ratings built from
  past results otherwise ("Elo estimate, no betting line yet"). A game that
  has kicked off says **In progress**; about four hours after kickoff it
  says **Played: the guide updates soon** instead of a pick and moves
  into the **games played** line under the list, because
  rooting for a finished game no longer helps. The next rebuild (usually
  within an hour on a game day) then drops it.
- **The verdict:** "Root for the Packers", for example, with how much that
  result helps, such as "+0.19% Super Bowl odds". That number is the
  difference in the Bears' chance between the two results of the game, so
  "+1.8%" means the Bears' Super Bowl chance is 1.8 points higher if your
  team wins than if it loses. On the Super Bowl list, a pick also shows how
  much it moves the Bears' playoff odds, which are bigger numbers and easier
  to feel. Now and then the two goals disagree: a pick that helps the Super
  Bowl chance can cost playoff odds, and then that number has a minus sign,
  such as "−1.4% playoff odds".
- **Probably the Packers** instead of "Root for the Packers" marks a lean:
  the pick holds with the model as it is, but turns the other way under a
  reasonable change to its assumptions, such as the betting line being off,
  teams being further from their ratings than we think, or the game's
  result also saying how good the two teams really are (a big upset can
  mean a team is better than its rating, not just luckier). The first
  reason under it says which. Treat a lean as a gentle nudge, not a sure
  thing. Every pick is checked this way, so one that still says "Root for"
  held up under all of them.
- **Why it matters**, one tap away on every game: how the game reaches the Bears (a division
  rival, the wild-card race, a tiebreaker such as strength of victory, or
  who the Bears might meet in the Super Bowl), which way each effect pulls
  and how big it is, and the net when they pull opposite ways.

Games are sorted by the size of the swing, so the ones at the top are the
ones to really care about. The games with no pick fold into one line
under them ("9 games that don't matter to the Bears"); tap it to see them.
A game with no pick says one of:

- **Doesn't matter:** the result changes the Bears' odds by less than about
  0.05 points either way. Enjoy the game.
- **Too close to call:** there is a tiny edge, but it is too small for the
  simulation to be sure which way it goes.
- **Can't matter:** neither result can change anything for the Bears this
  season.

If the Bears have been eliminated, the page says so instead of listing
games. The footer says when the page was last updated; tap the time to see
how many seasons it simulated and the latest game it includes.

## How to change what the games are ranked by

Above the list are three buttons (two for a team outside the NFC North).
The one that's highlighted is in use:

- **Bears Super Bowl** (the default; it carries your team's name when you
  pick another team): ranks games by how much they move the Bears' chance
  of winning the Super Bowl.
- **Make the playoffs** (**Playoffs** on a phone): ranks games by how much
  they move the Bears' chance of making the playoffs at all. Use it when
  you just want to get in.
- **NFC North** (for NFC North teams only): ranks games by how much they
  move the chance that the Bears, Lions, Packers and Vikings all reach the
  divisional round. It's a long shot for division pride, so many games show
  "Doesn't matter" here.

The line under the buttons says which goal the list is using. Your choice
resets to Bears Super Bowl when you reload the page.

## How to use it in the playoffs

Once the regular season ends, the page shows the playoff round ("Wild card
round, 2026 season") instead of the week, and lists that round's games as
soon as their matchups are set. If the Bears are in, their own game is
usually the one that matters most; the other NFC games decide who they could
face next, and the AFC games who they could meet in the Super Bowl.
**Make the playoffs** disappears, since the Bears are in or out already,
and **NFC North** goes after the wild card round, once that goal is decided.
When the Bears are knocked out, the page says there is nothing left to root
for.

## How to tell us a verdict is wrong

Under **Why it matters** on each game is a button, **Disagree? Tell us why**. Nothing is sent
by looking at the page or by tapping it:

1. Tap the button. A short form opens that names the game and the verdict
   you disagree with, such as "Root for the Eagles" or "Doesn't matter".
2. Under **Why? What did we get wrong?** write a sentence or two (up to
   200 characters). The form says exactly what **Send** will send and
   where.
3. Tap **Send**, or **Cancel** to close the form and send nothing. After
   Send the game says "Thanks for telling us why. It was sent."

What you write helps us find verdicts that are wrong or badly explained.
Here is exactly what the page sends and where it goes:

- **Send** sends the game, the verdict shown, the team whose guide you are
  reading, the ranking you are on and what you wrote to our feedback
  service at `jimhillr-telemetry.jim-hill-r.workers.dev`, a separate
  address from the page, run on Cloudflare. Nothing else, and no id.
- **Opening a ranking** (Bears Super Bowl, Make the playoffs or NFC North)
  also sends which ranking and which version of the page (A or B) you saw,
  once per visit, but only if you have agreed to measurement. It carries
  no id, so views can't be tied to you or to each other. If your browser
  has Do Not Track or Global Privacy Control turned on, it is never sent.
- **Your IP address** is read by our feedback service only to stop one
  device from sending too many events at once. It is never stored.
- **Where it ends up:** our feedback service keeps what it gets for about
  90 days, then deletes it. Each week we count how many fans disagreed
  with which verdicts, and how many views each version got, to decide what
  to fix. Only those counts are kept longer. What you wrote is never
  shared with anyone and is deleted when the 90 days are up.
- **Page views:** Cloudflare Web Analytics, which hosts the site, counts
  visits without cookies or a personal id.

There are no cookies and no sign-in. Only if you have agreed to them,
your browser keeps a random id that keeps you on the same version of the
page each visit (only the version, A or B, is ever sent) and a mark that
you opened a ranking this visit; [Privacy](#privacy) lists everything it
keeps. Because you send feedback
on purpose, the button is there even when your browser has Do Not Track or
Global Privacy Control on. Every team's guide has it, and each message says
which team's guide it was on, so each team's feedback is counted apart.

## How fast the odds update after a final

When a game ends, Bear Down plays the rest of the season again with the
new result and keeps the new odds on its own odds service. The page opens
with the odds the site was built with, so it shows something at once, then
asks the odds service for newer ones and switches to them in place if
there are any. Today the odds are worked out again when the site is
rebuilt, so a final usually shows within the hour on a game day; open the
page again or pick your team again to check for newer odds. The footer
says when the odds you see were worked out ("Updated ...").

The site checks for new final scores every 10 minutes during these
windows, US Eastern time (an hour later from September to early
November):

| When | Checks run |
| --- | --- |
| Thursday night | 10:05 PM to 12:55 AM |
| Saturday | 7:05 PM to 12:55 AM |
| Sunday | 3:05 PM to 12:55 AM |
| Monday night | 10:05 PM to 12:55 AM |

It is also rebuilt whenever Bear Down itself changes, and once a week on
Sunday morning. What you can count on:

- **Most games:** a final usually shows within an hour of the game
  ending.
- **Games that end before a window opens,** such as Saturday afternoon
  games late in the season or Sunday's early international games: soon
  after the window opens (7:05 PM Saturday, 3:05 PM Sunday).
- **Games on other days,** such as Christmas: by the next window.
- **When the checks start late:** the service that starts them sometimes
  runs them hours late or skips some (on 13 December 2026 it started 1 of
  10, eight hours late). Then a final can wait until the next window or
  the Sunday morning rebuild.
- **The results file itself** comes from nflverse, a free public NFL data
  project, which can run a little behind the final whistle.

We're moving these checks onto Bear Down's own service, so each final
starts a refresh as soon as it is in; this section will change when it
does.

If the odds service can't be reached, the page keeps the odds it was built
with and says at the bottom of the guide, under "Updated ...", how old
they are, for example "Couldn't check for newer odds. These are from
2026-12-14 13:05 UTC, 3 hours ago."
Asking for the odds uses the same invisible check and 15-minute pass as
live scores (below), with no cookie and no id.

## How to follow a game live

While a game is on, its card shows the score, the quarter and the clock,
for example "Lions 17, Vikings 14 · Q3 4:12", and above the games the page
says how old the scores are and where they come from: "Live scores updated
8 seconds ago, from BALLDONTLIE". Keep the page open; it checks about every
15 seconds while a game is on, and not at all while the tab is hidden or
you are offline.

- **Delayed** means the scores are more than 30 seconds old.
- Past 2 minutes the page hides them and the card says "In progress"
  again, because an old score shown as current is worse than none.
- A game says **Final** only when the score source says so, and "Final,
  being checked" when two sources disagree.
- "Live scores are paused until midnight UTC" means the day's limit of
  requests is spent; the cards go back to kickoff times until then.

Live scores don't change the picks: those still come from the simulated
seasons and update after games finish. Getting the scores sends no cookie
and no id. On bear-down.jimhillr.com the page first runs Cloudflare
Turnstile, an invisible check that the request comes from a real browser on
our site, and gets a 15-minute pass that it keeps in memory only; the page
stores nothing on your device for it. If the check can't run, the cards
show kickoff times without live scores.

## How to look back at a past week

Beside the week's name at the top, the week picker (it says **This week**)
lets you pick an earlier week of the season
(it appears once the site has some to show). Choose one and the page shows
that week's guide in the same layout, from the results known before that
week: your team's odds then and which games to root for. Picking another
team goes back to this week, with that team's past weeks in the picker. A note at the top
says which week you're looking at, and **Back to this week** (or **This
week** in the picker) returns to the current guide.

A past week is rebuilt with today's model each time the site is rebuilt, so it can differ a
little from what the page said that week, for example after an
improvement to the odds or the explanations. Past weeks have no "I disagree"
button and no celebration banner.

## How to find the cheapest way to watch

Bear Down works out the cheapest way to watch your team's remaining
regular-season games at home, without an antenna.

1. Open **Watch** in the menu. At its top, pick **In market** if your
   local CBS and FOX stations are your team's, or **Out of market** if you
   live anywhere else in the US. Tap **?** beside it for help, with your
   team's home TV area described. That is all it asks: never your address
   or location. Your browser remembers the answer, like the star.
2. In the rooting list, your team's game says which channel shows it and
   which service you'd watch it on. **Watch plan** there opens the same
   page.
3. The watch plan shows the total, then **Game by game** (each game's
   channel or stream and which of your subscriptions shows it) and
   **Subscribe and cancel** (the day to sign up for each service and the
   last day to cancel before it renews). A monthly plan runs 30 days from
   the day you subscribe; NFL Sunday Ticket is paid once for the rest of
   the season. Week 18's channels are set only after week 17, so its game
   is counted once they are. Under each game, Bear Down says where its
   channel comes from: the date we checked it and a link to where we found
   it, or, for a Sunday afternoon game, the league's rule that puts it on
   CBS or FOX.
   When another plan costs at most $10 more (fewer subscriptions, say),
   a line under the total names it, such as "For $7.04 more: FOX One and
   YouTube TV, 3 subscriptions instead of 7". Tap it to see its steps.
4. **Prices** lists each price with the date we last checked it and a link
   to where we found it. Prices are before tax, with ads, and without
   trials or deals, and they change often, so check before you buy. Bear
   Down earns nothing from these services.
   Under them, **Deals that may lower this** lists deals on the services
   your plan buys, such as a bundle of two of them or a membership you may
   already have that includes one, each with the date we checked it, its
   last day when it has one, and a link to where we found it. Whether you
   get a deal depends on you (a new subscriber, a member somewhere), so it
   is never taken off the total. The links are plain links: no affiliate
   codes and no tracking.
5. **Picks** in the menu returns to this week's games, and so does your
   browser's Back button. The watch plan has its own link
   ([bear-down.jimhillr.com/?view=watch](https://bear-down.jimhillr.com/?view=watch)),
   so you can share it.

## How to see the week ahead

**Schedule** in the menu (or
[bear-down.jimhillr.com/?view=schedule](https://bear-down.jimhillr.com/?view=schedule)) opens
**The week ahead**: every game this week, in kickoff order under each
day, so you don't need another site to follow your week.

- A finished game shows **Final**, the score and whether the result was
  good or bad for your team. Tap it to see what we said before it: who
  we rooted for, the line, our win chance and where it was on.

- Each game shows its kickoff time (US Eastern), the betting line, such
  as "Line: Chiefs by 3.5", and our chance for the favorite to win.
- **TV** names who shows it. "In some markets" means a Sunday afternoon
  CBS or FOX game that only some areas get. Beside it, Bear Down says
  where that comes from: the date we checked it and a link, or the
  league's Sunday afternoon rule. Week 18 and playoff channels say
  "Channel not set yet" until the league sets them.
- The pill says what the game means for your team's Super Bowl odds:
  who to root for and by how much, or that it doesn't matter. Your
  team's own game has a colored edge.
- The small print names the sources (nflverse for the schedule and
  lines; the win chances and picks are ours) and when the page was
  built. If it hasn't been rebuilt for more than a day, it says so,
  since kickoff times and channels can change.

## How to see the standings

**Standings** in the menu opens the standings page:

- **Playoff seeding** for the AFC and the NFC: the seven teams that would
  make the playoffs if the season ended today, in seed order, then
  everyone else in line.
- **Every division**, with each team's record, division record and
  conference record.
- **Ties explained.** Under each table, one line per tie says which
  tiebreaker decided it, such as "Tied at 10-6: Steelers ahead of Ravens
  on head-to-head."
- **Marks** beside every team: **Clinched division**, **Clinched playoff
  spot**, **In the hunt** or **Eliminated**. A mark only appears once it
  is certain from wins and losses, so a team that is in or out only on a
  tiebreaker shows **In the hunt** until its games are done.

The top of the page says which day's games it includes, when it was
built and when the next game kicks off. It is rebuilt with the rest of the
site, usually within an hour of a final on game days (see [how fast the
odds update](#how-fast-the-odds-update-after-a-final) for when a final can
take longer). Bear Down works the standings out
itself from the nflverse results, and the NFL's own tiebreakers after
strength of schedule (which use points) aren't counted.

## How to see who is hurt

**Injuries** in the menu opens the injuries page on your team's game,
with your team and its opponent together:

- **One line per game** of the week, in kickoff order. Yours opens with
  both teams' reports; tap another to open it.
- **Each player listed**: position, injury, how much they practiced at
  the week's last practice (**Did not practice**, **Limited** or
  **Full**) and their game status (**Out**, **Doubtful** or
  **Questionable**). **None** means the player is expected to
  play; game statuses come with the final report, the day before the
  game.
- **Teams on a bye** are listed at the bottom.

The top of the page says whose week the reports are from, when nflverse
last updated them and when the page was built. Before a week's first
reports (Wednesday for Sunday games) it shows the week before's and
says so. The reports come from nflverse, which republishes the league's
reports and updates them every day in season; if nflverse hasn't updated
for more than three days during the season, the page says **Not updated
since** with the date. Players ruled inactive about 90 minutes before
kickoff aren't on it, since teams announce those after the last report.

## How to check how accurate the odds are

**How it works** in the menu (also linked from the line at the bottom of
the guide that says when it was updated) says what the model
uses and what it can't see, then shows how the odds have done:

- **What we've said this season.** Since the record started, every build
  of the page is saved exactly as it was published, never rebuilt. Each
  game is scored on the last win chance we showed before it was played:
  the table shows, for example, how often the favorite won when we gave
  it 60 to 70%. Playoff odds are scored once the playoff field is set and
  Super Bowl odds once it has been played. While there are only a few
  results it says they are too few to judge by.
- **Tested on 2005 to 2025.** The same model run on every past season
  from what was known before each week, with the same tables.
- **What the model uses and what it can't see**, at the top. A game's win chance
  comes from the betting line when one is posted (this week's games and
  usually next week's), and after that from Elo team ratings built from
  results and moved three quarters of the way toward what those lines say about
  each team, so a quarterback injury the line has priced in still counts
  a month later. It can't see injuries, rest or weather except as far as the
  betting line already counts them.

Every number is a chance, not a promise: a team we give 70% should still
lose about three times in ten. The odds are good when, over many games,
our 70% calls come true about 70% of the time, and that is what the
tables let you check.

## How to see team and player stats

**Stats** in the menu opens your team's stats page:

- **Season**: points, yards, passing and rushing for and against,
  turnover margin, sacks, sacks allowed and penalty yards, each with the
  team's rank in the league, where 1st is best.
- **Last game**: the score and the two teams side by side: yards,
  passing, rushing, turnovers, sacks, penalties and field goals.
- **Leaders**: the team's top three in passing, rushing, receiving,
  tackles, sacks and interceptions.

**League leaders and every team** at the bottom opens the league's top
five in each and a link to every team's page. The standings, injuries and
stats pages carry the same menu and look as the rest of the site, in
light or dark.

The numbers come from nflverse, a free public NFL data project, which
adds each game overnight after game days and the league's stat
corrections by Thursday. The top of the page says which week it goes
through, when nflverse last updated it and when the page was built, and
says so in bold when nflverse is two or more days behind a game that has
been played. A player traded during the season shows all of their
numbers under their latest team. If the stats couldn't be read, the page
says so and they come back with the next build.

## How to change the colors

In the top bar, **Dark** / **Light** switches between the night-stadium
and daylight looks in one tap (on a phone it is the moon or sun button
beside the name). Without a choice, the page matches your
device, and your browser remembers the one you pick.

Accessible mode (larger, easier-to-read type and stronger contrast) follows
your device: turn on **Increase contrast** in macOS or iOS, or a
**Contrast theme** in Windows, and the page switches with it.
Reduced motion follows your device's setting too.

## Privacy

There are no cookies and no sign-in. Your browser keeps a few things for
itself, on this device only; none of them is sent anywhere:

- **The team you starred**, so the page opens on it (`bear_down.star` in
  `localStorage`). Unstar it to remove it.
- **Dark or Light**, if you picked one (`ds-theme` in `localStorage`).
- **In market or Out of market**, if you picked one under
  [How to find the cheapest way to watch](#how-to-find-the-cheapest-way-to-watch)
  (`bear_down.watch_market` in `localStorage`).
- **A random id**, only if you have agreed to experiments, that keeps you
  on the same version of the page, A or B (`bear_down.ab_id` in
  `localStorage`). Without it the page picks a version each time it loads
  and keeps nothing. Only the version is ever sent, never the id.
- **A mark that you opened a ranking this visit**, only if you have agreed
  to measurement, so the page tells our feedback service at most once per
  visit (`bear_down.seen.…` in
  `sessionStorage`, which your browser clears when you close the tab). It
  is never made when Do Not Track or Global Privacy Control is on.

An older version of the page kept every team you picked under
`bear_down.team`; the page now deletes it. You can clear all of these at
any time in your browser's settings for this site.

What feedback sends, where
it goes and how long it's kept are under
[How to tell us a verdict is wrong](#how-to-tell-us-a-verdict-is-wrong). Cloudflare Web
Analytics counts visits without cookies or a personal id. Live scores and
the latest odds come from our own scoreboard service: no cookie, no id,
and it keeps no log of who asked. To keep them to this site, the page runs
Cloudflare Turnstile once when it first reads them. Turnstile looks at signals from
your browser to tell it from a script. Our service doesn't pass your IP
address on when it checks the answer, and the pass holds only a random
number for rate limits, nothing about you, and lives in the page's memory
for 15 minutes.

## How to support Bear Down

Bear Down is free and stays free, with no ads, and nothing about you is
ever sold. Open **Support Bear Down** at the bottom of the page to see how
it is paid for. We don't take money yet; if we ever do, paying will
never unlock anything and not paying will never lock anything. **See
where the money goes** there opens Bear Down's own money page
(`/money`): any money it costs or receives goes only to running and improving the app, and a public
page with every dollar in and out is coming soon.

## Getting help

- **"Loading this week's games…" never goes away, or the page says it
  couldn't load the rooting guide.** Reload the page. Bear Down needs a
  recent Chrome, Edge, Firefox or Safari with JavaScript turned on.
- **The odds don't include a game that just ended.** A final usually
  shows within an hour on game days, but the checks only run in set
  windows (Thursday, Saturday, Sunday and Monday evenings), sometimes
  start hours late, and read a public results file that can itself run a
  little behind. So a final can take until the next game night to show.
  [How fast the odds update](#how-fast-the-odds-update-after-a-final)
  lists the windows. The footer says which game is the latest one
  included and when the guide was built.
- **"No games this week."** There are no games left to play in the week
  the page is showing, such as between the end of the regular season and
  the next update. Check back after the next update.
- **The page shows a different team than I expected.** It opens on the
  team in the link, or else the team you starred, or else the Bears.
  Choose yours from the team list at the top left and tap the star at the
  top right to keep it.
- **A friend sees a slightly different verdict on a close game.** We're
  testing two "doesn't matter" lines, so some browsers call a few more
  tiny edges than others. The big games are the same for everyone.

To report a problem or a verdict you disagree with, tap **Disagree? Tell us
why** on that game and say why. For
anything else, tell the person who shared Bear Down with you, with what you
saw and on which device.
