# 0005. A System page: an interactive map of how our systems fit together

- Status: Proposed (Jim answered the design questions on 2026-12-23; the record needs his approval on the PR)
- Decided by: Jim (points 1 to 7), with the details under each point proposed here
- Date: 2026-12-23
- Asked by: Jim
- Builds on: [System diagrams](../../../standards/docs/system-diagrams.md) (Jim, 2026-12-17), the Resources page (Jim, 2026-12-07), [planes and kinds](../../../standards/docs/planes.md)
- Requirement: [PANE-018](../requirements.md#pane-018-the-system-design-can-be-explored-and-flagged)

## Context

Jim, 2026-12-23:

> Can we build an interactive diagrams interface into pane? In any to be
> able to review our system design within lane. Grill me with questions on
> how it should be designed.

[System diagrams](../../../standards/docs/system-diagrams.md) holds two
hand-drawn maps of the dev plane, as implemented and as designed, and a
template for products. When this was written they named 8 of the 25 Workers
that have a `wrangler.toml`, and no product had a map of its own. Each map
is far past the 15 boxes a reader can follow (DIA-202), and nothing fails
when a map is wrong.

Pane already reads every `wrangler.toml`, every `infra` stack and
`standards/resources.toml` for its Resources page, so it knows most of the
boxes. It doesn't know what calls what, or why.

## Decision

A **System** page at `/system`. Each point is Jim's answer to one question.

1. **Boxes are generated; a small file per project adds the rest.**
   The snapshot makes a box for each Worker, Pages site, database, bucket,
   queue, Durable Object and Container the repo declares, and an arrow for
   each binding between them. What a deploy file can't say goes in
   `<project>/docs/system.toml`: calls over HTTP, outside vendors, who uses
   it, one line on why each part exists, and the target design. CI fails
   when the two disagree (see [The check](#the-check)).
2. **Explore, and flag a box or an arrow.** Tapping a part opens its
   details: what it is for, its vendor, what it calls and what calls it,
   and links to its folder, decisions and open to-dos. **Flag this** takes
   a note and makes a to-do. There is no second sign-off: a design change
   already reaches Jim as a pull request.
3. **The dev plane and Bear Down get their files first.** Every other
   project shows its generated boxes from day one, marked "Arrows not
   written yet", and gets its file in a small PR of its own.
4. **One map with a Today / Target switch.** Boxes keep their places when
   it flips. Target marks each part **New**, **Changing** or **Going
   away**, in words as well as style (DIA-204), and links the to-do that
   gets it there.
5. **Zoom by plane, then project, then its parts.** The page opens on the
   three planes. A part carries its vendor as a label, and a vendor filter
   answers "what does an outage at Cloudflare hit?".
6. **A filter for each concern.** Jim: "I like all of these. I'd love
   filters for each concern maybe by domain. How data flows, privacy ,
   risk, etc..." See [Filters](#filters).
7. **Phone first.** One level at a time, about 15 boxes at most, and
   details in a sheet from the bottom. A computer shows the map and the
   details side by side.

### How it is built

The repo's files become one static file at build time, and the page only
draws it.

```mermaid
flowchart LR
  accTitle: How the System page gets its data
  accDescr: The snapshot reads deploy files, each project's system file and its risk files, works out the layout and writes one static file that pane's web app draws. A flag goes back into the repo as a to-do.
  deploy["Deploy files"]
  system["docs/system.toml files"]
  risk["Risk and cost files"]
  snapshot["pane_snapshot"]
  map["system-map.json"]
  page["System page"]
  todo["To-do in the repo"]
  deploy --> snapshot
  system --> snapshot
  risk --> snapshot
  snapshot -->|"boxes, arrows, places"| map
  map --> page
  page -->|"Flag this"| todo
```

- **The layout is worked out in Rust, at build time**, by a pure function in
  `pane_model`: parts in layers from caller to called, in a stable order,
  over Today and Target together so nothing jumps when the switch flips.
  The page draws it as SVG from Dioxus. No Mermaid or other diagram script
  is loaded (DIA-303).
- **Its own file.** `system-map.json` is loaded when the page opens, so
  `snapshot.json` and every other page stay the size they are.
- **A link to every view.** The address holds the level, the switch, the
  filter and the open part, so a view can be sent to someone or to an agent.
- **A list says the same as the picture.** Each level also has its parts and
  calls as a list, for screen readers, keyboards and anyone who prefers it.

### The file

A shortened example for Bear Down. A part is named by its live name, or by
an `id` for something we don't deploy.

```toml
# What the deploy files can't say about Bear Down's design
# (pane decision 0005). Boxes and bindings are generated.

[[part]]
name = "jhr-sv-p1-q190wfq5"
label = "Live Worker"
why = "The only thing that calls the score vendor, so its key stays in one place."
decisions = ["bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md"]
surface = "live"   # its entry among the project's risk files

[[outside]]
id = "balldontlie"
label = "BALLDONTLIE"
vendor = "BALLDONTLIE"

[[call]]
from = "jhr-sv-p1-q190wfq5"
to = "balldontlie"
how = "HTTPS, API key"
carries = "NFL scores"
data = "public"    # public, internal, personal or secret

[[call]]
from = "jimhillr-bear-down"
to = "jhr-sv-p1-q190wfq5"
how = "HTTPS, site pass"
carries = "Feedback a fan sends"
data = "personal"
target = "new"     # new, changing or leaving; leave it out for Today
todo = "bear_down/issues/user-feedback-phase-7-form.md"
```

### The check

`chores system-map check` runs in the audit and fails when:

| ID | It fails when |
| --- | --- |
| SYS-001 | A file names a part that no deploy file declares and that isn't an `[[outside]]` entry |
| SYS-002 | A project that has a file leaves out the `why` of a part it deploys |
| SYS-003 | A Today call goes from the shared or product plane into the dev plane (planes.md, rule 4) |
| SYS-004 | A part or call marked with a `target` has no `todo`, or its to-do is gone |
| SYS-005 | A linked decision, or a `surface`, doesn't exist |

A deleted to-do means the work landed, so SYS-004 makes that same PR
move the part from Target to Today. The check can't see a call that
nobody wrote down: reviewers still ask for it, as DIA-206 does today.

### Filters

One filter is on at a time, so labels never pile up on a phone; the
vendor filter combines with any of them. A filter keeps the map in place,
fades what it doesn't concern and adds words to what it does. Build order:

| Order | Filter | Domain | Shows | Read from |
| --- | --- | --- | --- | --- |
| 1 | Data flow | data | What each arrow carries, and which way | `carries` in `system.toml` |
| 2 | Privacy | risk | Where personal data is kept or sent | `data` in `system.toml`, `docs/privacy.toml` |
| 3 | Risk | risk | What is public, what needs sign-in, and each part's open risks | The project's risk files |
| 4 | Health | reliability | Each project's light | The Health page's lights |
| 5 | Cost | cost | Each project's cost this month | The Money page's numbers |

A filter that has no facts for a part says "Not written down", never
"None": a missing privacy note must not read as safe. Another domain adds
a filter by naming the file it reads.

### Flags

Pane can't write to the repo yet. So, like the Priorities page, **Flag
this** first builds the finished to-do (the part, the view's link and
Jim's note) for him to copy into the project chat, where an agent opens
the PR. Once the
[`/api/edits` route](../../issues/api-edits-route-pane-worker-inserts.md)
exists, the same button files it directly.

### What happens to today's maps

The two dev-plane maps stay until the dev plane's files are in, then
[System diagrams](../../../standards/docs/system-diagrams.md) keeps its
rules and its product template and links here instead. Its rule 3 becomes:
a PR that changes a system changes its `system.toml`. Diagrams inside
decisions and plans stay Mermaid, since they explain one document.

## Options

| Question | Chosen | Not chosen, and why |
| --- | --- | --- |
| Where the map comes from | Generated, plus a file per project | Hand-drawn maps made clickable: they go stale as they do now. Generated only: misses most calls, the reasons and the target |
| What a review does | Explore and flag | Sign-off on changes: repeats the pull request and adds a queue. Explore only: a problem found stays in Jim's head |
| What comes first | Dev plane and Bear Down | One plane only tests one shape. Everything at once shows nothing for weeks |
| Today against target | A switch | Side by side: cramped on a phone. Today only: hides the gap a review is for |
| Grouping | Plane, project, parts | Vendor, then location: splits one product over several boxes. One canvas: unreadable past about 15 boxes |
| Screen | Phone first | Computer first: the phone would get no picture |
| How it is drawn | Our own layout and SVG in Rust | Mermaid or a JavaScript graph library: large script, no control over places between Today and Target |

## Cost at scale

The map is a static file served with pane, with no new Worker, route,
storage or vendor. Sizes are estimates at 5 KB a project.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 41 | $0 | Workers static asset size: about 0.2 MB of the 25 MiB per-file limit (1%) | About 8 PRs for the page, check and filters, then one small PR per project |
| 5x | 205 | $0 | Same, about 1 MB (4%) | One small file per new project |
| 100x | 4,100 | $0 | Same, about 20 MB (82%): split into a file per project before then | One PR for the split, then the same |

## Downsides

- **Written calls can be missed.** Bindings are certain; an HTTP call is on
  the map only if someone wrote it down. The page says which arrows are
  generated and which are written.
- **One more file per project to keep.** It replaces a shared page that
  every PR would edit, and the check catches the drift it can see.
- **Our own layout is simple.** It suits 15 boxes a level. A level that
  outgrows it should be split, not laid out better.
- **One filter at a time** can't show, say, privacy and cost together. If
  Jim misses that, combining them is a later to-do.
- **Copying a flag into chat** is a step too many until `/api/edits` lands.
