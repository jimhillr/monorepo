- Actor: decisions
- Audit: issue-backlog
- Target: bear_down, sparkhill (Blue Eel) and psy_ents

# Bear Down, Blue Eel and Psy-Ents to-dos, 2026-12-24

Charter: "Reconcile design flaws: decisions that were never built, built
differently, or contradict each other, and a backlog that is true." Rules
read: [issue-management.md](../issue-management.md),
[the decisions README](../decisions/README.md) and
[decision 0055](../decisions/0055-each-product-stands-on-its-own.md).
Three targets instead of one, as the coordinator asked.

## Since last look

This actor's last report is
[2026-11-29, decision-drift of standards](2026-11-29-decisions-decision-drift.md).
It has never run `issue-backlog`, so there is nothing to compare.

## Scope

All 71 to-do files in the three `issues/` folders on `main` at `ccbfa5de`
(21 Bear Down, 32 Blue Eel, 18 Psy-Ents), each read whole and checked
against the code, the later decisions, and the branches of the 23 pull
requests found open that morning. Read live: both sites' `/version.json`,
Bear Down's `/infoz` and Blue Eel's `/api/grants`. After the patch there
are 63: nine files go and one is new.

## Findings

### Removed

| To-do | Why |
| --- | --- |
| psy_ents `outline-each-story` | Done. The series has an outline and a full manuscript for every book (`v3/manuscripts/`, twenty books, final since 2026-12-23) |
| psy_ents `picture-book-page-size` | Decided. Decision 0001 item 4 is 6 to 7 inches square, and every book is built at 6.5 |
| psy_ents `write-first-requirements` | Duplicate of `write-requirements`, which is rewritten around decision 0001 instead of the two early decks |
| psy_ents `deck-title-and-lang`, `trailing-blank-page`, `syllable-counts-in-reading-text`, `opening-verse-off-cadence`, `guide-read-as-slides-steps` | Five fixes to two early decks of two lines each that the series replaced. Folded into [two-early-decks-keep-or-retire](../../../psy_ents/issues/two-early-decks-keep-or-retire.md), which keeps each fix and first asks Jim whether the decks stay |
| sparkhill `webapp-dioxus-0-7-for-design-system` | Same work as [blue-eel-design-system-default](../../../sparkhill/issues/blue-eel-design-system-default.md), which already said to do both together. Its Dioxus upgrade landed on 2026-12-12 |

### Contradicted by a newer decision, rewritten

1. **Bear Down's privacy page would have published the wrong address.**
   [privacy-note-becomes-link](../../../bear_down/issues/privacy-note-becomes-link.md)
   led to a page with `privacy@jimhillr.com` as its contact. Decision 0055
   item 3 gives Bear Down its own, and none may show before a test mail
   passes. The to-do now waits on that.
2. **Bear Down's support requests have nowhere to be answered.**
   [getting-help-reach-us](../../../bear_down/issues/getting-help-reach-us.md)
   waited for support requests to ship. They have, but 0055 items 7 and 8
   put the inbox in the product's own admin area, and Bear Down has none
   until its admin sign-in is built.
3. **Two to-dos disagreed about the game-day workflow.**
   [odds-compute-container-seat](../../../bear_down/issues/odds-compute-container-seat.md)
   said to keep its schedule as the fallback, and
   [retire-gameday-workflow](../../../bear_down/issues/retire-gameday-workflow.md)
   says to delete it after a full Sunday. The newer one wins. The paragraph
   on what to do "if Jim declines" the Container is gone: he approved it on
   2026-12-19.
4. **Expert feedback on the shared platform** now says what 0055 asks:
   libraries each product mounts, with its own data and admin area.
5. **Psy-Ents readers.**
   [decide-how-readers-reach-the-book](../../../psy_ents/issues/decide-how-readers-reach-the-book.md)
   asked how to publish the two decks and never mentioned the twenty
   finished books. It now asks about those.

### No longer blocked, rewritten

- `rust-browser-tests-pilot`: waited for Jim to say start. The pilot has
  since run and stopped
  ([PR 2146](https://github.com/jimhillr/monorepo/pull/2146)), so its to-do
  is gone.
- [blue-eel-drop-chacha20](../../../sparkhill/issues/blue-eel-drop-chacha20.md)
  and
  [blue-eel-sprk-006-says-what-the-app-does](../../../sparkhill/issues/blue-eel-sprk-006-says-what-the-app-does.md):
  waited for PR 1997, which landed on 2026-12-24.
- [runway-bar-adopt](../../../bear_down/issues/runway-bar-adopt.md): the bar
  and its data are built. It also named an old 30-second polling rate; pages
  ask every 15.

### Smaller corrections in the patch

- Three requirement to-dos named IDs held by pull requests that have since
  landed. Only SPRK-032 is still held, by PR 2043.
- `letter-shapes-expert-review` and `tracing-feedback-says-what-to-fix`
  waited to learn who the experts are. Experts now join through the app and
  are asked there.
- `odds-retired-oddsmaker-class` named one old Container application. Two
  are retired, both due on 2026-12-29.
- `port-drawing-tool-to-rust` asked for a CLI that exists; it now lists what
  is left.
- `add-evals` (Psy-Ents) and `blue-eel-export-for-every-adult`
  say what they now depend on or touch.

## Finished or changed in open pull requests

Left alone, so the patch doesn't collide with them. Each pull request
deletes or updates its own file.

| To-do | Pull request |
| --- | --- |
| `live-load-eval-with-a-pass`, `feedback-routes-load-eval`, `live-scores-service` (updated) | 2122 |
| `i18n-pilot-strings-in-fluent` (updated) | 2126 |
| `blue-eel-class-pages-one-read-per-learner` | 2106 |
| `blue-eel-expert-outcomes-reach-the-work` | 2043 |
| `blue-eel-retire-pages-project`, `redirect-blue-eel-education` (updated) | 2090 (draft) |
| `blue-eel-sample-rows-end-with-the-account` | 2097 (draft) |
| `blue-eel-personas-against-the-real-worker` | 2132 |
| `admin-in-app-2-blue-eel` (updated) | 2116 |
| `v4-art-painted-covers`, `v4-art-pilot-book` and `v4-art-tag-other-books` (updated) | 2117 |

`flags-personas-7-bear-down` still plans a management app at
`manage.bear-down.jimhillr.com`, against decisions 0044 and 0055. A branch
waiting on PR 2116 already rewrites it, so it isn't changed here.

Being worked on with no pull request yet: `social-card-image`,
`user-feedback-phase-7-form`, `blue-eel-csp-without-style-attributes` and
`blue-eel-settings-before-load-lose-the-way-back`.

## Smaller notes

- `blue-eel-evals-match-renamed-tests` is still true: `evals check` finds
  the same four evals matching no test, two of them for musts.
- `evals check` also says four of Bear Down's cargo evals match no test
  (`screens::`, `screens::teams::`, `screens::watch::`,
  `screens::past_weeks::`). Those modules exist, so the checker seems not to
  understand a module path. Its warning that `live-guide-has-channels` is
  used twice in `bear_down/evals.toml` is real. Neither is filed: a Bear
  Down requirements audit was running at the same time.
- Five Blue Eel to-dos write or reword requirements. An agent can draft
  them, but Jim approves each one.
- Older audit reports link to the removed files, as they do for every closed
  to-do.

## Already tracked

Nothing new was found that needed a to-do of its own.

## Not checked

- Whether each to-do's effort estimate is right.
- Dependabot, `agt/` and `antigravity/` pull requests: their state can't be
  read from an agent session.
- What the experts have answered so far; it is private to Blue Eel's admin.
