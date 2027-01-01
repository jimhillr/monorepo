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
show ([how fast the odds update](rooting-guide.md#how-fast-the-odds-update-after-a-final)
says when the checks run).

## Getting started

1. Open <https://bear-down.jimhillr.com> in a browser on your phone,
   tablet or computer. Nothing needs installing and there is no sign-in.
2. The top of the page shows the Bears' record, the week and season, and
   their odds of winning the Super Bowl, making the playoffs and reaching
   the divisional round. A line under the team's name says what the page is for: who to
   root for this week to help the Bears. A header above it, in your team's colors, follows the
   schedule: on game day it shows the opponent, the kickoff time and your
   team's rallying cry, then "Game on!" once it kicks off. For three days
   after a win it celebrates it with the score and a line or two about
   where things stand now, such as a playoff spot they clinched, how
   many wins away the next goal is, their place in the NFC North, a winning
   streak or the next playoff round. Other days it shows your team's next game.
3. Below that is this week's list of games, the most important first.
4. The menu under the name is the same on every page: **Picks** (this
   week's games to root for), **Threats** (the rivals whose wins cost
   your team the most), **Schedule**, **Watch**, **Standings**,
   **Matchups**, **Injuries**, **Stats** and **How it works**. On a phone, swipe it
   sideways to reach the last ones.

The page opens on the Bears. To follow another team, see "How to pick your
team" below.

## How to pick your team

The team at the top left of the page opens a list of all 32 NFL teams (on
a phone it says "Team" over your team's short name, such as CHI; tap it). Choose yours
and the page shows that team's guide: its record and odds, and which games
to root for to help that team win the Super Bowl or make the playoffs,
with every explanation written for that team.

- The address changes to the team's own (for example `/teams/DET` for
  the Lions), so you can bookmark it or send the link to a friend and it
  opens on that team; a preview of the link names the team too. Older
  `?team=DET` links still work. The menu keeps your team as you move between pages.
- Picking a team doesn't stick: next time the page opens on the Bears. To
  make it open on your team every time, tap the star at the top right,
  beside the light or dark button; it fills in and your browser
  remembers it. Tap it again to go back to the Bears.
- The page takes on your team's colors: the scoreboard at the top and the
  buttons and highlights change to match. They are adjusted where needed so
  text stays easy to read in light, dark and accessible mode.
- The heading at the top and the tab title change to your team's fan
  rallying cry, such as "Who Dey" for the Bengals or "Go Pack Go" for the
  Packers. The Bears keep "Bear Down". If you think your team's should be
  different, tell us (see "Getting help"). On Schedule, Watch and How it
  works the tab names the page first, such as "Schedule: Who Dey", so you
  can tell your tabs and bookmarks apart.
- Every week of the season and the "I disagree" button are on every team's guide.

## How to find your way around this guide

This page covers getting started, your team, the colors, privacy and
getting help. The rest of the guide is a page for each part of the site:

- [The rooting guide](rooting-guide.md): how to read this week's list of
  games and its verdicts, see your team's biggest threats, use it in the
  playoffs, tell us a verdict is wrong, follow a game live, look back at a
  past week, how fast the odds update and how accurate they are.
- [Watching the games](watching.md): the cheapest way to watch your
  team's games, and the week ahead with every game's channel.
- [Standings, injuries and stats](standings-injuries-stats.md): the
  playoff seeding and divisions, who is hurt, and team and player stats.
- [How we pick a side](how-we-pick.md): how we prove
  who to root for, in plain words, with the full math behind a link.

On the site every page of the guide starts with the same contents list.

## How to get around by keyboard or screen reader

Press **Tab** once on any page for **Skip to content**, then **Enter**: it
jumps past the team list and the menu. On the picks page every game is a
heading, so a screen reader's next-heading key goes from game to game.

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

There are no cookies and no sign-in, except on
[the page for the people who run Bear Down](#for-the-people-who-run-bear-down).
Your browser keeps a few things for
itself, on this device only; none of them is sent anywhere, except the
passes for live scores, which go only to our scoreboard service:

- **The team you starred**, so the page opens on it (`bear_down.star` in
  `localStorage`). Unstar it to remove it.
- **Dark or Light**, if you picked one (`ds-theme` in `localStorage`).
- **Your answer to the privacy question**: which of experiments and
  measurement you agreed to, and when (`jimhillr.consent.v1` in
  `localStorage`). Change it any time under **Privacy choices** at the
  bottom of the page. After 12 months (6 if you said no to both) the page
  asks again.
- **In market or Out of market**, if you picked one under
  [How to find the cheapest way to watch](watching.md#how-to-find-the-cheapest-way-to-watch)
  (`bear_down.watch_market` in `localStorage`).
- **A random id**, only if you have agreed to experiments, that keeps you
  on the same version of the page, A or B (`bear_down.ab_id` in
  `localStorage`). Without it you always see version A, and the page
  keeps nothing for this. Only the version is ever sent, never the id.
- **A mark that you opened Picks this visit**, only if you have agreed
  to measurement, so the page tells Bear Down at most once per
  visit (`bear_down.seen.…` in
  `sessionStorage`, which your browser clears when you close the tab). It
  is never made when Do Not Track or Global Privacy Control is on.
- **A pass for live scores and the latest odds**, one for each of the last
  three networks you used (your Wi-Fi and your mobile data, say), kept so
  your next visits show scores sooner (`bear_down.pass` in `localStorage`).
  A pass works for 12 hours at most, and stays until newer ones replace it
  or you clear this site's data.
- **The last live scores and odds the page read**, so a reload shows them
  right away without asking again each time (`bear_down.scores` and
  `bear_down.odds` in `sessionStorage`, which your browser clears when you
  close the tab). They hold the team you were looking at, nothing else
  about you, and are never sent.

Older versions of the page kept every team you picked under
`bear_down.team`, and what you ranked the games by under
`bear_down.ranking`; the page now deletes both. You can clear all of these at
any time in your browser's settings for this site.

What feedback sends, where
it goes and how long it's kept are under
[How to tell us a verdict is wrong](rooting-guide.md#how-to-tell-us-a-verdict-is-wrong). Cloudflare Web
Analytics counts visits without cookies or a personal id.

Bear Down also counts how many people use it and how often, on its own
server. When a page opens it says so, and whether that starts a new visit:
no cookie, no id, and nothing kept in your browser. To count you once a
day, our server mixes your IP address and your browser's name with a random
number into a scrambled code, uses it to update a tally that can't list who
was in it, and forgets the code. When the day ends (midnight UTC) the tally
and its random number are deleted and two numbers stay for about 2 years:
visitors and visits. Cloudflare's recovery copies can hold the tally up to
30 days more. To not be counted, say no to **Measurement** under **Privacy
choices**, or turn on Do Not Track or Global Privacy Control.

Live scores and
the latest odds come from our own scoreboard service: no cookie, no id,
and it keeps no log of who asked. The first scores show right away. To keep
the updates to this site, the page then runs Cloudflare Turnstile whenever it
needs a new pass for them. Turnstile looks at signals from
your browser to tell it from a script. Our service doesn't pass your IP
address on when it checks the answer. The pass lasts 12 hours and holds a random number for rate limits and a scrambled
code of your IP address, so it works only from where it was given; if you
move from Wi-Fi to mobile data, the page uses the one it kept from there or gets a new one at once. Our service counts
each address's requests for one day, also as a scrambled code and in memory
only, so no one can use up live scores for everyone. If scores are sent to your
page over one open connection, the pass's code stays with that connection
while it is open, about an hour at most. It never stores your address.

If you run Bear Down and sign in on its page, your sign-in is with your
jimhillr account, on `account.jimhillr.com` (Auth0 runs it, and sets its own
cookies there). While you are signing in, your browser keeps a few random codes
that show the sign-in is yours (`auth_app_state` in `sessionStorage`), and
they are deleted when you come back. Bear Down then knows your email while the
page is open. For an admin it keeps an account number, what they are called and
when they became one; for anyone else it keeps nothing.

## How to support Bear Down

Bear Down is free and stays free, with no ads, and nothing about you is
ever sold. Open **Support Bear Down** at the bottom of the page to see how
it is paid for. We don't take money yet; if we ever do, paying will
never unlock anything and not paying will never lock anything. **See
where the money goes** there opens Bear Down's own money page
(`/money`): any money it costs or receives goes only to running and improving the app, and a public
page with every dollar in and out is coming soon.

## For the people who run Bear Down

You don't need this to use Bear Down. If you run it:

1. Go to <https://bear-down.jimhillr.com/admin> and press **Sign in with
   jimhillr**.
2. The top of the page says what is wrong with the live scores and odds right
   now, and what to do about each. **Nothing is wrong right now** means just
   that.
3. **People and access** shows who can use this page. **Flags** turns an
   unfinished feature on for chosen people. Each change asks why, and is kept
   under **History**.
4. **Visitors** shows how many people came and how often: today so far, the
   last 30 days, and each day on a chart (press a day for its numbers) and in
   a table. The 30 days' visitors are a range, because Bear Down never follows
   anyone from one day to the next, so it can't tell who came back.

Reloading the page signs you out of it; press the button again to come back.
**Sign out** also signs you out of your jimhillr account on this browser. On a
shared computer, always sign out.

If it says **You don't have access to this page**, you may be signed in with
another account: sign out and try the right one. The owner of Bear Down sees a
**Become an admin** button there, for when no admin can sign in.

## Getting help

- **"Loading this week's games…" never goes away, or the page says it
  couldn't load the rooting guide.** Reload the page. Bear Down needs a
  recent Chrome, Edge, Firefox or Safari with JavaScript turned on.
- **The odds don't include a game that just ended.** A final usually
  shows within an hour on game days, but the checks only run in set
  windows (Thursday, Saturday, Sunday and Monday evenings), sometimes
  start hours late, and read a public results file that can itself run a
  little behind. So a final can take until the next game night to show.
  [How fast the odds update](rooting-guide.md#how-fast-the-odds-update-after-a-final)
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
why** on that game and say why. The same button is under the list on
**Threats**, for a rival you think is too high or too low. For
anything else, tell the person who shared Bear Down with you, with what you
saw and on which device.
