# 0014. Each team's own rallying cry as the page title

- Status: Accepted, by Jim's approval of the pull request that adds it
- Date: 2026-12-06
- Builds on: [0011](0011-any-team.md), [0012](0012-team-colors.md)

## Context

The app is named for the Bears' "Bear Down". Since decision 0011 any fan
can pick their team, and since 0012 the page takes on that team's
colors, but a Bengals fan still reads "Bear Down" across the top. Jim,
2026-12-06: "I think it would be awesome if when you change the team in
bear down the title of the page changes. I have no idea what all teams
have as far as fun little individualized sayings, but I do no bengals
say, 'who dey'. Can we research all teams history and make this a
reality?"

## Decision

- **The cry is the heading and the tab title.** Picking a team (or
  opening `?team=CIN`) shows its cry, such as "Who Dey", as the
  masthead's heading, and sets the browser tab to "Who Dey: which NFL
  games to root for this week". The Bears keep "Bear Down" and the title
  the page ships with, so a plain visit, search results and link
  previews don't change. The footer still names the app "Bear Down".
- **Fans' own words first.** For each team we pick, in order: a cry fans
  started (in the stands, on radio, online); then one a player, coach,
  announcer or fan song started that fans took up; and only where
  neither is widely known, a team slogan fans adopted. Of the 32, 19 are
  the fans', 9 an insider's and 4 a team's (Broncos, Colts, Titans,
  Commanders).
- **Never a cry that mocks a people.** The Chiefs get "Chiefs Kingdom",
  not the stadium's war chant and chop.
- **Sourced in the repo.** [team-cries.md](../team-cries.md) gives each
  cry's origin, a source and any trademark we found; `core/src/cries.rs`
  holds the words (moved from `web/src/cries.rs` on 2026-12-13 so the
  prerendered page shares them), and a test fails if the two disagree.
- **Built in, not fetched.** The cries are compiled into the page, so
  switching teams fetches nothing new. The prerendered guide in
  `index.html` is the Bears' (decision 0011's default), so it keeps
  "Bear Down"; another team's cry shows once the app starts, with its
  colors.

## Trademarks

Several cries are registered marks: the Bengals hold WHO DEY for
clothing and entertainment services, the Bills applied for BILLS MAFIA,
the Vikings registered SKOL, Who Dat? Inc. claims WHO DAT, and others are
reported. We use each the way fans and the press do, as words that name
the team a fan roots for, on a free page that sells nothing with them,
and we never put them on merchandise, a logo or a paid feature. That is
an engineering judgment, not legal advice; Jim decides whether to ask a
lawyer before any paid feature ships. The page shows no team logos or
wordmarks, as decision 0012 already said.

## Cost at scale

| Scale | Money | What binds | Build effort |
| --- | --- | --- | --- |
| Now (32 teams, about 30 projects) | $0. No service; 32 short strings in the wasm. | Nothing: under 1 KB of page weight | This PR |
| 5x (about 150 projects) | $0. | Nothing; other apps don't use it | None |
| 100x (about 3,000 projects) | $0. | Nothing | None |

## Downsides

- Fans may disagree with a pick, and a few are thin (the Ravens' "Ca-Caw!"
  has the weakest sourcing, and the Patriots' "#LFG", which the owner
  picked over the plain "Let's Go Pats", is a general sports hashtag).
  Changing one is a two-line PR; [team-cries.md](../team-cries.md) says
  how.
- A trademark holder could object. The words are in one file, so one is
  easy to swap for a fan cry with no mark.
- Opening another team's link shows the Bears' prerendered guide, "Bear
  Down" included, until that team's guide loads. Since 2026-12-13 it is
  styled and swaps in one frame (the prerender load flicker fix), so it no
  longer flashes unstyled or blank.
