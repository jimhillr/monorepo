- Actor: bear_down
- Audit: requirements-reality
- Target: bear_down

# Bear Down: requirements against reality (2026-12-05)

## Since last look

This actor's earlier looks were live-ux walks (2026-11-29 and this
morning's, still in the audit inbox); this is its first
requirements-reality audit. Coverage on the `evals-results` branch is 58%
(7 of 12 met), every must met. BEAR-012 is at-risk and BEAR-010 at-risk
(its metric eval isn't collected yet); BEAR-006, 007 and 009 are unknown.
The picture is better than the badge in one place (BEAR-012, finding 1)
and worse in another (BEAR-002, finding 3).

## Scope

All twelve requirements in [requirements.md](../requirements.md) and every
eval in [evals.toml](../../evals.toml), checked against the code on `main`
(c1c737f), the tests each eval selects, the results and verdicts on the
`evals-results` branch, `evals check` (no bear_down findings), the deploy
log of push-main run
[47493804464](https://github.com/jimhillr/monorepo/actions/runs/47493804464)
(bear_down/cloudflare job), the `feedback-data` branch, and the web app's
features against the requirement list.

## Findings

### 1. BEAR-012 is at-risk because its eval expects pretty-printed JSON

`live-guide-for-another-team` has failed all 16 of its runs since
2026-12-01: "body (28099 bytes) doesn't contain `\"team\": \"KC\"`". The
file is deployed: the job above logs `wrote web/public/teams/KC.json (KC,
season 2026, week 13, 13 games, ...)` and then `Copying asset (10/56):
.../web/public/teams/KC.json` in `dx bundle`. The CLI writes it with
`serde_json::to_string_pretty`, so the likely cause is dx's asset
pipeline minifying JSON (`"team":"KC"`); the `rooting.json` evals pass
because they only look for bare keys. Not confirmed against the live file:
pages.dev is blocked from this sandbox.
Issue: [live-team-guide-eval-expects-pretty-json](../../issues/live-team-guide-eval-expects-pretty-json.md) (priority).

### 2. Production checks never load a real team guide or past week

The `@smoke` tests that run against production after each deploy stub
`/teams/*.json` (`teams.spec.ts`, with the committed sample relabelled)
and `/archive/*` (`archive.spec.ts`). So the only production check of 31
of 32 teams' guides is finding 1's failing string match, and none of the
archive. The `rooting.json` http evals pass on keys alone (`"root_for"`,
`"swing"`, `"why"`, `"tier"`), which a guide with every verdict empty
would also pass.
Issue: [smoke-tests-load-the-real-generated-files](../../issues/smoke-tests-load-the-real-generated-files.md).

### 3. BEAR-002 is met while the page shows the wrong sign

Today's live-ux audit found every swing printed with `+`, so the #1 pick's
playoff number points the wrong way. BEAR-002's evals are the CLI's sort
(`ranks_by_absolute_swing_for_the_goal`) and the key `"swing"` in the live
JSON; no test reads the numbers the page shows.
Issue: [page-shows-the-guides-numbers](../../issues/page-shows-the-guides-numbers.md)
(the bug itself: [playoff-swing-says-which-way](../../issues/playoff-swing-says-which-way.md)).

### 4. BEAR-009 is shipped with no eval

The NFC North tab exists for NFC North teams and tests check when it shows,
but nothing checks its accept line (the games reranked and re-explained
for the four-team goal), so the verdict is "no evals".
Issue: [nfc-north-mode-eval](../../issues/nfc-north-mode-eval.md).

### 5. BEAR-001 evals would pass with a game missing

`every_game_is_explained_from_what_was_measured` checks each game in the
guide, not that every unplayed game of the week is in it once; the
own-game-is-a-pick check lives in tests filed under BEAR-003, BEAR-006
and BEAR-012 (`golden_week_2018_week_17` counts 16 games).
Issue: [bear-001-evals-check-every-game-once](../../issues/bear-001-evals-check-every-game-once.md).

### 6. The celebration banner has no requirement

The post-win banner (`cli/src/banner.rs`, `rooting-json.md`, the user
guide) is shipped and tested, but no requirement covers it.
Issue: [banner-requirement](../../issues/banner-requirement.md).

## Smaller notes

- Votes reach the repo: `feedback-data` has `bear_down/2026-week-12.jsonl`
  (132 events, 2 feedback votes) and `2026-week-13.jsonl` (5 events, no
  votes); the export workflow last succeeded 2026-12-02. `fans-are-voting`
  stays at-risk only because `metric` evals aren't collected
  ([evals/issues/metric-eval-kind](../../../evals/issues/metric-eval-kind.md)).
- BEAR-006 and BEAR-007 can't get a production result as the standard
  stands (they are simulation properties); their ci evals pass.
- The A/B arms and the masthead colour toggle have tests but no
  requirement; they are experiment and appearance features, so not filed.
- Each deploy simulates 100,000 seasons for 32 teams plus 12 archive
  weeks: about 11 minutes of the job (07:25 to 07:36 in the run above).
  Worth watching for GitLab CI minutes if bear_down's deploy moves there.

## Already tracked

- Past weeks need a requirement: [archive-requirement](../../issues/archive-requirement.md).
- BEAR-007's "the page says which" isn't shipped: [show-odds-source](../../issues/show-odds-source.md) (open PR #1141).
- The playoff swing sign: [playoff-swing-says-which-way](../../issues/playoff-swing-says-which-way.md).
- `metric` evals not collected: [evals/issues/metric-eval-kind](../../../evals/issues/metric-eval-kind.md).

## Not checked

- The live site and the live `teams/KC.json`: pages.dev is blocked from
  the audit sandbox, so finding 1's cause is inferred from the deploy log.
- The simulation's numbers (Elo tuning, tiebreak steps) beyond what the
  tests assert; that is a deeper review of `core`.
