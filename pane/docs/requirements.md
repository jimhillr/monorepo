# Pane requirements

What pane promises Jim: one place to review the work going on in the
monorepo. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-11-26 from the Goal, The site and Phases
sections of the [review dashboard plan](plans/2026-11-review-dashboard.md)
and the existing tests. Pane has no deep review yet. PANE-001 to PANE-006
cover what is built (phases 0 and 1), PANE-008 the Reviews page (phase 2)
and PANE-010 the Money page (phase 7); PANE-007 and PANE-009 are the plan's
later phases and have no evals until they are built.

## PANE-001: Today shows what needs Jim

- Priority: must
- Why: Jim opens pane to learn within a minute what is waiting on him.
- Accept: the home page lists the open human issues oldest first, each with
  its age and a link to its file on GitHub, and marks what is new since
  his last visit; it still works when the browser blocks localStorage.

## PANE-002: Pane shows the repo as it is on main

- Priority: must
- Why: A dashboard that is out of date or misses a project misleads Jim.
- Accept: every deploy builds a fresh snapshot of main before the site is
  bundled; it covers every project in `config_roots`, every `issues/` file
  and every human issue, plan, decision and retro; the footer shows the
  snapshot's commit and how old it is.

## PANE-003: All open work can be found and filtered

- Priority: should
- Why: Jim needs to see the backlog across every project without opening an
  editor.
- Accept: the Work page lists every issue file and `TODO`/`FIX` comment,
  user hazards first, then fixes, then by priority, and filters by project, kind, priority
  and tag; each item links to its line on GitHub at the snapshot's commit.

## PANE-004: Every deliverable is a click away

- Priority: should
- Why: Pane is where Jim finds what the agents shipped.
- Accept: the Deliverables page lists live sites, releases with their
  download links, plans, decisions and retros, newest first; a document
  opens rendered in the page, also from a direct link.

## PANE-005: Each project has one page with everything about it

- Priority: should
- Why: Reviewing a project should not mean visiting five places.
- Accept: a project page, opened from the list or by its path, shows what
  the project is, its sub-projects, documents, deliverables and its open
  work, fixes first, including its sub-projects' work.

## PANE-006: Pane is easy and safe to use on a phone

- Priority: should
- Why: Jim often reviews from his phone.
- Accept: below 720 px the layout is one column under the nav; the nav
  opens every page; an unknown path shows a not-found page with a way
  home; Markdown from the repo is shown as text, never run, and links to
  `javascript:` URLs are blocked.

## PANE-007: Every project and system has a traffic light

- Priority: should
- Why: Jim wants the health of the whole repo at a glance, with the
  evidence on a click.
- Accept: the Health page shows a red, amber or green light per project and
  shared system for each signal (build, deploy, UAT, review, standards,
  requirements), and a click shows the evidence behind the colour.

## PANE-008: Executive reviews are read in pane

- Priority: should
- Why: Review decks are how Jim hears about each project in depth.
- Accept: the Reviews page shows the rotation, each deck as slides in the
  page, its PDF download, its scorecard and a link to its pull request.

## PANE-009: Jim can add a TODO and close a human issue from pane

- Priority: should
- Why: Acting on what he reads should not need an editor or a terminal.
- Accept: the Add page and the Human issues actions open a pull request
  that adds the issue file, or deletes the human issue's file, and pane
  shows the link to it.

## PANE-010: Each project's revenue and cost is shown by month

- Priority: could
- Why: Jim wants to know whether each project pays for itself.
- Accept: a project shows its revenue and its costs per month and whether
  it covers them.

## PANE-011: Jim can approve the waiting pull requests in a row

- Priority: must
- Why: Jim approves many agent PRs a day, and finding and opening each one
  took 5 or 6 clicks
  ([decision 0014](../../standards/docs/decisions/0014-faster-pr-approvals.md)).
- Accept: the Approve page lists every open pull request out of draft whose
  checks passed and that still needs a review, clear ones first, with its
  summary (at most 75 words), its attention badges (red for `needs-human`
  or `credential-change`, orange for `security` or `cost`) and a link
  straight to its review form on GitHub. Stacked pull requests show as one
  stack. It reads GitHub without a token and says so when GitHub refuses.

## PANE-012: Jim reviews every merged pull request after the fact

- Priority: must
- Why: Jim, 2026-11-27: "auto approve plus pane acknowledgements of every
  pr". Low-impact PRs merge without his approval, so he still reads each one
  after it lands
  ([decision 0014](../../standards/docs/decisions/0014-faster-pr-approvals.md)).
  Second pass, 2026-12-05: "We should update pane to show all of the
  PRs that are auto-approved so that I can review them as a second pass. I
  don't want to stop merges but still need a process to review them."
- Accept: the Acknowledge page lists every pull request merged since he
  started, newest first, with its summary and attention badges, until he
  acknowledges it (one at a time or all shown), and remembers that across
  reloads; "Flag for follow-up" opens GitHub's editor with a `fix` issue
  file for that PR in its project's `issues/`. The
  page opens on the merged PRs no person approved (every `Approved-by:`
  trailer the gate wrote on `main` is a machine: the reviewer, an agent or
  a bot), each with who approved it and the rule its review names, and
  Today counts the ones left with a link to them. Pane only reads, so it
  never holds up a merge.

## PANE-013: Project money adds up to the totals

- Priority: must
- Why: Jim, 2026-11-27: "All of our cost software should follow GAP
  accounting so that everything is double counted on the ledger and also
  we should have attribution in such a way that if you sum up all service
  costs/revenue it equals total revenue/costs"
  ([decision 0016](../../standards/docs/decisions/0016-holding-and-handling-money.md)).
- Accept: for every month, the projects' revenue, direct cost and shared
  cost add up exactly, to the cent, to the month's totals worked out
  straight from the cost files; shared costs are split by the stated rule
  (share of merged PRs, with repo-wide PRs and months with no PRs charged
  to `standards`), so nothing is left unattributed; each project's net is
  its revenue less its costs.

## PANE-014: Pane's repo health shows a traffic light for every README check

- Priority: should
- Why: Jim, 2026-11-28: "The badges on the readme have somewhat different
  information than pane. A top level pane summary should have the same
  information as those badges and allow a drill down." Jim, 2026-12-22:
  "we don't really need to use badges, we just want a nice dashboard with
  'traffic-lights' saying if our stuff is healthy."
- Accept: Today opens with a Repo health summary that lists every check
  in the README's Repo health tables, grouped into the same domains, each
  with a green, amber, red or grey light and a word (Healthy, Look soon,
  Failing, No report, Unknown); a check whose report is late for its
  schedule, or that nothing reports, is red with the word No report, and
  the API marks it `missing_data` (Jim, 2026-12-23: "no data is just as
  bad as bad data"); both are read from `standards/repo-health.toml`, so a
  check added to one is in the other. A domain shows its worst light and
  opens the Health page, which shows each check's light, why it has it,
  a link to the run behind it, when it runs, what it checks, what red
  means and the pane page with the detail behind it. When the lights
  can't be read, every check shows Unknown and the page says why
  ([pane decision 0003](decisions/0003-traffic-lights-and-read-only-api.md)).

## PANE-015: Agents read pane through a read-only API

- Priority: should
- Why: Jim, 2026-12-22: "I suppose we could also build a read-only API for
  your to interact with for pane. So stuff you need, we build an api for
  pane."
- Accept: pane serves `GET /api/v1`, which lists its read-only routes, and
  `GET /api/v1/checks[/<id>]`, the same lights the web app shows, as JSON,
  behind the same Cloudflare Access sign-in as every pane page. Every
  `/api/v1` route answers only `GET` and `HEAD`, changes nothing, and
  reads the forge at most once per workflow every five minutes
  ([pane decision 0003](decisions/0003-traffic-lights-and-read-only-api.md)).

## PANE-016: Each product's users and cost at scale are shown

- Priority: should
- Why: Jim, 2026-12-23: "It has become increasingly important that pane
  makes our cost strategy visible. We had some todos to evaluate costs for
  every service at different user loads. We need a page in pane that shows
  each product's user traffic, cost, and estimate cost at different user
  levels."
- Accept: the Scale page lists every product in `preview` or `live` with
  its measured monthly users (or says they are not measured yet), what it
  cost this month (its own plus its share of shared costs, the Money
  page's numbers) and what it would cost a month at each level in
  `cost/pricing/scales.toml`, from its traffic profile or the default one,
  which it marks. Each level's products add up, to the cent, to the
  level's total, and the page says what gives first at each level: a hard
  limit passed (such as Auth0's free monthly users) or the metric closest
  to what its plan includes
  ([pane decision 0004](decisions/0004-scale-page.md), cost decision 0004).

## PANE-017: The daily cost checks show on the Money page

- Priority: should
- Why: Jim, 2026-12-09: "for each vendor we are either in free tier
  without a credit card attached or we have billing automation that tracks
  what we pay and go red if we are over budget", and 2026-12-14: "I don't
  want this kind of thing running in agents or in forges."
- Accept: the Money page lists every free-tier allowance the job engine
  read (used, red at, limit, status) and every vendor billing check, says
  when each was read, and says so when a report is missing, unreadable or
  over two days old. A row the job couldn't read says Not checked, never
  Within budget. The same reports are at `GET /api/v1/jobs/<job>`.

## PANE-018: The system design can be explored and flagged

- Priority: should
- Why: Jim, 2026-12-23: "Can we build an interactive diagrams interface
  into pane?", to review our system design, and "I'd love filters for each
  concern maybe by domain. How data flows, privacy , risk, etc..."
- Accept: the System page opens on the three planes and zooms into a
  project and then its parts. Every Worker, site, database and bucket the
  repo declares is on it, with the arrows its bindings make and those its
  project wrote down. A switch shows today's design or the target one,
  with each difference named and linked to its to-do, and no box moves.
  Filters show data flow, privacy, risk, health and cost, and say "Not
  written down" where a fact is missing. Tapping a part or an arrow shows
  what it is and why, and flagging it makes a to-do. It works on a phone,
  by keyboard and as a list
  ([pane decision 0005](decisions/0005-system-map.md)).

## PANE-019: A check can be started from pane

- Priority: should
- Why: Jim, 2026-12-24: "I think a feature to start the runs from within
  pane would be awesome. As we move these checks off of github, we could
  probably have pane send a request to start them on our cloudflare
  runner no?"
- Accept: each report and light pane shows from our own jobs has a **Run
  now** button that starts the job on our own runner, says it is running,
  and then shows the new report, or says why it didn't run. Only a signed-in
  person can start one, only checks that change nothing can be started, and
  each has a limit on how often. A check still on GitHub links to the page
  where a person can start it
  ([pane decision 0006](decisions/0006-start-checks-from-pane.md)).

## PANE-020: Today says which product needs its admin

- Priority: should
- Why: Jim, 2026-12-24: "Consider what my user experience could be such
  that pane also surfaces just enough information to let me know something
  needs action in a product admin portal."
- Accept: Today lists each product with something waiting for its admin,
  how many of what and the oldest due day, red once it has passed, with a
  link to that product's Inbox. Pane gets counts and dates only: an answer
  holding a name, an address or any other text is dropped whole. A product
  that couldn't be asked is listed and says so, never shown as having
  nothing waiting
  ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
  item 8).

## PANE-021: Every page reads by project and plane

- Priority: should
- Why: Jim, 2026-12-26: "I would like everything focused around projects.
  Every dashboard, every page, every list should be filterable by one or
  many projects as well as by plane. The main landing view should be a
  roll-up of everything... Ie every project is selected and thus it
  represents total health."
- Accept: a bar above every page chooses planes and one or many projects,
  and the choice stays from page to page and after a reload. Every address and
  link in pane carries the choice, and opening one with it wins over the
  choice kept in the browser without replacing it. Every list,
  count and sum then covers only the projects shown; a list that can't be
  narrowed yet says it shows everything and why. With nothing chosen pane
  shows the whole repo, and Today has a row per project with its plane, a
  light and why, worst first. A project, a document or a deck opened by
  its address is never hidden. The left bar groups the pages by domain. It
  works on a phone
  ([pane decision 0007](decisions/0007-projects-first.md)).
