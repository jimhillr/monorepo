- Actor: blueeel
- Audit: risk
- Target: sparkhill

# Blue Eel: end-user risk (2026-12-24)

## Since last look

Better on everything the [2026-12-05 audit](2026-12-05-blueeel-risk.md)
found: `blue_eel` tracks its lockfile, the Content Security Policy no
longer needs `unsafe-eval`, and **Forget this learner** exists. The stakes
are higher, though. On December 5 Blue Eel kept nothing off the device.
It now has guardian accounts, schools, sharing with experts, account
deletion, a help desk and sign-in emails, so most of this audit is about
code that did not exist then.

## Scope

Main at `ccbfa5de`; the live site ran `fb55ec3e`, with no Blue Eel code
change between them. Read: the API Worker
(`blue_eel_manage_worker/src`: sign-in checks, guardians, invitations,
grants, sessions, schools, programs, retention, account deletion,
personas, expert notes and tracings), the app's sign-in, session, storage
and forget code, the help desk's support requests
(`feedback/worker/src/support.rs`), the restore steps, the learner
notice, the privacy page, the user guide's privacy parts, decision 0006
and `docs/threat.toml`.

Open pull requests 2043, 2106, 2116, 2127 and 2128 were checked by file
list, and 2106's `schools.rs` and 2043's `threat.toml` by diff. None fixes
a finding below.

Checks run: `cargo audit` on the five sparkhill lockfiles and the account
service's, `npm audit` on both `package-lock.json` files, one ordinary
request each to the live pages and routes, and a throwaway test on SQLite
for finding 1.

## Findings

### 1. One mistyped year locks a guardian out of their learners' data

The year of birth is asked again when a guardian sets up a class, or a
teacher sets up a family. A year that reads as under 18 replaces the
confirmed row with a blocked one (`confirm_adult`,
`blue_eel_manage_worker/src/guardians.rs`). Every guardian action then
answers 403 for good: see, save a copy, pause and delete. Shares already
approved carry on until they expire. Reproduced with a test: a guardian
who then answered 2010 as an educator got 403 on deleting their own
learner, and 403 again on answering 1980.
Fixed in [PR 2161](https://github.com/jimhillr/monorepo/pull/2161), so it has no to-do.

### 2. The 24-month delete doesn't wait for its warning

The learner notice promises an email at 21 months. The sweep deletes at 24
months without checking that one was sent, and guardian emails are
switched off. It also counts only visits to pages that call
`/api/guardian`, while the notice says signing in. From reading, not a
test. The earliest delete is about December 2028.
Issue: [blue-eel-inactive-delete-waits-for-its-warning](../../issues/blue-eel-inactive-delete-waits-for-its-warning.md).

### 3. Deleting a learner leaves their practice on the tablet

A guardian's learner practices under their ID in the browser's storage.
Deleting the learner or the account calls only the server, and **Forget
this learner** is not offered for these learners, so nothing in the app
removes that practice. It holds letters, tries and passes under a random
ID, not a nickname. The user guide says everything about them goes at
once. From reading, not a browser test.
Fixed in [PR 2154](https://github.com/jimhillr/monorepo/pull/2154), so it has no to-do.

### 4. No rule for an account whose owner said they are a child

The account is blocked from adult roles, but its row, its history line
and the jimhillr account with its email stay, and no document says for how
long. The lawyer review's list (HUM-EQXE) doesn't ask either.
Issue: [blue-eel-account-that-answered-as-a-child](../../issues/blue-eel-account-that-answered-as-a-child.md).

### 5. The threat model misses account deletion

`docs/threat.toml` has no entry for the two account deletion routes, and
some lines described the site before the Worker served it (PR 2090 has
since corrected most of them). The routes
themselves looked sound: the callback refuses any host but the account
service's and asks that service to confirm.
Issue: [blue-eel-threat-model-after-help-desk](../../issues/blue-eel-threat-model-after-help-desk.md).

## Smaller notes

- **Dependencies:** no known vulnerability in `blue_eel`, `tracing` or
  either npm lockfile. The Worker, the account service and the website
  have only unmaintained or yanked notices (`chrono`, `paste`,
  `pin-utils`, `pin-project-lite`). `blue_eel_bevy` has three unsoundness
  notices (`anyhow`, `event-listener`, `rustix`).
- **Pausing a learner** stops sessions, as the page says, but an expert can
  still open what was already shared. The page could say so.
- **Teachers have no inactivity end.** The 24-month sweep covers guardians
  only, so an unused teacher account keeps its rows.
- **A help desk question nobody answers never expires.** Closed ones go
  after 12 months, and answered ones close after 30 days.
- **Live checks:** the security headers match `_headers`, signed-out calls
  answer 401, and sharing answers 503 because it is switched off.

## Already tracked

- [blue-eel-requirements-for-guardian-data-rights](../../issues/blue-eel-requirements-for-guardian-data-rights.md)
  asks what the requirement should say about finding 2's missing email.
- [blue-eel-export-for-every-adult](../../issues/blue-eel-export-for-every-adult.md),
  [blue-eel-expert-logs-end](../../issues/blue-eel-expert-logs-end.md),
  `blue-eel-sample-rows-end-with-the-account` (done in PR 2097),
  [blue-eel-csp-without-style-attributes](../../issues/blue-eel-csp-without-style-attributes.md),
  [blue-eel-drop-chacha20](../../issues/blue-eel-drop-chacha20.md) and
  `blue-eel-retire-pages-project` (done in PR 2090).
- Emails kept in grants, requests and appointments: the rule is in open
  pull request 2124.

## Not checked

- The two old `pages.dev` hosts, which this sandbox can't reach.
- The Auth0 tenant's live settings and the sign-in email setup in `infra`.
- The help desk's text scrubber, and the full diffs of the open pull
  requests.
- The legal questions in HUM-EQXE.
