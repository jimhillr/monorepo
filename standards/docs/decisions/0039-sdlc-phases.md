# 0039. One set of SDLC phases for every project, recorded in its own project.toml and entered through phase gates

- Status: Proposed
- Decided by: Jim (on merging the pull request that adds this record)
- Date: 2026-12-08
- Asked by: Jim ("I noticed on the www marketing site we put phases in
  each app. I think we need to formalize our SDLC phases, gates to change
  phase, and how things get promoted out of jimhillr into their own
  domain.")
- Standard: [product-lifecycle.md](../product-lifecycle.md)
- Builds on: [0022](0022-project-metadata-and-product-docs.md)
  (`docs/project.toml`), [0029](0029-product-promotion-path.md) (the
  promotion gates and review deck, unchanged)
- Supersedes: the "Stages" section of decision 0029 (`incubating`,
  `candidate`, `promoted`)

## Context

The repo had two lists of how far along a project is, and neither had
gates until the very end:

- Decision 0029 defined three lifecycle stages (`incubating`,
  `candidate`, `promoted`) to be recorded as `stage` in
  `docs/project.toml`. Nothing recorded them, so every project was
  `incubating`, and only the last move (to a domain of its own) had gates.
- The public site ([jimhillr/www](../../../jimhillr/www/README.md)) and
  Jim's home page ([me](../../../me/README.md)) each read a second list:
  `stage = "live" | "preview" | "building" | "planned" | "paused"` in every
  product's `docs/public.toml`. An agent picked the word by hand; nothing
  said what earned "Live".
- A few dev-plane projects wrote their plan's phase (`phase-0`, `phase-1`)
  into `status`, a field decision 0022 reserved for `active` or `on-hold`.

So "Live" on the site promised people something no rule backed, which
cuts against "user trust, privacy and safety come first".

## Decision

1. **One `phase` field per project.** Every project records exactly one
   phase as `phase` in its own `docs/project.toml`: `planned`,
   `building`, `preview`, `live`, `promoted`, `on-hold` or `retired`. It is the one
   source of truth: the site and the home page derive their badges from
   it (`on-hold` shows as Paused, promoted shows as Live, retired is
   not listed), and `docs/public.toml` no longer has a `stage`.
2. **Phase gates.** Each move forward needs every gate of the phase it
   enters (PH-1xx to PH-4xx in
   [product-lifecycle.md](../product-lifecycle.md#phase-gates)), with the
   evidence listed in the PR that changes `phase`. Gates point at the
   standards that already own each domain; this decision adds no new
   check of its own beyond them.
3. **Who approves.** `planned` and `building` move by ordinary review.
   Entering `preview` (first real users), `live`, `promoted`, `on-hold`
   or `retired` is Jim's call (`needs-human`), as is a move back. A new product-plane
   project needs Jim's yes.
4. **Promotion is unchanged.** `live` to `promoted` is decision 0029's 14
   promotion gates and review deck. `candidate` is dropped as a stage: a
   product with an open promotion review is still `live`. `incubating`
   stays as the word for every phase before `promoted`.
5. **`on-hold` is a phase, not a status** (Jim, 2026-12-08: "We need an
   on-hold or no longer under support phase. So not retired but not being
   worked on and not live."). It can be entered from any phase but
   `retired`; it means no agent works on it and nobody is promised
   support, while people can still export their data and security is
   never left open (PH-501 to PH-504). It replaces decision 0022's
   `status = "on-hold"`, so `status` leaves `docs/project.toml`. Plane
   and kind sit beside the phase: only `product` projects can be promoted; gates
   marked *service* apply only to `kind = "service"`.
6. **Moving back.** A missed gate becomes a `FIX` issue; 30 days missed
   in `preview` or `live` means a PR moving the project back, which Jim
   approves. `promoted` keeps decision 0029's 90-day deck.
7. **Starting point.** The ten showcased products get the phase their
   site badge showed on 2026-12-08 (luggage goes `on-hold`), and
   starcraft, already on hold, gets `on-hold`. Checking each against its
   gates, recording a phase in the
   other projects and a `chores` check for the field are issue files.

```mermaid
flowchart LR
    planned -->|PH-2xx| building
    building -->|PH-3xx, Jim| preview
    preview -->|PH-4xx, Jim| live
    live -->|G1 to G14 and deck, Jim| promoted
    planned & building & preview & live & promoted -->|Jim| onhold["on-hold"]
    onhold -->|Jim, through the gates| building
    planned & building & preview & live & promoted & onhold -->|sunset, Jim| retired
```

## Options considered

| Option | Upside | Downside |
| --- | --- | --- |
| A `status` beside the phase for on hold (decision 0022 as written) | No new phase | Two fields to read; "live but on hold" makes no sense to the people using it, which is why Jim asked for a phase |
| One `phase` in `project.toml`, site derives its badge (chosen) | One source of truth; gates for every step; per-project file, so parallel PRs never collide | Every project needs the field; the old `stage` words change |
| Keep `stage` in `public.toml`, add gates to it | No data move | Only showcased products have it; a public file deciding internal phase mixes customer words with process |
| Keep decision 0029's three stages only | No change | No gates before promotion, so "Live" stays unbacked |
| One central `standards/phases.toml` | Every project on one screen | A shared list every PR edits; Jim: "No centralized directories" |

## Cost at scale

No money: the field is read at build time, and the gates reuse checks
that already run.

| | Now (37 projects) | 5x (about 185) | 100x (about 3,700) |
| --- | --- | --- | --- |
| Money a month | $0 | $0 | $0 |
| Tightest free limit | None; one TOML read per project in builds already running | None | None; reading 3,700 small files adds about a second to a build |
| Claude Code effort | About one small PR per phase change, a few a month, plus a one-time sweep for the other 27 projects | A few PRs a week | Phase change PRs become routine; a `chores` command that gathers gate evidence (an issue file) keeps each one to minutes |

## Downsides

- The first phases are grandfathered, not checked. Bear Down and Cookbook
  say Live before anyone has shown PH-4xx are met. The check issue fixes
  that, and may move them back to `preview`.
- More approvals for Jim: entering `preview`, `live` and `on-hold` now
  need him.
  This is on purpose (people start relying on it), and each is rare.
- The `Stage` badge and `Phase` mapping is written twice, in `www` and
  `me`, until a shared reader exists (an issue file).

## Consequences

- Decision 0029's Stages section is replaced by the Phases section of
  [product-lifecycle.md](../product-lifecycle.md); its gates and deck
  stand.
- [jimhillr/www](../../../jimhillr/www/README.md) and
  [me](../../../me/README.md) fail their build when a showcased or listed
  product has no `phase`.
- The glossary's "Incubating and promoted" entry becomes "Phase".
