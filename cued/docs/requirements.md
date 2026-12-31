# Cued requirements

What Cued promises the people who use it, in the format of
[standards/docs/evals.md](../../standards/docs/evals.md). Written
2026-12-31 from Jim's request of 2026-12-30 and his answers to the
interview that day, numbered as in
[the MVP plan](plans/2026-12-mvp.md#what-jim-decided). They cover the
first version only, and nothing is built yet. Each requirement's evals are
in [evals.toml](../evals.toml).

Words used below: your **partner** is the one person you share with. A
**released** episode or film is one whose release date has passed, or is
today. A **film series** is an ordered set of films, such as a trilogy.

## CUED-001: You keep your own watchlist

- Priority: must
- Why: Jim, answer 1: "Each person maintains a list". Two people watch
  together and also apart, so one joint list doesn't fit.
- Accept: a signed-in person adds a title to their list and takes it off
  again; the list is the same after signing in on another device; nothing
  anyone else does adds to it, removes from it or reorders it, except a
  suggestion its owner accepts (CUED-011). A film you mark watched, or a
  show whose every released episode you have watched, leaves the list and
  stays in what you watched.

## CUED-002: You can list any movie or show you can name

- Priority: must
- Why: Jim, answer 5: movies and shows now, books later. A list is only
  useful if the title you just heard of is on it in seconds.
- Accept: searching for the name of a movie or a show finds it, and the
  results show each one's year and whether it is a movie or a show, so two
  with the same name can be told apart. When a title source doesn't answer,
  the search says so instead of saying nothing was found. Books are not
  offered.

## CUED-003: You record what you watched, down to the episode

- Priority: must
- Why: Jim, 2026-12-30: "and also record what they have watched", and
  answer 3: by episode. It is what Up next is worked out from.
- Accept: one tap marks a film or an episode watched, one tap marks a whole
  season or show, and any of them can be undone. A season counts as watched
  when all its episodes are. A title never on your watchlist can be marked
  too. Marking a season or show marks only released episodes. Everything
  you watched is listed, newest first.

## CUED-004: Up next is worked out only from what you watched

- Priority: must
- Why: Jim, 2026-12-30: a recommendation "should be deterministic ONLY on
  what they have watched before".
- Accept: the same watched records and the same title facts always give the
  same suggestions in the same order: most recently watched first, then by
  title, then by the title's ID. Your partner's records, either watchlist
  and how popular a title is change nothing. With nothing watched, nothing
  is suggested.

## CUED-005: Up next suggests the rest of a show or film series, and nothing else

- Priority: must
- Why: Jim, 2026-12-30: "if they have watched three seasons of a show, it
  should only recommend seasons 4-5, not other shows or movies. Or if they
  have watched 2 movies in a trilogy", and answer 4: no spin-offs or linked
  shows.
- Accept: with three of a show's five seasons watched, it suggests seasons
  4 and 5 and points at season 4, episode 1; with two films of a trilogy
  watched, it suggests the third. A partly watched show points at its
  earliest unwatched released episode. A finished show, a film in no series
  and a show or series you never started suggest nothing. Specials and
  anything not released yet are left out, and a finished show comes back
  when a new episode is released. A film in two series is suggested once.

## CUED-006: Suggestions stay in Up next until you add them

- Priority: must
- Why: Jim, answer 10: suggestions have their own section, and a film you
  haven't listed never joins your list by itself.
- Accept: suggestions show only in Up next. One not on your watchlist has
  an Add button, and joins the list only when you press it; one already on
  the list says so and has no button.

## CUED-007: Two people become partners through a link one of them sends

- Priority: must
- Why: Jim, answer 8: an invite link you send yourself; Cued sends no email.
- Accept: a signed-in person makes a link, and the signed-in person who
  opens it and accepts becomes their partner. The link works once, for 7
  days, and its maker can cancel it. A used, expired, cancelled or wrong
  link pairs nobody and says it no longer works. Nobody can accept their
  own link. Cued sends no email and never asks for the other person's
  address. Before the link is made, and again before it is accepted, the
  screen says what the other person will see.

## CUED-008: You share with one partner at a time

- Priority: must
- Why: Jim, answer 6: one partner.
- Accept: a person who has a partner can neither make an invite link nor
  accept one, even when two links are accepted at the same moment. Either
  partner can end sharing with one tap and a confirm, without the other's
  agreement. Each then keeps their own list and history, together-only
  marks and waiting suggestions between them are gone, and either can pair
  again.

## CUED-009: Only you and your current partner can see your lists

- Priority: must
- Why: Jim, answer 7: a partner sees your watchlist and what you watched.
  What a person watches is personal, so nobody else may.
- Accept: your partner can open your watchlist and everything you watched,
  and can change neither. Anyone else, signed in or not, is refused by the
  server, whatever address they ask for. When sharing ends, the other
  person's next request is refused. No page has ads or tracking, and the
  title sources receive only the words of a search or the ID of a title,
  never who asked.

## CUED-010: You use your partner's list in one tap

- Priority: must
- Why: Jim, answer 1: "with one click they can add your thing to their
  thing. Then when looking at your list you can see if the other person has
  the same thing in their list."
- Accept: each title on your partner's list has a button that adds it to
  yours in one tap. On your own list, each title your partner also has says
  so, and a filter shows only those. A title you added stays yours when your
  partner removes it or sharing ends.

## CUED-011: You can suggest a title, and your partner accepts or rejects it

- Priority: must
- Why: Jim, answer 1: "we should be able to recommend something on our list
  to the other person. They can then accept or reject it on their list."
- Accept: from a title on your list you suggest it to your partner. It
  joins their list only when they accept, and rejecting it changes nothing
  on their list. You can see whether each suggestion is waiting, accepted or
  rejected. A rejected title can be suggested again later.

## CUED-012: Suggestions from your partner wait for you inside the app

- Priority: should
- Why: Jim, answer 11: inside the app only, a count and a list to accept or
  reject.
- Accept: when suggestions are waiting, the app shows how many on every
  page, and the Partner page lists them. The count goes down as each is
  answered. Cued sends no email, text or phone notification.

## CUED-013: Cued warns you before you watch a together-only title alone

- Priority: must
- Why: Jim, answer 2: keep the "don't watch alone" promise, as a mark with a
  warning.
- Accept: when you mark the film, an episode, a season or the show of a
  together-only title as watched, Cued says it is together-only and waits
  for your answer before recording anything. Canceling records nothing.
  Going ahead records it as usual, and your partner can see that you did.
  Nothing is blocked.

## CUED-014: Either partner sets or lifts a together-only mark

- Priority: must
- Why: Jim, answer 9: either person alone, with one tap, and either can
  lift it.
- Accept: on a title both of you have, one tap by either sets the mark and
  one tap by either lifts it, with no approval from the other. Both see the
  mark in their lists and on the title. A title only one of you has can't be
  marked.

## CUED-015: Anyone with a jimhillr account can use Cued

- Priority: must
- Why: Jim, answer 12.
- Accept: opened signed out, Cued says what it is and has a Sign in button,
  and never sends you to sign in on its own. Any jimhillr account can sign
  in and keep a list with no invitation or approval, and with nobody to
  share with. Cued asks for nothing beyond the account and agreement to its
  current terms.

## CUED-016: Every title says where its facts come from

- Priority: must
- Why: Jim, answer 13: TVmaze for shows and Wikidata for films. TVmaze's
  license asks for credit.
- Accept: a show's page credits TVmaze with a link to that show there, a
  film's page credits Wikidata with a link to that film there, and the
  Account page credits both. Titles already looked up still open when
  either source is down.

## CUED-017: You can take your data out or delete it

- Priority: must
- Why: a record of what a person watched is theirs. Repo-wide rule, Jim,
  2026-12-23: "If it is one click to create an account, it should be one
  click to remove it."
- Accept: one tap downloads everything Cued keeps about you: your list, what
  you watched, your partnership, suggestions and marks. Delete my account is
  one tap and one confirm, ends sharing at once, can be undone for 90 days,
  and then every row about you is erased. The privacy page lists everything
  kept and what a partner sees, and opens signed out.
