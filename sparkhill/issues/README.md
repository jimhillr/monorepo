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
informs when they go on for everyone. The flags and personas they
need are built (2026-12-23).

1. Ready now. Work these one at a time, because each one changes the API Worker.
   The `blue-eel-journeys-*` to-dos are the way in for each actor
   ([decision 0008](../docs/decisions/0008-journeys-by-actor.md); Jim,
   2026-12-20: the flows "need to be seamless"; the one sign-in and
   welcome page, items 3, 4 and 9 and the reload half of 10, are built):
   1. Guardian: rights phase 1, the guardian's first run (Set up your
      family, decision 0008 item 5) and invitations (`/join`, the second
      guardian's) are built; rights phase 3 and schools add their kinds.
   2. Expert: the expert's first run (decision 0008 item 7) is built.
   3. Guardian: rights phase 2, data rights, is built (the **Data**
      page).
   4. Guardian, expert and learner sharing: rights phase 3's API
      and Blue Eel pages and the signed consent form are built, and
      decision 0005's device sharing is retired (2026-12-22), and grant
      holders see the practice their grant keeps (2026-12-22).
      `LEARNER_SHARING` can turn on.
   5. Expert: the [expert feedback](#expert-feedback) build-out, phases
      1 to 4 in order (Jim, 2026-12-22: the Bevy experiment and the other
      experts' to-dos wait for real feedback from the experts).
   6. Guardian: rights phase 4, retention and guardian emails, is built
      (2026-12-22).
   7. Educator: schools, behind the `school_accounts` flag, are built
      (2026-12-23), with practice at school and the class's progress.
      (Educators, programs and the educator's first run landed
      2026-12-22.)
2. Admin, after auth_sdk is ready:
   - [Admin in the app](admin-in-app-2-blue-eel.md): auth_sdk's part is built
     (2026-12-24).
3. Waiting on people or on other projects. No agent can start these yet:
   - Waiting on the domain experts, who join through the app (they ask
     to join, the admin approves under **Experts**); the
     [expert feedback](#expert-feedback) build-out asks them about these:
     the [Bevy practice screen](bevy-practice-screen-experiment.md) on
     their own devices (HUM-Y5EJ),
     [letter shapes](letter-shapes-expert-review.md),
     [r and v in the ideal letters](ideal-letters-r-and-v-pass-as-each-other.md),
     [curves as default](tracing-default-becomes-curves.md),
     [feedback hints](tracing-feedback-says-what-to-fix.md), and the
     design-system look ([default](blue-eel-design-system-default.md),
     [Dioxus 0.7 styles](webapp-dioxus-0-7-for-design-system.md)).
   - Waiting on the retirement date and the DNS move:
     [redirect blue.eel.education](redirect-blue-eel-education.md); waiting on
     the Workers route over blue-eel.jimhillr.com:
     [retire the Pages project](blue-eel-retire-pages-project.md).
   - Waiting on another project: Cedar (`auth_sdk/issues/cedar-3-blue-eel.md`).
4. Cleanup and chores, last:
   [API folder name](blue-eel-api-folder-name.md) and
   [CSP without style attributes](blue-eel-csp-without-style-attributes.md).

## Expert feedback

Jim (2026-12-22), on holding the Bevy experiment: "We leave it until we
get real feedback from our experts. I think starting a build-out on our
feedback platform is likely a need very soon." Blue Eel's experts can
already sign in, review the letters, leave notes on a letter, try the
Practice lab and upload labeled tracings
([experts' guide](../docs/user/experts.md)). What is missing is that
nothing tells an expert what we need from them, and there is nowhere to
say how practice feels. The build-out, in order, one at a time (each
changes the API Worker):

0. Experts join through the app, not a human task (Jim, 2026-12-22:
   "Experts should be able to request access and an admin can grant it
   via our app workflows"). That workflow is built: an expert signs in,
   picks **I'm a reading or handwriting expert** and selects **Ask to
   join**, and the admin approves under **Experts**
   ([experts' guide](../docs/user/experts.md#asking-to-join)). Feedback
   starts once the first experts are approved.
1. Questions for the experts: questions kept in the repo
   ([`docs/expert-questions.toml`](../docs/expert-questions.toml)),
   answered in the app under **Questions**, each tied to the to-do it
   unblocks (SPRK-024; done 2026-12-22).
2. Notes on the practice: a note from any practice page opened from the
   Practice lab, with the modes attached (SPRK-025; done 2026-12-23).
3. **Start here**, one page that walks a new expert through it (SPRK-026;
   done 2026-12-23), then **What's new**: counts of new
   questions, answers and notes (SPRK-030; done 2026-12-23). Beside them,
   the scorecard on **Tracings** counts the uploads (SPRK-031; done
   2026-12-23).
4. Outcomes reach the work: agents read notes, answers and outcomes,
   without names, through the shared agent read API with a 1-hour grant
   the admin approves ([feedback decision 0001](../../feedback/docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md);
   SPRK-032; done 2026-12-23). The words stay stored in Blue Eel. Then
   [the counts reach pane](blue-eel-expert-counts-reach-pane.md), with
   evals for a question or an answer that waits too long.
5. Later, [on the feedback platform](blue-eel-expert-feedback-on-the-platform.md):
   the same pieces move into the shared `feedback` crates as the plan's
   app manager role, so other products can have expert reviewers.

Each phase is $0: tens of rows a week in Blue Eel's own D1 database,
inside its daily write budget, and no new vendor. Nothing about a
learner is ever part of a note or an answer.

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

## Blue Eel native apps

Goal: Blue Eel in the app stores for iPads and Android tablets, then on
Windows, Linux and macOS, from the web app's own code
([decision 0009](../docs/decisions/0009-native-apps.md), phases in the
[roadmap](../docs/roadmap.md#native-apps)). Nothing starts until Jim
approves the decision. Work the to-dos by `order`: 10 comes first, 20 and
30 can then run together, and so can 40 and 50. No agent opens a store
account, pays a fee or submits to a store without Jim; the accounts are
the human tasks `open-apple-developer-account`,
`open-google-play-account` and `open-microsoft-store-account`. The first
release is practice only, with no account and no network request.
