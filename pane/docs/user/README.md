# Pane user guide

## Who it's for

Pane is for Jim, its one user: one place to see what in the repo needs him,
review merged work, and check each project's deliverables, open work and
money. It only reads the repo (and GitHub's public API), so anything it
shows comes from a file you can open on GitHub, and nothing you do in pane
changes the repo.

## Getting started

1. Open <https://jimhillr-pane.jim-hill-r.workers.dev> and sign in through
   Cloudflare Access with your own account. No one else is let in.
2. You land on **Today**: the counts across the top, the human tasks waiting
   on you (oldest first), a row for every project with its light, and what
   is new since your last visit.
3. The left nav (along the top on a phone) opens every other page, grouped
   by domain: Work, Review, Health, Cost, Infrastructure, Design and
   Projects. The
   footer says which commit the data comes from and how old it is: pane is
   rebuilt each time `main` deploys.

## How to look at one project, a few, or a plane

The bar at the top of every page says what pane is showing. It starts on
**All projects**: the whole repo.

- Press **Dev**, **Shared** or **Product** to show only that plane. Press
  more than one to show both; press one again to take it off.
- Open **Projects** and tick one or many. The list holds the planes you
  chose, or all three. On a phone it slides up from the bottom of the
  screen: press **Done**, or tap above it, to close it.
- **Show everything** goes back to the whole repo.
- To send someone what you see, copy the address: it holds your choice, and
  so does every link in pane. You can also write one, such as
  `https://pane.jimhillr.com/backlog?plane=product&project=bear_down`; give
  `plane` or `project` more than once to show several. A link you open shows
  its own choice and leaves yours for next time, unless you then press
  something in the bar.

Every page then lists, counts and adds up only what you chose, and the
choice stays as you move between pages and when you come back. On
**Today**, the **Projects** table has a row for each project shown: its
plane, a light (the worst of its review, retros, open issues, audit
findings, requirements and its own health checks), why, and its open TODOs and FIXes, worst
first. With everything shown, that table is the health of the whole repo.

Six things to know:

- **Repo-wide** is in the list too, in the dev plane. Privacy@ mail, and
  health checks and human tasks about the whole repo, belong to no project,
  so they show with Repo-wide or the dev plane. Today says so when they are
  hidden. Every other human task or health check shows with its project:
  Blue Eel's store accounts with `sparkhill`, the Stripe keys with
  `sponsor`, the **Bear Down live** light with `bear_down`.
- A pull request on **Approve** or **Acknowledge** shows with every project
  it changes, and with Repo-wide when it changes files outside any project.
  If pane can't tell what one changes, it shows it.
- **System** opens on what you chose and fades the rest
  ([how](#how-to-explore-how-our-systems-fit-together)).
- **Scale** shows the chosen projects' part of the whole suite's estimate,
  because every product shares each vendor's free allowance.
- The vendors' meters on Money can't be narrowed yet. They show everything
  and say so.
- A project page, a document or a review deck you open from a link always
  shows, whatever is chosen.

## How to see what needs you

- **Today** lists the human tasks waiting on you and everything new since
  your last visit (human tasks, deliverables, TODOs and FIXes). Pane
  remembers what it showed you in this browser only.
- **Products**, on Today, lists each product with something waiting for its
  admin: how many privacy requests, support requests or access requests, and
  the oldest due day, red once it has passed. **Open Blue Eel admin** opens
  that product's Inbox, where you read and answer them. Pane only ever
  gets the numbers, never who asked or what they wrote. A product pane
  couldn't ask is listed and says so. Blue Eel is the only one so far.
- **Approve** lists the pull requests whose checks passed and that wait on
  your review, clear ones first, as our merge gate sees them. It reads GitHub
  every few minutes, so a new one can take a moment to show. **Approve on GitHub** opens the pull
  request's review form: Review changes, Approve, Submit. A
  `human-review` badge means a red attention tag or a cost change, which
  lands only once a person approves it.
- **Human issues** lists every task only a person can do, with its
  project, its age, what it unblocks and its runbook on GitHub.
  **privacy@ requests**, here and on Today, are the open mails to
  privacy@jimhillr.com, each due 30 days after it came. Answer from your
  own mail to the address shown, then press **Mark answered** (kept two
  years) or **Spam** (erased now).
  **Settings to check** are the ones made by hand in a vendor's dashboard
  that are due another look, which Today counts in one line. Open one,
  compare the page it names with what it must be, and reply in the project
  chat with its name and "ok", or what is wrong. It goes away once an agent
  records your answer and pane is deployed.

## How to review merged work

**Acknowledge** opens on the merged pull requests no person approved, each
with the rule that approved it. Read each one and press **Acknowledge**, or
**Flag for follow-up** to open GitHub's editor with a fix issue for it. The
switch at the top shows every pull request merged since your first visit
instead. Acknowledgements are kept in this browser only.

## How to see how much work is outstanding

**Backlog** (also the "open issues" tile on Today) counts every open issue
file, one table for product work and one for other work, a row per project
with its status, the issues an agent can pick now, priority issues (user hazards
included), fixes,
issues held with `agent-ignore` and the oldest date. The line at the top
turns the pickable issues into weeks of all Claude usage at about 60
threads a week. That is a floor: it counts one thread per issue and only
work already written as issue files. Each project name opens its issues
folder.

## How to change priorities

**Priorities** shows `genai/priorities.toml`: how the week's Claude usage
splits between product work and other work, and each project's setting.
Set a project to focus and drag its slider to give it a percentage, or set
it to active, low or hold; add an until day for a short-term change and a
note saying why. Each half shows its total against its cap (focus projects
plus spikes), and each focus row its weeks to finish at that percentage.
A half over its cap can't be saved. When you are done, **Copy the
request** and paste it in the project chat: an agent opens the pull
request with the new file, and it lands once you approve it. **Undo all**
starts over.

## How to see what resources exist

**Resources** (also the "live resources" tile on Today) lists everything
the repo says should exist, grouped by vendor: each Worker, Pages project,
D1 database, KV namespace, R2 bucket, Durable Object, Cron Trigger and
release from the `wrangler.toml` and `mise.toml` files, every resource the
`infra` stacks define (Access applications, Auth0 clients, GitHub
settings), and the kept and retired entries in `standards/resources.toml`.
A resource more than one project uses is marked shared. The Live column
comes from the weekly resource sweep: live and wanted, an orphan nobody
declares, or declared but not found. Anything where the live account and
the repo disagree is listed first, under Drift. Until a build has the
sweep's report, every resource says "Not checked". Each name opens the
file that declares it.

## How to explore how our systems fit together

**System** is a map of everything the repo deploys. It opens on the three
planes. Tap a plane to see its projects, then a project to see its
Workers, sites, databases and buckets. The line at the top takes you back
up. An arrow points from what calls to what it calls, and a dashed box
belongs to another project.

- **Tap a part** to see what it is for, who runs it, what it calls and what
  calls it, with links to its files, decisions and open to-dos.
- **Tap an arrow** to see what it carries and where that was read from. The
  list under the map has the same boxes and arrows as links.
- **Flag this**, at the end of a part's or an arrow's details, takes a note
  and makes a to-do of it. **Copy the to-do** and paste it in the project
  chat: an agent opens the pull request.
- **Vendor** answers "what does an outage at Cloudflare hit?": it fades
  what isn't concerned and says so in the list.
- **The bar at the top** picks where the map opens: one project opens that
  project, one plane that plane. With several projects chosen, the others
  fade and leave the list. A project that deploys nothing isn't on the map,
  and the page says so.
- The address holds what you are looking at, so you can send any view as a
  link. A link to a level opens it whatever is chosen in the bar.

Boxes and their bindings come from the deploy files, so they are always
there. Calls over HTTP and outside vendors are only there once somebody
writes them in the project's `docs/system.toml`
([the format](../../../standards/docs/system-diagrams.md#the-system-file)).
Until then the project says "Arrows not written yet", and a fact nobody
wrote says "Not written down".

## How to look into a project

- **Projects** lists every project, priority ones first; open one for its
  status, live site, latest plan, decision, retro and review, its open work
  and its money.
- **TODOs and FIXes** lists every TODO and FIX, filterable by project, kind, priority
  (user hazard, priority, backlog, then polish) and tag, each linking to its line on GitHub.
  User hazards, where someone using a live product can be harmed today, are
  listed first with the date they were filed.
- **Money** shows this month's revenue, cost and net for each project, the
  last 12 months as a chart, and each vendor's budget. Every number links to
  the line it comes from. Below that, **Free tiers** lists how much of each
  vendor allowance the account uses, and **Vendor billing** whether each
  vendor stays free or within its budget. Both are read once a day, and the
  page says when; "Not checked" means the job couldn't read that row.
  **Run now** runs a check again straight away, for example after fixing
  what it found; it takes up to a minute.
- **Scale** shows each product in preview or live with its users a month
  (not measured yet), what it cost this month and what it would cost a
  month at 1,000, 5,000, 25,000 and 100,000 users, then what gives first at
  each level and the traffic one user is assumed to make. A product marked
  "default profile" hasn't declared its own traffic yet, so its estimate is
  a typical app's. With projects chosen, each level shows their part beside
  the whole suite's cost.
- **Deliverables** and **Reviews** list the live sites, downloads, review
  decks, plans, decisions and retros. A deck opens as slides in the page.

- **Health checks** lists every check that guards the repo or one of its
  projects, the same ones as the README's Repo health tables, each with its
  project (or Repo-wide), a traffic light and a word:
  Healthy (green), Look soon (amber: it passed, but longer ago than its
  schedule allows), Failing (red) or Unknown (grey: no run yet, or pane
  couldn't read the forge). Each says why and links to the run behind it.
  Today shows the same lights by domain at the top.
  **Run now** starts a check again without waiting for its schedule, then
  updates its light. A few take several minutes, and you can leave the page.
  A check that still runs on GitHub has **Run on GitHub** instead: it opens
  the check there, where you press **Run workflow**, and says what the run
  does.
  **Pane reads GitHub**, under Infrastructure, turns red when pane itself
  can't read GitHub, which Approve and Acknowledge need, and says why.
  **Account deletions**, under Data, turns red when an account somebody
  deleted or kept has waited more than a day, and names the product or
  Auth0 it waits on, never the person
  ([what to do](../../../auth_sdk/account_worker/README.md#when-something-is-stuck)).
  A product's **live** light, also under Data, asks the product itself each
  time pane loads. Each product keeps its own checks; when one is red, the
  light says what is wrong and what to do, in the product's own words.
  **Automated evals**, under Quality, is green when every check a machine
  runs before a release passes, and red when one fails, which it names. Green
  doesn't mean everything is checked: the words say how many of the things we
  must do have no check yet, and how many are proven in production. It can be
  6 hours behind a change.
  **Human evals** is yellow while a production check that only a person can
  do is waiting, and names it. Each one is a task on the Human issues page.
  Red means a person looked and said it isn't right.
  **Live checks**, under Quality, is about those daily checks: yellow names a
  check that failed, and red (No report) means they have had no good run for
  2 days.
  **Google search audit**, under Quality, says when somebody last read
  Google's reports on our sites: yellow from 60 days, red (No report) from
  90 ([what to do](../../../standards/docs/runbooks/google-search-audit.md)).

**Add** is a placeholder for a later phase of the
[review dashboard plan](../plans/2026-11-review-dashboard.md).

## How to read pane from a script or an agent

Pane has a read-only API behind the same sign-in: `GET /api/v1` lists its
routes, and `GET /api/v1/checks` returns every light as JSON
([decision 0003](../decisions/0003-traffic-lights-and-read-only-api.md)).
`GET /api/v1/jobs/free-tier-usage` and `GET /api/v1/jobs/billing-check`
return the two daily cost reports, and `GET /api/v1/scale` the Scale page's
numbers. Nothing in `/api/v1` changes anything.

## How to switch between light and dark

Press **Dark** (or **Light**) beside "Pane" at the top of the nav. Pane
follows your device until you press it, and remembers your choice in this
browser. Bigger text and higher contrast follow your device's contrast
setting.

## Privacy

Pane has no analytics and sets no cookies of its own (Cloudflare Access
sets the sign-in cookie). It keeps five things in this browser's
`localStorage`: what you have seen (`pane.visits.v1`),
what you have acknowledged (`pane.acks.v1`), the planes and projects you
chose to show (`pane.scope.v1`), the last list of open pull requests
(`pane.pulls.v1`) and light or dark
(`ds-theme`). Clearing the site's data in your browser removes all five.
None of it leaves the browser, except that the planes and projects shown are
also in the address: pane's own server sees them when a page loads, and so
does anyone you send the link to.
The Approve and Acknowledge pages ask pane's own server for pull requests,
and it asks GitHub, so GitHub never sees your browser.

## Getting help

- **"Couldn't load the repo snapshot."** The deploy didn't include
  `/data/snapshot.json`, or the sign-in expired. Reload; if it stays, check
  the latest deploy run of `main`.
- **"Couldn't load the pull requests."** on Approve or Acknowledge: the line
  under it says whether GitHub or pane refused, and why. pane has already
  tried twice. Approve shows the last list that loaded in this browser, with
  its age. Press **Try again**; if it says something isn't set, pane needs a
  fix, not a wait.
- **New since your last visit or acknowledgements are gone.** They live in
  one browser; another browser or a cleared site starts fresh.
- Anything else: ask in the Monorepo project in Claude, or add a fix issue
  file in [pane/issues/](../../issues/).
