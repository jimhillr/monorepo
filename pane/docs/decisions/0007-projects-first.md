# 0007. Pane is read by project: one filter everywhere, domains in the left bar

- Status: Proposed (Jim asked for it; the record needs his approval on the PR)
- Decided by: Jim (everything filterable by project and plane, the landing page a roll-up, domains in the left bar as "one potential solution"), with the details proposed here
- Date: 2026-12-26
- Asked by: Jim
- Builds on: [the roadmap](../roadmap.md) (one dashboard, domain scorecards, fewer pages), [what belongs in pane](../mission.md#what-belongs-in-pane), [planes and kinds](../../../standards/docs/planes.md), [pane 0003](0003-traffic-lights-and-read-only-api.md), [pane 0005](0005-system-map.md)
- Requirement: [PANE-021](../requirements.md#pane-021-every-page-reads-by-project-and-plane)

## Context

Jim, 2026-12-26:

> I would like to rethink the user experience of pane. I would like
> everything focused around projects. Every dashboard, every page, every
> list should be filterable by one or many projects as well as by plane.
> The main landing view should be a roll-up of everything... Ie every
> project is selected and thus it represents total health. [...] One
> potential solution would be to have the left hand navigation be by
> domain with some filters elsewhere. Not sure if that encapsulates
> everything we need, but many it does if we add just a few more domains
> like work or prioritization.

And, a minute later: "Maybe a domain is design? Since we have a bunch of
system design work somewhere."

Pane had grown to sixteen pages in one flat list, in the order they were
built. Each page chose for itself whether it could be narrowed: Work had
its own project menu, Backlog split by half, Money listed every project,
and most pages could not be narrowed at all. Nothing said "show me Bear
Down" or "show me the dev plane" once and kept it. The roadmap already
wanted fewer entries in the nav and scorecards by domain; this is the
shape that gets there.

## Decision

1. **One filter, above every page.** A bar at the top of the page says
   what pane is showing and holds a button per plane (Dev, Shared,
   Product) and a picker of projects, one or many. It is the same bar on
   every page and it stays as Jim moves between them.
2. **Nothing chosen is everything.** With no plane and no project chosen
   pane shows the whole repo: the roll-up. That is how pane opens, and
   **Show everything** goes back to it.
3. **Planes and projects narrow together.** A project is shown when its
   plane is one of the planes chosen (or none is) and it is one of the
   projects chosen (or none is). Choosing a plane drops chosen projects
   outside it, so the two never cancel each other by accident, and the
   picker lists only the planes chosen.
4. **Projects are top-level folders.** `bear_down` is a project;
   `bear_down/web` is part of it and follows it. That is the level
   `docs/project.toml`, the plane, priorities and the backlog already use.
5. **What belongs to no project is "Repo-wide", in the dev plane.** Root
   files and privacy@ mail have no project, nor does a human task or a
   repo health check whose file names none in `project`. They are
   one more entry in the picker, and they are in the dev plane as the
   root plane is ([planes](../../../standards/docs/planes.md), "Where
   the labels live"). So the dev plane shows them and a product does
   not, and Today says so when they are hidden. A health check names a
   project when what it builds, deploys or watches is that project's
   alone (Bear Down live); one that covers several (Main CI/CD, Infra
   apply, Account deletions) stays Repo-wide.
6. **The filter narrows the snapshot, not each page.** The rule is one
   function, `Scope::apply` in `pane_model::scope`: it takes the snapshot
   and returns it with only the projects shown, so every count, sum and
   list a page makes from it is already the scope's. A page needs no
   filter code of its own, a new page is filtered from the day it is
   added, and the rule is tested without a browser.
7. **A page about one thing by its address is never hidden.** A project
   page, a document and a review deck open whatever the filter says, so a
   link from chat or a pull request always works.
8. **A list the filter can't narrow yet says so.** Where the data has no
   project (the vendors' account-wide meters), the page shows everything
   and, when a filter is chosen, a line saying that this is all of them and
   why. A full list is never passed off as the scope's.
   A pull request belongs to every project whose folder it changes: the
   snapshot knows that for merged ones, pane's Worker asks GitHub for the
   rest in one read, and one pane can't place for certain is always shown.
   The System map has its own levels, so the filter picks one instead of
   cutting it down: one project opens the project, one plane or several of
   its projects open the plane, and anything wider opens the three planes.
   What is outside the choice fades and leaves the list below the map. An
   address that names a level (`at=dev/pane`, or `at=all` for the planes)
   still opens that level, and says so when it shows nothing chosen.
   Scale's levels stay priced for the whole suite, because products share
   each vendor's free allowance. With a filter chosen, each level shows the
   shown projects' part of it beside the suite's cost, and says the
   allowance is shared with the rest.
9. **Today is the roll-up.** It keeps what waits on Jim first, and gains
   **Projects**: one row per project shown with its plane, status, a
   light, why, and open TODOs and FIXes, worst first. The light is the
   worst of the signals pane can already work out from the snapshot
   (review, retros, open issues, audit findings, requirements) and the
   project's own health checks, as they are now. With
   everything shown that table is the health of the whole repo; with one
   plane or three projects it is the health of those. A project stays red
   there until one of its requirements is met (Jim, 2026-12-26: "The bare
   minimum for any project is one requirement"), so a new project shows
   red, not grey, until it ships one.
10. **The left bar is by domain.** Each domain is a small heading with its
    pages under it:

    | Domain | Pages | What it answers |
    | --- | --- | --- |
    | (top) | Today | What needs me, and how is everything? |
    | Work | Human issues, Backlog, TODOs and FIXes, Priorities, Add | What is there to do, and in what order? |
    | Review | Approve, Acknowledge, Reviews | What changed, and do I agree? |
    | Health | Health checks | Is what we run and guard working? |
    | Cost | Money, Scale | What does it cost, now and at more users? |
    | Infrastructure | Resources | What exists out there? |
    | Design | System, Plans and decisions | How is it built, and why? |
    | Projects | All projects, Deliverables | One project, top to bottom. |

    Work holds prioritization, as Jim suggested; Design is his second
    suggestion, and gains a page of every plan, decision and retro, which
    until now were only a section of Deliverables.
11. **The choice is kept in the browser.** `localStorage` key
    `pane.scope.v1`, beside the visits and acknowledgements. It is also in
    the address (`?plane=product&project=bear_down`), and every link in
    pane carries it, so a view can be sent as it is. An address with the
    fields wins over the stored choice and does not replace it; a press on
    the bar is a choice of its own, so it is stored and the address follows.
    Pane's own Worker sees the fields when a page loads; nobody else is
    sent them.
12. **Product detail stays in the product.** The filter only chooses which
    of pane's own numbers to show. It adds no product page, check or rule
    to pane ([what belongs in pane](../mission.md#what-belongs-in-pane)).

```mermaid
flowchart LR
  accTitle: How the filter reaches every page
  accDescr: The filter bar sets a scope of planes and projects. One function narrows the whole snapshot to that scope, and every page lists, counts and sums from the result. Pages opened by their address read the whole snapshot, and Today's roll-up reads both.
  bar["Filter bar<br/>planes + projects"] --> scope["Scope"]
  snap["snapshot.json<br/>(whole repo)"] --> apply["Scope::apply"]
  scope --> apply
  apply --> pages["Every page:<br/>lists, counts, sums"]
  snap --> detail["Pages by address:<br/>project, document, deck"]
  snap --> roll["Today's roll-up<br/>(signals per project)"]
  scope --> roll
```

## What comes next

The filter in the address is built (item 11). What is left is an issue file
in [`pane/issues/`](../../issues/):

- [Domain scorecards](../../issues/compute-domain-scorecards.md), already
  on the roadmap: once they exist, each domain heading in the left bar
  gets its light, and Today's roll-up gains a column per domain.

## Options

- **A filter on each page** (as Work had). No shared code, but sixteen
  filters that drift apart, and the choice is lost on the next page.
  Rejected: Jim asked for every page, and the same choice everywhere.
- **Navigation by project** (pick a project, then see its pages). Makes
  one project easy and the roll-up, many projects and planes hard; the
  Project page already is that view. Rejected for the main shape, kept as
  the Projects domain.
- **Navigation by domain with one filter** (this record). Jim's own
  suggestion. The domains are the ones the glossary and the roadmap
  already use, so scorecards per domain land on headings that exist.
- **The filter in the address** (`?plane=product&project=bear_down`).
  Links could carry it, but every route and every link in pane would have
  to pass it along. Deferred at first, since with one user the browser
  remembering it did the job; built the next day beside the stored choice
  (item 11), with one link component and one history wrapper instead of a
  field on every route.

## Cost at scale

Projects now: 44 top-level (`ls */docs/project.toml | wc -l`, 2026-12-26).

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 44 | $0 | None: the filter runs in the browser on the snapshot pane already loads | This PR, then six small to-dos, about one thread each |
| 5x | 220 | $0 | Workers static asset size for `snapshot.json`, as in the roadmap (about 45% of 25 MiB) | The picker needs a search box: one more PR |
| 100x | 4,400 | $0 | The snapshot is past 25 MiB and is split per project (roadmap); the filter then chooses which files to load | One PR to filter before loading instead of after |

Nothing new is deployed or stored: no database, no vendor. One read-only
Worker route asks GitHub what the open pull requests change, only when
something is chosen. The filter copies the snapshot in memory when the choice
changes (2.2 MB today), which a phone does in a few milliseconds.

## Downsides

- **Some lists aren't narrowed yet** (item 8). They say so, but it is one
  more line to read.
- **The roll-up's light misses what Repo-wide checks find.** It counts
  the project's own health checks, but a red check that covers several
  projects (Main CI/CD, Weekly CD) lights none of them, so a project can
  be green on Today while its deploy failed. The summary line says what
  the light is made from.
- **Renamed pages.** Work is now "TODOs and FIXes" and Health is "Health
  checks", so they don't repeat their domain's name. Addresses are
  unchanged.

## Revisit

When domain scorecards land (the roll-up should then use them),
or when the snapshot is split per project.
