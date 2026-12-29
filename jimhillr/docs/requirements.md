# jimhillr requirements

What the public jimhillr site, <https://www.jimhillr.com>, promises the
people who visit it. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-28 from the [site's README](../www/README.md),
the [user guide](user/README.md), the [risk model](threat.toml), the words
on the site itself and Jim's rules of 2026-12-05 to 2026-12-12. Every
requirement here is checked on the live site after each deploy. "The page"
is the home page. Promises about how the repository itself works, such as
change failure rate, will share this prefix
([to-do](../../evals/issues/process-evals.md)).

## JIMH-001: Every app is on the page, with its true stage

- Priority: must
- Why: The page exists so people can find our apps and know which ones
  they can use today. A wrong stage sends them to something that isn't
  ready, or hides something that is.
- Accept: the page shows one card for each app marked for it
  (`showcase = true`) and no other, with its icon, its name, one line on
  what it does, one on what's next, and the stage its project records
  (Live, Preview, Building, Planned or Paused); an app people can use has
  an **Open** button, and a retired one has no card.

## JIMH-002: Every link on the site works

- Priority: must
- Why: The page is the front door to every app, so a dead link is a
  closed door.
- Accept: every link and picture on the page and on the security page
  answers, every link to a part of the page has that part to go to, and
  each app's link opens a page that names that app.

## JIMH-003: The site doesn't track anyone

- Priority: must
- Why: The site says "No cookies, no trackers and no JavaScript on this
  page", and what we tell people about their privacy has to be true.
- Accept: no page sets a cookie, runs a script or loads anything from
  another site, and the site tells the browser to refuse any script. The
  only cookie is the sign-in one Jim gets at `/preview`.

## JIMH-004: The site never sends people to GitHub or GitLab

- Priority: must
- Why: Jim, 2026-12-05: "Applications should never link to GitHub." The
  site is for the people who use our apps, not for contributors.
- Accept: no page, and none of the text files for agents, names or links
  to github.com, github.io or gitlab.com.

## JIMH-005: Nobody is asked for money before sponsoring works

- Priority: must
- Why: Until the sponsor portal takes real payments, a sponsor button
  would send people to a checkout that can't take their money (Jim,
  2026-12-12: "only I can see them when testing").
- Accept: while sponsoring is in preview, a visitor sees no sponsor button
  and no link to the portal; once it is on for everyone, every sponsor
  link opens its page on the portal.

## JIMH-006: Anyone can report a security problem

- Priority: must
- Why: Someone who finds a hole in one of our apps should find out in a
  minute where to send it, before it hurts the people who use the app.
- Accept: `/security` says where to write, what to send and what happens
  next, and `/.well-known/security.txt` names the same address and that
  page.

## JIMH-007: Search engines and AI agents can read the site

- Priority: should
- Why: People look for apps through search and assistants, so both must
  be able to read what we make.
- Accept: each page in `sitemap.xml` answers and names itself as the
  address to list; `robots.txt` lets search engines in and keeps out the
  crawlers that collect training data; `llms.txt` and `index.md` list
  every app; a page that doesn't exist answers 404 and asks not to be
  listed.

## JIMH-008: jimhillr.com brings people to the site

- Priority: should
- Why: People type the short address (Jim, 2026-12-09: "jimhillr.com
  should permanently redirect to www.jimhillr.com").
- Accept: `https://jimhillr.com` and any path under it answer a permanent
  redirect to the same path on `https://www.jimhillr.com`.

## JIMH-009: The page opens fast, even on a slow phone

- Priority: should
- Why: Many people open it on a phone with a weak signal, and one page of
  cards has no reason to be heavy.
- Accept: the page answers within a second, and everything it loads comes
  to at most 30 files and 300 KB before compression.

## JIMH-010: The site says which version it is and that it is healthy

- Priority: should
- Why: When something looks wrong, whoever looks into it must know which
  version people are seeing (Jim, 2026-11-29).
- Accept: `/version.json` and `/infoz` name the same deployed commit, and
  `/livez`, `/readyz`, `/startupz` and `/healthz` say the site is well.

## JIMH-011: Every page names the copyright for the current year

- Priority: must
- Why: Jim, 2026-12-28: "we should have a copyright mention on every one of
  our sites and products", with "a copyright for the current year".
- Accept: every page's footer says "© [this year] Jim Hill"; the year
  changes at New Year with no deploy, and is never typed by hand.
