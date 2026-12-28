# Decisions

Each file records one decision: the context, what was decided, and what
follows from it. Records are numbered and never rewritten. A later record can
supersede an earlier one.

The initial set was agreed with Jim on 2026-11-25 while planning the project.

| # | Decision | Status |
| --- | --- | --- |
| [0001](0001-static-site-rebuilt-weekly.md) | Static site, simulated at build time, rebuilt weekly | Partly superseded by 0009 |
| [0002](0002-optimize-super-bowl-odds.md) | Rank every game by its swing on Bears Super Bowl odds | Accepted |
| [0003](0003-own-monte-carlo-simulator.md) | Our own Monte Carlo season simulator in Rust | Accepted |
| [0004](0004-elo-win-probabilities.md) | Elo ratings for single-game win probabilities | Accepted |
| [0005](0005-tiebreakers.md) | Main NFL tiebreaker steps, coin flip for the rest | Accepted |
| [0006](0006-nflverse-data.md) | Schedule and results from nflverse `games.csv` | Accepted |
| [0007](0007-nfc-north-divisional-mode.md) | Opt-in NFC North divisional-round mode | Superseded by 0025 |
| [0008](0008-v1-scope.md) | v1 covers the rest of the 2026 regular season | Accepted |
| [0009](0009-cloudflare-pages-nightly-cd.md) | Cloudflare Pages through the repo's deploy, rebuilt nightly | Accepted |
| [0010](0010-custom-domain.md) | Custom domain for the site | Superseded by repo decision 0031 |
| [0011](0011-any-team.md) | Any team's guide, picked on the same site | Accepted |
| [0012](0012-team-colors.md) | Each team's own colors, as variants of the Bears theme | Accepted |
| [0013](0013-uncertain-team-strength.md) | Team strength is uncertain inside a simulated season | Accepted |
| [0014](0014-team-rallying-cries.md) | Each team's own rallying cry as the page title | Accepted |
| [0015](0015-live-data-apart-from-the-simulation.md) | Live data apart from the simulation | Proposed |
| [0016](0016-track-record-in-bear-downs-own-database.md) | The track record lives in Bear Down's own database | Proposed |
| [0017](0017-second-opinions-on-each-pick.md) | A pick is firm only when second opinions agree | Proposed |
| [0018](0018-what-a-fan-needs-beyond-the-guide.md) | What a fan needs beyond the guide, and where it comes from | Proposed |
| [0019](0019-odds-computed-on-events-served-by-the-api.md) | Odds are computed when their inputs change, kept in D1 and served by the API | Proposed |
| [0020](0020-ratings-learn-from-the-betting-lines.md) | Ratings learn from this week's and next week's betting lines | Proposed |
| [0021](0021-one-menu-and-a-place-for-everything.md) | One menu, and a place for everything | Proposed |
| [0023](0023-count-visitors-without-tracking.md) | Count visitors and visits on our own server, without tracking | Proposed |
| [0024](0024-rules-first-then-ratings-then-odds.md) | Rules first, then ratings, then odds | Proposed |
| [0025](0025-a-scenario-for-every-magic-number.md) | A scenario for every magic number, and the Super Bowl as their sum | Proposed |
| [0026](0026-clinching-answers-carry-proofs.md) | Every clinching answer carries a proof that a small checker verifies | Proposed |
| [0027](0027-a-pick-is-proven-from-stated-axioms.md) | A pick is proven from stated axioms, or there is no pick | Proposed |
| [0028](0028-only-what-can-be-checked.md) | The app shows only what can be checked | Proposed |
| [0029](0029-the-admin-page-is-its-own-bundle.md) | The admin's page is a bundle of its own, and a flag reaches fans at build time | Proposed |
| [0030](0030-picks-have-versions-and-a-score.md) | The picks have versions, scored by how many games they prove | Proposed |
