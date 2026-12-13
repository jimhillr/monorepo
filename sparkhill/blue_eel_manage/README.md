# sparkhill/blue_eel_manage

Blue Eel's management app: where the domain experts review Blue Eel's
letters at each lettering version, leave feedback on them and set up
learners' devices, and later upload labeled tracings
([plan](../docs/plans/2026-12-blue-eel-management-app.md),
[sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md)).
A Dioxus 0.7 web app in the design system with Blue Eel's own theme,
served with its Worker, [`../blue_eel_manage_worker`](../blue_eel_manage_worker/README.md),
at <https://manage.blue-eel.jimhillr.com>. The
experts' guide is [docs/user/management-app.md](../docs/user/management-app.md).

## Pages

| Page | What it shows |
| --- | --- |
| Letters | The chosen version's 52 letters, each with its count of open notes; one letter drawn stroke by stroke (order, direction, start dots, numbers, end arrows) beside the same letter in the other versions, with its notes and the form for a new one; every version's date and what changed |
| Feedback | Every note on every letter, newest first, filtered by version and where it stands (open, taken up, done in a version), with replies; the admin moves notes ([`src/feedback.rs`](src/feedback.rs)) |
| Contact sheets | A whole version on one sheet, the same SVG the repo keeps in `../docs/letters*.svg`, to review or print |
| Learner setup | A choice for each mode Blue Eel declares, and the setup link and QR code that set them on a learner's tablet ([decision 0004](../docs/decisions/0004-learner-setup-links.md)); the link is made and drawn in the browser, so nothing about a learner is sent |
| My learners | Not shown yet: appears only once guardian sign-up is switched on ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md)). The learner notice and the neutral adult question, then a parent or guardian's learners (nickname and picture), their paired devices with Unpair, a one-time pairing code drawn as a QR code of a Blue Eel pairing link, and invite or join as a second guardian ([`src/guardians/`](src/guardians/)). The tab shows only when the Worker answers `GET /api/guardian`, which it refuses with a 503 while `GUARDIAN_SIGN_UP` is off |

Every version can be shown as it is or aligned to the guide lines. The
letters come from [`sparkhill_tracing`](../tracing/README.md), bundled
when the app is built, so the app draws exactly what Blue Eel draws.

## Sign-in and who may use it

1. The page signs the adult in with Auth0 (`auth_sdk`, the app's own
   single-page application `blue-eel-manage`, `CLIENT_ID` in
   `src/main.rs`) for the `blue-eel-manage` API, with a second factor.
2. It asks the Worker `GET /api/me`. The Worker checks the token, then
   Blue Eel's schema ([`../authz/schema.zed`](../authz/schema.zed)): only
   someone with `tune` (the admin and the domain experts) sees the
   pages; `appoint` marks the admin.
3. Anyone else signed in sees the shared "no access" page from
   [`auth_sdk_access_ui`](../../auth_sdk/access_ui/README.md) with its
   **Request access** button, which calls `/api/access/request`. The
   Worker records the request with the email from the token's verified
   email claim (`auth_sdk_token_check::EMAIL_CLAIM`); a sign-in without
   one records nothing, and the page says to ask the admin directly.
4. The admin (`appoint`) also gets the **Experts** tab: the shared People
   and access page on `/api/access`, where they approve requests, change
   levels and remove experts. The tab and a `WaitingNotice` on the other
   pages count the people asking, from `waiting` in `/api/me`.

The page shows only what the server answered; the Worker is what keeps
everyone else out. The admin comes from the sealed grant
([`../authz/grants/admin/`](../authz/grants/admin/)), the experts from
the Experts page. The access token stays in memory only, in
`access::Token`, whose `Debug` never shows it.

## Development

```bash
mise run ci        # fmt, clippy, build, cargo test
mise run dev       # dx serve on http://localhost:8080
mise run release   # dx bundle into dist/, which the Worker serves
```

`design/theme.css` is a copy of Blue Eel's generated theme
(`../blue_eel/design/theme.css`), because Dioxus's `asset!` only reads
files inside this crate; a test fails when they differ.
