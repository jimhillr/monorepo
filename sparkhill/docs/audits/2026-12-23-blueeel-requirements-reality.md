# Blue Eel requirements against reality, 2026-12-23

- Actor: blueeel
- Audit: requirements-reality
- Target: sparkhill

## Since last look

This actor's last landed requirements-reality run (2026-11-29) looked at
the old top-level `blueeel` stub, since retired (PR 1841). The last one on
sparkhill was the requirements actor's
([2026-11-29](2026-11-29-requirements-requirements-reality.md)); all eight
of its findings were worked.

This report ran twice on 2026-12-23. The first pass (~04:45 UTC, main at
7f34bbc) found eight things. 26 commits then touched sparkhill, so a second
pass (~20:00 UTC, main at 7381987) checked each finding again, audited
what was new and replaces the first.

- **Better:** the experts' new pages (SPRK-024, 025, 026, 030) landed with
  requirements and evals, the API Worker got load evals, and sign-in has
  production evals. The first pass's note on a taken ID is settled: the
  to-do is done and used SPRK-024.
- **Same:** the other seven findings all still hold.
- **Worse:** the first visit grew from 815 KB to 1,120 KB, and schools and
  practice at school landed with no requirement.

## Scope

- [requirements.md](../requirements.md): SPRK-001 to SPRK-018, SPRK-024 to
  SPRK-026 and SPRK-030 in full; SPRK-019 to SPRK-023 (the website) only
  through `evals check`.
- [evals.toml](../../evals.toml): every eval through `evals check` built
  from main; the ones added since the first pass read in full.
- The app's routes, every e2e spec's `@req` and `@eval` tags, the headers,
  the API Worker's switches, flags and migrations, and `docs/privacy/`.
- Production (the site and the API, deploy 7458587): what the home page
  downloads, its headers, `/version.json`, and the API's answers to a
  caller with no sign-in.
- Open work on sparkhill: the branches of PRs 1997, 2015 and 2037 and the
  runway bar's, for requirements, evals and to-dos they already change.

## Findings

1. **SPRK-013 fails in production, by more than this morning: a first
   visit downloads 1,120 KB, the budget is 600 KB** (fix, priority). The
   wasm split that kept it at 815 KB was turned off to fix sign-in (PR
   2000). Splitting again is already a to-do, but 815 KB was over too. The
   same file is 829 KB at brotli's highest level, against 1,095 KB as
   served. The eval fails after every deploy but only warns.
   Fixed by PR 2059, which splits the app into parts that load when
   opened ([parts.rs](../../blue_eel/src/parts.rs)): 571 KB.
2. **Four evals match no test, all for musts** (fix, priority): one for
   SPRK-005 and three for SPRK-015 (EVL-003). The tests were renamed or
   left with the management app, and EVL-003 only warns. Two more evals'
   descriptions name the wrong first page for an expert.
   Fixed on 2026-12-25: every Blue Eel eval matches a test again
   ([evals.toml](../../evals.toml)).
3. **SPRK-006, a must, doesn't say what the app does** (fix, priority). It
   says there is no sign-in and that nothing leaves the device unless a
   guardian shares. Grown-ups sign in, their accounts keep nicknames, and
   practice at school (its flag is off by default) sends each try's letter
   and result on the school's consent. Learners practicing on their own
   are still kept to the promise.
   Closed 2026-12-27 by the new wording of SPRK-006 in
   [requirements.md](../requirements.md).
4. **Schools and practice at school have no requirement** (todo,
   priority; new). Children are added on a school's consent, with promises
   about deletion, drawings and claiming, and the two evals sit under
   SPRK-008, a could about practice links. `school_accounts` is off by
   default, so there is time to write it first.
   Closed 2026-12-26 by SPRK-034 in [requirements.md](../requirements.md).
5. **Guardian accounts and learners' data rights are live with no
   requirement** (todo, priority). `GUARDIAN_SIGN_UP` is on. Their tests
   exist with no `@req`. PR 2015 covers deleting an account (SPRK-029);
   the rest is open.
   Closed 2026-12-26 by SPRK-033 in [requirements.md](../requirements.md).
6. **Sign-in, programs, learner sessions, flags and personas ride on
   other requirements** (todo). Sign-in's evals are filed under sharing
   (SPRK-017), though sign-in was broken from 2026-12-22 until PR 2000.
   Closed 2026-12-30 by SPRK-036 (sign-in), SPRK-037 (learner sessions) and
   SPRK-038 (flags and personas) in [requirements.md](../requirements.md).
   Programs are still open:
   [blue-eel-requirements-for-educators-and-sessions.md](../../issues/blue-eel-requirements-for-educators-and-sessions.md)
7. **Five requirements describe retired screens or names** (todo):
   SPRK-007, SPRK-010, SPRK-015, SPRK-016 and SPRK-017.
   Closed 2026-12-30: reworded in [requirements.md](../requirements.md).
8. **SPRK-017's own production eval checks a retired route** (todo).
   Nothing after a deploy checks that `/api/grants` stays shut while
   sharing is off (live: 503).
   Closed 2026-12-26 by the `sharing-stays-shut-live` eval in
   [evals.toml](../../evals.toml).

## Smaller notes

- `/api/whats-new` (PR 2019) has no load eval. The open to-do for the
  experts' routes now names it, with no new issue.
- Two migrations are numbered 0022 (`class_practice` and `personas`). Both
  are applied by file name, so nothing is broken; the next one should take
  a free number.
- `home-page-live` checks `apple-mobile-web-app-title`, which every route
  answers with; `visitor-journey` covers the landing page in cd, so it is
  only weak, not empty.
- The version at the foot of the menu has read `v0.1.0` since parity work;
  SPRK-014 is met, but the number can't say which Blue Eel a teacher saw.
- Checked live and right: the security headers, a 404 for a wrong
  address, `sitemap.xml` and `llms.txt`, no script errors on the first
  visit, both `/version.json` files at the same commit, and 401 "sign in
  first" from the API's account, expert, school, program and guardian
  routes.

## Already tracked

- Splitting the experts' pages out of the first download: done with
  finding 1.
- In open pull requests: help and support (SPRK-011, PR 1997); deleting an
  account, including the expert's "last opened" rows that main leaves
  behind (SPRK-029, PR 2015); the uploaded tracings scorecard (SPRK-031,
  PR 2037).
- EVL-006 flags header-only `http` evals though a header is content:
  [evl-006-counts-header-checks.md](../../../evals/issues/evl-006-counts-header-checks.md).
- Making `curves` the default check and the hint words (SPRK-012):
  [tracing-default-becomes-curves.md](../../issues/tracing-default-becomes-curves.md),
  [tracing-feedback-says-what-to-fix.md](../../issues/tracing-feedback-says-what-to-fix.md).

## Not checked

- Tests were read, not run, apart from `evals check`. Eval verdicts and CI
  run logs couldn't be read: the sandbox had no GitHub access.
- The slow-phone evals (`first-paint-in-time`, `tracing-answered-in-time`,
  `live-feedback-keeps-up`) against the live site, and the judge evals.
- Signed-in pages (guardian, educator, expert, admin): read in code and
  tests only, since the sandbox can't sign in.
- The branch of the thread giving agents the experts' feedback (SPRK-032)
  wasn't found on the relay, so its changes weren't compared.
- The website's requirements, last checked 2026-12-22, and the old live
  app at blue.eel.education.
