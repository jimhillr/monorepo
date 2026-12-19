# Epic notes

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
