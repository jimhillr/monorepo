# Standings, injuries and stats

The league table, this week's injury reports and the season's numbers,
each a page of its own in the menu. Back to the [user guide](README.md).

All three open on the latest, or on the week you picked on another page. The
row at the top shows another week: see
[how to see another week](rooting-guide.md#how-to-see-another-week).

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
- **Marks** beside every team: **Clinched No. 1 seed**, **Clinched
  division**, **Clinched playoff spot**, **In the hunt** or
  **Eliminated**. A mark only appears once results and tiebreakers make it
  certain. That includes strength of victory and strength of schedule,
  as soon as the games left can't turn them around. A race that rests on
  points shows **In the hunt** until its games are done.
- **Magic numbers** from the last four games on, for the division leader,
  the team in the No. 1 seed and the teams in a playoff spot. "Bears: 3
  vs. Lions and 2 vs. Vikings, or 2 Bears wins" means the Bears' wins plus
  Lions losses have to reach 3, and their wins plus Vikings losses 2.
  Beating the rival takes 2 off, or 3 when it also decides a tie, so two
  Bears wins are enough on their own. See [how a magic number is worked
  out](rooting-guide.md#how-a-magic-number-is-worked-out).

A line under the tables says which day's games it includes, when it was
worked out and when the next game kicks off. The page takes each final soon
after the odds do, usually within the hour (see [how fast the odds
update](rooting-guide.md#how-fast-the-odds-update-after-a-final) for when a
final can take longer); open it again to see a new one. Bear Down works the standings out
itself from the nflverse results, and the NFL's own tiebreakers after
strength of schedule (which use points) aren't counted.

If about four hours pass after that next kickoff and the page still
doesn't have its result, a **Not updated since** note appears
at the top, so you know these standings may be missing a game.

## How to see who your team can meet in the playoffs

**Matchups** in the menu opens your team's matchups page. It opens with
four weeks of the regular season left and says so before that.

1. Tap a team. Teams in your conference come first, and the line under
   each name says the rounds you can still meet in: **wild card**,
   **divisional** or the conference **championship**. Teams in the other
   conference can only be met in the Super Bowl.
2. Each line inside is a pair of seeds that leads to a game, such as
   "Bears No. 2, Seahawks No. 7". The seeds alone decide who plays in the
   wild card round. A later round also takes playoff wins, and the line
   lists them.
3. Tap a pair to see **one way the season ends on these seeds**: what
   both teams do in their own games, and the results elsewhere that this
   way needs. "The rest go by record" means every other game goes to the
   team with the better record today, or the home team when the two are
   level. There are often more ways than the one shown.

Teams you can't meet are listed under the others with the reason. Bear
Down says "can't" only when it is proven: the team is out, no seeds the
two can still end on lead to a game, or every way the games left can go
was played. "Not known" means it found no way and no proof.

Nothing here is an odd or a prediction. Every way shown was played out
with the NFL's tiebreakers, taking no game left to end in a tie. The page
is worked out again after each final, usually within the hour, so open it
again to see a new one. If a final is missing about four hours after the
game kicked off, **Not updated since** appears at the top.

**In the playoffs** the seeds are set, so the page says your team's next
game first. Then each team still in has its round, whose home the game
would be at, and which games have to go which way before it. The best seed
left always plays the worst, so other teams' results can change who you
get. Once your team is out, the page says which game ended its season.

## How to see who is hurt

**Injuries** in the menu opens the injuries page on your team's game,
with your team and its opponent together:

- **One line per game** of the week, in kickoff order. Yours opens with
  both teams' reports; tap another to open it.
- **Each player listed**: position, injury, how much they practiced at
  the week's last practice (**Did not practice**, **Limited** or
  **Full**) and their game status (**Out**, **Doubtful** or
  **Questionable**). **None** means the player is expected to play.
  **Not known yet** means the team's final report, which has the game
  statuses, wasn't in when the page was built. That report comes two
  days before a Saturday, Sunday or Monday game and the day before any
  other, and shows here the next morning, soon after 2 AM ET.
- **Teams on a bye** are listed at the bottom.

A line under the games says when nflverse last updated the reports and
when the page was built. Before a week's first reports (Wednesday for
Sunday games) the top of the page says it shows the week before's. The
reports come from nflverse, which republishes the league's
reports and updates them every day in season; if nflverse hasn't updated
for more than three days during the season, the page says **Not updated
since** with the date at the top. The page picks up each morning's reports
when you open it; with JavaScript off it shows the ones from its last build. Players ruled inactive about 90 minutes before
kickoff aren't on it, since teams announce those after the last report.

## How to check how accurate the odds are

**How it works** in the menu (also linked from the line at the bottom of
the guide that says when it was updated) opens with one sentence and one
number: the Brier score of this season's game picks (lower is better),
beside what always guessing the average would score. Then it says what the
model uses and what it can't see, and two rows open the tables:

- **This season's record.** Since the record started, every build
  of the page is saved exactly as it was published, never rebuilt. Each
  game is scored on the last win chance we showed before it was played:
  the table shows, for example, how often the favorite won when we gave
  it 60 to 70%. Playoff odds are scored once the playoff field is set and
  Super Bowl odds once it has been played. While there are only a few
  results it says they are too few to judge by.
- **Tested on 2005 to 2025.** The same model run on every past season
  from what was known before each week, with the same tables.
- **What the model uses and what it can't see**, above them. A game's win chance
  comes from the betting line when one is posted (this week's games and
  usually next week's), and after that from Elo team ratings built from
  results and moved three quarters of the way toward what those lines say about
  each team, so a quarterback injury the line has priced in still counts
  a month later. It can't see injuries, rest or weather except as far as the
  betting line already counts them.

Every number is a chance, not a promise: a team at 70% still loses about
three times in ten. The odds are good when, over many games,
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
numbers under their latest team. The page picks up each morning's stats when you
open it; with JavaScript off it shows the ones from its last build. If the
stats couldn't be read, the page says so until they can.
