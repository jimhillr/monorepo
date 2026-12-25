- Actor: blueeel
- Audit: user-docs
- Target: sparkhill

# Blue Eel: the user guides against the app

The blueeel actor's charter is to keep Blue Eel, the top-priority product,
working for children and parents on every device, analytics-free. This
audit read sparkhill's four user guides ([README](../user/README.md),
[Using Blue Eel](../user/blue-eel.md), [the experts' pages](../user/experts.md)
and [the website](../user/website.md)) against the code on `main`
(`ccbfa5d`, 2026-12-24) and the live site.

## Since last look

Better where it was wrong, behind where the app moved. The three findings
of the [last run](2026-12-05-blueeel-user-docs.md) are done. The guide has
since grown to cover accounts, sessions, schools, sharing and the experts'
pages, and most of its steps are right. What is wrong now is mostly text
left over from three moves: settings from a panel to a page, sharing from
the device to a guardian's account, and the experts' choices to the
Practice lab.

## Scope

- Steps, button names and messages in the four guides, compared by reading
  `blue_eel/src` and `blue_eel_manage_worker/src`.
- The live site (build `fb55ec3`) in Chrome, not signed in: the home page,
  Practice settings, Help, Privacy, What an account adds, the invitation
  page, letter practice up to **Start**, the 404 page, Where the money goes
  and Learners shared with me, on a phone and a desktop width, and the
  Spark Hill website on both.
- Forgetting a learner and opening Help with the connection cut, live.
- Skipped, because open PRs change them: "Who reads what you write", "Agent
  access" and the left bar list in the experts' guide (PR 2043), and "If
  signing in doesn't finish" (PR 2128).

## Findings

1. **A learner session leaves its letters on the tablet.** `begin` in
   `pages/start_session.rs` saves the session's Sequence and Technique as
   the device's own settings, and `finish` in
   `components/learner_session.rs` doesn't put the old ones back. After a
   session on "b, d", the next person practicing without an account gets
   only b and d, and the Sequence a parent had saved is lost. Found by
   reading the code. Fixed in
   [PR 2140](https://github.com/jimhillr/monorepo/pull/2140), so it has no to-do.
2. **The guide says Forget stops sharing. It doesn't.** The guide promises
   that sharing stops first and that nothing is forgotten offline. On the
   live app, "Forget Sam" worked with the connection cut and made no call
   to the server. A parent relying on it to end a share would be wrong.
   Sharing is off for most people today, so nobody is known to be at risk.
   Issue:
   [blue-eel-guide-forget-a-learner](../../issues/blue-eel-guide-forget-a-learner.md).
3. **Pause and Delete don't stop a session on another tablet.** The guide
   and decision 0006 say they stop it at once. The Worker refuses the
   session's next call, but the tablet's clock only looks at the end time,
   so it stays locked to that learner until then. Found by reading the
   code. Issue:
   [blue-eel-pause-and-delete-reach-the-tablet](../../issues/blue-eel-pause-and-delete-reach-the-tablet.md).
4. **A deleted learner's practice stays on the tablet.** Progress kept
   under the learner's ID and their last session choices have no way off
   the device short of clearing the site data. No nickname is in them.
   Fixed in
   [PR 2154](https://github.com/jimhillr/monorepo/pull/2154), so it has no to-do.
5. **Accepting on /join can open the wrong page.** A teacher who accepts a
   share lands on the experts' page, which asks them to join. An expert who
   accepts a guardian invitation keeps the Expert left bar, because the
   role is saved as `guardian` and compared with `Guardian`. Issue:
   [blue-eel-accepting-lands-on-the-right-role](../../issues/blue-eel-accepting-lands-on-the-right-role.md).
6. **Practice settings is described as the old panel.** Escape and a press
   outside do nothing on the live page, the picture shows a box that moved
   to the Practice lab, there is no Menu button on a desktop, and a
   guardian's left bar has no Practice settings. Issue:
   [blue-eel-guide-practice-settings-page](../../issues/blue-eel-guide-practice-settings-page.md).
7. **The sharing steps miss the teacher.** Their shares are on My class,
   programs must be ticked before they can set one, a learner has at most 5
   shares, and a setup link can't be saved for a guardian's learner. Issue:
   [blue-eel-guide-sharing-for-teachers](../../issues/blue-eel-guide-sharing-for-teachers.md).
8. **The experts' guide describes a list that is gone.** Codes such as
   `9f86-d081`, **Show drawings** and **Hide this learner** aren't in the
   app. It also says there is one level and then names a second, Tester.
   Issue:
   [blue-eel-experts-guide-after-device-sharing](../../issues/blue-eel-experts-guide-after-device-sharing.md).
9. **The first pages forget that grown-ups have accounts.** The README says
   there is no account and nothing leaves the device, and the roles section
   leaves out Educator. Issue:
   [blue-eel-guide-names-every-role](../../issues/blue-eel-guide-names-every-role.md).

## Smaller notes

- The website guide is right: sections and their order, the links hidden on
  a phone, Contact Us, the footer links and the 404. Only its last tip is
  thin: the 404 page also has its own **Go to the home page** link.
- `/money` (Where the money goes) is live, but only the runway bar, which is
  off for everyone, links to it, and the guide doesn't mention it.
- The expert agreement says "you see a code, never a name", while a shared
  learner shows by nickname. Its wording is a draft waiting for the lawyer
  (HUM-EQXE), so correct it with that review.
- `docs/requirements.md` uses the British spelling of "practiced" in SPRK-008, SPRK-009 and
  SPRK-025; the repo writes US English. Jim approves requirement changes.
- PR 2043 changes the admin's left bar list in the experts' guide. That list
  should also name **Support** and **People's feedback**.

## Already tracked

- What leaves the device, in the requirement the README's sentence follows:
  [blue-eel-sprk-006-says-what-the-app-does](../../issues/blue-eel-sprk-006-says-what-the-app-does.md).
- Pictures in the in-app help:
  [user-feedback-help-pictures](../../../issues/user-feedback-help-pictures.md).
- What an account with an unconfirmed email sees:
  [blue-eel-first-sign-in-limited](../../issues/blue-eel-first-sign-in-limited.md).

## Not checked

- Anything signed in, live: guardian, teacher, expert and admin pages were
  checked only by reading the code. Findings 1, 3, 4 and 5 need a test on
  the pretend device to prove them.
- Letter practice past **Start** on the live site, and any real tablet or
  stylus.
- Whether the emails arrive: they are off (`GUARDIAN_MAIL`), as the guide
  says.
- The text inside the downloaded data copy, and the experts' Contact sheets
  page beyond its name.
- No tests or builds of Blue Eel were run.
