# Epic notes

## Work order: each actor's features before cleanup

Jim (2026-12-20): "I want to get all the functionality for each actor
in before cleanup or chores work." He approved this order the same day.
The to-dos in step 1 and step 2 have `priority: priority`. Everything else
stays `backlog`.

Jim (2026-12-20): "Lets not put a hard block on lawyers but rather put
things behind feature flags that experts can enable." Learner sharing
(rights phase 3) and schools are built and shipped behind per-user flags
that Blue Eel's experts can turn on. The lawyer review
([HUM-EQXE](../../issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md))
informs when they go on for everyone. Those flags need
[flags and personas](flags-personas-4-blue-eel.md), so it is
`priority` too.

1. Ready now. Work these one at a time, because each one changes the API Worker.
   The `blue-eel-journeys-*` to-dos are the way in for each actor
   ([decision 0008](../docs/decisions/0008-journeys-by-actor.md); Jim,
   2026-12-20: the flows "need to be seamless"):
   1. Every grown-up: [one sign-in and the welcome page](blue-eel-journeys-2-one-sign-in.md)
      (it absorbed the expert's one sign-in step).
   2. Guardian: [rights phase 1](blue-eel-rights-1-adults-and-learners.md),
      the invite-code rate limit and the Worker e2e, then the
      [guardian's first run](blue-eel-journeys-3-guardian-first-run.md)
      and [invitations](blue-eel-journeys-4-invitations.md), starting
      with the second guardian's.
   3. Expert: the [expert's first run](blue-eel-journeys-5-expert-first-run.md).
   4. Guardian: [rights phase 2](blue-eel-rights-2-data-rights.md), data
      rights.
   5. Guardian, expert and learner sharing: [rights phase 3](blue-eel-rights-3-grants.md),
      with the [site pass](blue-eel-api-site-pass.md) before
      `LEARNER_SHARING` turns on.
   6. Guardian: [rights phase 4](blue-eel-rights-4-retention.md),
      retention and guardian emails.
   7. Educator: [educators and programs](blue-eel-accounts-educators-and-programs.md),
      with the educator's first run.
   8. Educator: [schools](blue-eel-accounts-schools.md), built behind a
      per-user flag.
2. Can run in parallel with step 1, because they share no files with it:
   - Visitor: the [landing page](blue-eel-journeys-1-landing.md).
   - Learner: [drawn learner pictures](blue-eel-learner-avatars-drawn.md).
   - Expert tools: [aligned letters in the font](aligned-letters-in-the-font.md),
     and the [Bevy practice screen](bevy-practice-screen-experiment.md)
     mode.
3. Admin, after auth_sdk is ready:
   - [Admin in the app](admin-in-app-2-blue-eel.md), after auth_sdk's
     `admin-in-app-1`.
   - [Flags and personas](flags-personas-4-blue-eel.md), after auth_sdk
     phases 1b to 3.
4. Waiting on people or on other projects. No agent can start these yet:
   - Waiting on the domain experts:
     [letter shapes](letter-shapes-expert-review.md),
     [ideal](ideal-letters-scorecard-misses.md) and
     [rigid](rigid-letters-scorecard-misses.md) scorecard misses,
     [curves as default](tracing-default-becomes-curves.md),
     [feedback hints](tracing-feedback-says-what-to-fix.md), and the
     design-system look ([default](blue-eel-design-system-default.md),
     [Dioxus 0.7 styles](webapp-dioxus-0-7-for-design-system.md)).
   - Waiting on the retirement date and the DNS move:
     [redirect blue.eel.education](redirect-blue-eel-education.md).
   - Waiting on another project: the [runway bar](runway-bar-adopt.md)
     (design_system phases 3 and 4),
     [feedback in the app](user-feedback-phase-6-blue-eel.md)
     (user feedback phases 4 and 5), and Cedar (`auth_sdk/issues/cedar-3-blue-eel.md`).
5. Cleanup and chores, last:
   [API folder name](blue-eel-api-folder-name.md),
   [CSP without eval](blue-eel-csp-without-eval.md),
   [experts' lazy bundle](blue-eel-experts-lazy-bundle.md), and the Spark
   Hill website's [requirements](website-requirements.md),
   [evals](website-requirements-and-evals.md) and
   [agent files](website-web-standard-agent-files.md).

## Blue Eel parity

Jim (2026-11-27): Blue Eel, the web app in `../blue_eel`, is top priority:
deploy it and bring it to parity with the live app at
<https://blue.eel.education>. It deploys from `../blue_eel_cloudflare` to
<https://jimhillr-sparkhill-webapp.pages.dev>. The first gaps were found from the
live app's page head and its public `eel3-data` S3 bucket, before cloud
sandboxes could load blue.eel.education. Those four (install icons, each
learner's progress, the live letter shapes, capitals) are done. Since
2026-11-27 the sandbox network allows blue.eel.education, so agents can
open the live app in Playwright to compare. Doing so found two more gaps:
the Pattern and Freeform techniques (phase 5) and the practice menu and
settings panel (phase 6). The techniques (#901), the menu and settings
panel, and moving a learner from Tracing to Pattern to Freeform after
each level are done, as are the live app's wrong-page (404) screen and
the version at the foot of the menu, found by reading its source. The
live app's source is the public repo jimhillr/BlueSteel (Quasar/Vue, in
`frontend/src/client`). The live app has no capitals level, and its
Upload Practice switch sends tracings to S3, which SPRK-006 rules out, so
neither is copied. Never switch Upload Practice on or read the bucket's
`practice/` files: they hold real learners' data. Add any more gaps Jim
lists and work them by `order`. The web app's
`@smoke` Playwright tests run against the deploy after every push to `main`
and feed the `cd` evals in `../evals.toml`. They test our app, not the live
one: run against blue.eel.education on 2026-11-27, 1 of 10 passed (Begin
opens the letter level), because the live app asked for the learner's
name in its settings panel and the app then asked on the home page. The
app now has the same settings panel, Student, Sequence and Technique,
though the live app's Sequence is a code for a few hard-coded learners'
lists, where ours takes the letters and words themselves.

## Tracing accuracy

Jim (2026-12-05): Blue Eel should "do a lot better at ensure the shape is
exactly right and then measuring that a learner drew it correctly", with
the comparison mode switchable "via a feature flag in the app so our
domain experts can test the difference". The findings, design and phases
are in
[docs/plans/2026-12-tracing-accuracy.md](../docs/plans/2026-12-tracing-accuracy.md).
Work the issues by `order`; 10, 20 and 30 don't depend on each other.
The last, a Bevy build of the practice screen behind a mode, is an
experiment Jim asked for the same day, with an end and a decision record.
Judge each change by the scorecard that issue 10 adds. Tracings never
leave the device (SPRK-006), and the live app's uploaded practice files
are never read. Phases that reword SPRK-002 or SPRK-003 need Jim's
approval.

## Blue Eel learner rights

Goal: guardians own learner profiles, approve every expert and educator
grant, and see, export and delete everything, as
[decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md)
says. The phases and their order are in the
[plan](../docs/plans/2026-12-guardian-learner-expert-rights.md). Every
phase ships off. The lawyer review
([HUM-EQXE](../../issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md))
is pending, not blocking (Jim, 2026-12-14: "We can deploy without
lawyer review"): guardian sign-up is on at level 0 in the United
States, but anything that keeps or shares a learner's practice (levels 1
and 2) still needs the consent methods the review names, because COPPA
requires verifiable parental consent for them. Run the phases one at a
time: they all touch the management Worker.
