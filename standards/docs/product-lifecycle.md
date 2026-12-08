# Product lifecycle

Every project moves through the same SDLC phases, from `planned` to
`live`, each entered through its phase gates, while it is served on a
subdomain of `jimhillr.com`. A product moves to a
domain of its own only when it earns it: it passes a promotion gate in
every domain of concern this repo tracks, and Jim approves an executive
review deck that makes the case
([decision 0029](decisions/0029-product-promotion-path.md)).

Jim (2026-11-28): "All projects will start out as a subdomain of
jimhillr.com with a promotion path to a fully fledged product of its own
with its own domain. We need to establish that path in the product
lifecycle and what would allow a promotion such as revenue goals, cost,
stability, quality etc... each domain of concern should be include in the
promotion path. An executive review deck needs to be made making the case
for promotion and reviewed by jim."

Jim (2026-12-08): "I think we need to formalize our SDLC phases, gates to
change phase, and how things get promoted out of jimhillr into their own
domain."

How a project lands on its subdomain and how a promoted product's domain
is pointed at it (DNS, certificates, redirects) is the jimhillr.com
hosting decision and its
[plan](plans/2026-11-jimhillr-com.md) (PR #961). This page says *when* a
project may change phase, *when* a product may move to its own domain
and *how the case is made*.

## Phases

Every project is in exactly one SDLC phase, recorded as `phase` in its own
`docs/project.toml` ([decision 0039](decisions/0039-sdlc-phases.md)).
That field is the one source of truth for how far along a project is: the
public site ([jimhillr/www](../../jimhillr/www/README.md)) and Jim's home
page ([me](../../me/README.md)) turn it into their badges, and no other
file keeps a second list.

| Phase | Means | Where it is served | Badge on the site |
| --- | --- | --- | --- |
| `planned` | Designed or sketched; nothing anyone can use yet | Nowhere | Planned |
| `building` | Code on `main`; nobody outside us relies on it | Previews only | Building |
| `preview` | Real people can use it, with rough edges and no promises | `<name>.jimhillr.com` | Preview |
| `live` | People can rely on it | `<name>.jimhillr.com` | Live |
| `promoted` | A product on a domain of its own | Its own domain; `<name>.jimhillr.com` redirects there with a permanent `301`, forever | Live |
| `on-hold` | Not worked on and not supported, but not retired: no new work, and no promise to the people who used it | Nothing, or its last build with a "no longer supported" notice | Paused |
| `retired` | Shut down, users' data returned or deleted | Nothing (a redirect is kept until the domain's next renewal) | Not listed |

```mermaid
stateDiagram-v2
    direction LR
    state "on-hold" as on_hold
    [*] --> planned: new project (PH-1xx)
    planned --> building: PH-2xx
    building --> preview: PH-3xx, Jim approves
    preview --> live: PH-4xx, Jim approves
    live --> promoted: G1 to G14 and the promotion review, Jim approves
    promoted --> live: 90 days failing a gate, new deck, Jim decides
    live --> preview: 30 days failing a PH-4xx gate, Jim approves
    preview --> building: 30 days failing a PH-3xx gate, Jim approves
    planned --> on_hold: Jim puts it on hold
    planned --> retired: sunset, Jim approves
    building --> retired
    preview --> retired
    live --> retired
    promoted --> retired
    building --> on_hold: Jim puts it on hold
    preview --> on_hold
    live --> on_hold
    promoted --> on_hold
    on_hold --> building: Jim resumes it, through the gates of the phase it returns to
    on_hold --> retired
    retired --> [*]
```

`incubating` is the word for every phase before `promoted`: the project
lives on a `jimhillr.com` subdomain (or nowhere yet).

Two things sit beside the phase, not inside it. (Decision 0022's
`status = "on-hold"` is replaced by the `on-hold` phase, so `status` is no
longer needed in `docs/project.toml`. How agents spend credits on a
project is a separate thing, in
[genai/priorities.toml](../../genai/priorities.toml).)

- **Plane** ([planes.md](planes.md)). Projects in every plane use the same
  phases, but only a `product` project can be `promoted`. Dev-plane and
  shared-plane projects stay on a `jimhillr.com` subdomain, or have no site
  at all, because they serve us, not a market.
- **Kind**. For a `library` or `tooling` project, "served" means used
  from `main` by another project. The gates marked *service* below apply
  only to a `service`.

## Phase gates

A project moves forward only when every gate of the phase it enters is
**Met**, with evidence a reader can open. The PR that changes `phase`
lists each gate ID with its evidence in its Details section. Each gate
points at the standard that owns it; when that standard tightens, the
gate tightens with it. Only Jim can waive a gate, in his approval, with
the reason written in the PR. User trust, privacy and safety come first
([user-trust.md](user-trust.md)), so the gates that protect people
(PH-304, PH-403) are never waived to save time.

### Into `planned`: a new project

| ID | Gate | Owning standard |
| --- | --- | --- |
| PH-101 | The folder has a `README.md`, an `issues/` folder, `docs/user/README.md` and `docs/project.toml` with `plane`, `kind` and `phase = "planned"` | [decision 0022](decisions/0022-project-metadata-and-product-docs.md), [documentation.md](documentation.md#user-docs) |
| PH-102 | A `product` project has `docs/mission.md` and `docs/roadmap.md`, or a `[pending]` exemption naming its issue | DOC-009 to DOC-012 |
| PH-103 | A name people will see has a name check record before it appears anywhere public, the site included | [name-check.md](name-check.md) |

Approval: ordinary review; a new `product` project also needs Jim's yes,
because each product is its own company.

### `planned` to `building`

| ID | Gate | Owning standard |
| --- | --- | --- |
| PH-201 | An accepted plan, design or roadmap says what the first usable release is, with its `## Cost at scale` | [documentation.md](documentation.md#cost-at-scale) |
| PH-202 | The work for that release is issue files in the project's `issues/` | [issue-management.md](issue-management.md) |
| PH-203 | `mise run ci` passes for the project on `main` | [mise.md](mise.md) |
| PH-204 | `docs/cost.toml` and `docs/threat.toml` exist and the cost and threat checks pass | [cost.md](cost.md), [security.md](security.md) |

Approval: ordinary review.

### `building` to `preview`: the first real users

| ID | Gate | Owning standard |
| --- | --- | --- |
| PH-301 | *Service*: deployed from `main` by Push Main CI/CD at `<name>.jimhillr.com`, answering `/version.json` and the health paths | [deploy/AGENTS.md](../../deploy/AGENTS.md) |
| PH-302 | `docs/requirements.md` has a `must` for each main journey, and each has a production eval that is green | [evals.md](evals.md#requirements) |
| PH-303 | The user guide passes DOC-005 to DOC-008 with no exemption | [documentation.md](documentation.md#user-docs) |
| PH-304 | User trust: the threat model names every piece of user data kept; a privacy page on the project's own origin says what is kept and why; the threat check and the live check (headers, CSP, TLS) pass; no open Critical or High finding | [user-trust.md](user-trust.md), [security.md](security.md) |
| PH-305 | The name check record has no open conflict or offensive meaning | [name-check.md](name-check.md) |
| PH-306 | The guide's Getting help section says how people reach us | [documentation.md](documentation.md#user-docs) |
| PH-307 | Every service the project uses is on its free plan and `cost check` passes | [cost.md](cost.md), [free-tiers.md](free-tiers.md) |

Approval: Jim (`needs-human`), because it is the first time the project
touches people outside us.

### `preview` to `live`: people can rely on it

| ID | Gate | Owning standard |
| --- | --- | --- |
| PH-401 | Every `must` requirement has been green in production for the last 14 days | [evals.md](evals.md) |
| PH-402 | *Service*: watched by the operate project (watchdog and paging into incidents), with no open incident | [operate decision 0002](../../operate/docs/decisions/0002-observability.md) |
| PH-403 | Every data store has a backups inventory row and its export passed the backups drill; the one-command move-out export works | [reliability decision 0003](../../reliability/docs/decisions/0003-backups-and-disaster-recovery.md), [decision 0021](decisions/0021-tenant-scoped-product-data.md) |
| PH-404 | No open `FIX` issue in the project, and quality findings at or below the ratchet baseline | [code-quality.md](code-quality.md) |
| PH-405 | *Service*: the WEB rules pass on production | [web.md](web.md) |
| PH-406 | A rollback has been done or rehearsed | [deploy/AGENTS.md](../../deploy/AGENTS.md) |
| PH-407 | *Service*: in-app feedback and a support inbox are live on the project's own endpoint | [decision 0020](decisions/0020-user-feedback-and-support.md) |

Approval: Jim (`needs-human`).

### `live` to `promoted`

Only a `product` project, through every promotion gate below (G1 to
G14) and a promotion review deck Jim approves.

### Into `retired`

A sunset PR Jim approves (`needs-human`). People are told in the app at
least 30 days ahead and can export their data first; their data is
deleted on the published date; every resource is retired in
`standards/resources.toml` ([resources.md](resources.md)), never deleted
on the spot; a promoted product's domain keeps redirecting until its
next renewal, so no link breaks.

### Into and out of `on-hold`

Jim puts a project on hold, from any phase but `retired`, on a
`needs-human` PR. Entering `on-hold`:

| ID | Gate | Owning standard |
| --- | --- | --- |
| PH-501 | No agent works its issues: it is `hold` in [genai/priorities.toml](../../genai/priorities.toml) and its open PRs are closed or finished | [genai priorities](../../genai/docs/priorities.md) |
| PH-502 | *Service* that people used (`preview` or later): either it stops serving, or its pages say plainly that it is no longer supported; people can still export their data, and the guide says the same | [user-trust.md](user-trust.md) |
| PH-503 | Its data stays backed up while it holds any, and its secrets keep their rotation; a Critical or High finding takes it offline rather than leaving people exposed | [security.md](security.md), [reliability decision 0003](../../reliability/docs/decisions/0003-backups-and-disaster-recovery.md) |
| PH-504 | Its live resources stay claimed in `standards/resources.toml`, and its money cost is known (a held project should cost nothing) | [resources.md](resources.md), [cost.md](cost.md) |

Leaving `on-hold` is Jim's call too: the project returns to the
phase whose gates it meets now (often `building`), or goes to `retired`.

### Moving back

A project keeps meeting the gates of its phase. A gate it misses becomes
a `FIX` issue in its own `issues/`, the same loop as evals. When a
`preview` or `live` project has missed one for 30 days, an agent opens a
PR moving it back to the phase whose gates it meets, and Jim approves it.
A `promoted` product that has failed a promotion gate for 90 days gets a
review deck proposing a fix, a move back to its subdomain, or a sunset,
and Jim decides.

Phases were first recorded on 2026-12-08 from the badges the site showed
that day, before any gate was checked; checking each project against its
gates is tracked in
[issues/check-project-phases.md](../issues/check-project-phases.md).
## Promotion gates

A product is ready for promotion when every gate below is **Met**, with
evidence a reader can open. Only Jim can **waive** a gate, in his approval
of the deck, with the reason written in the deck. Each gate points at the
standard that owns its domain; when a standard tightens, the gate tightens
with it.

The window is the 30 days before the deck's date unless the gate says
otherwise.

| # | Domain | Gate | Evidence | Owning standard |
| --- | --- | --- | --- | --- |
| G1 | Mission and roadmap | `docs/mission.md` and `docs/roadmap.md` pass DOC-009 to DOC-012 with no `[pending]` exemption, and the roadmap's Now items are done or in flight | `chores product-docs` output | [decision 0022](decisions/0022-project-metadata-and-product-docs.md) |
| G2 | Requirements | `docs/requirements.md` has at least one `must` for each main journey, and Jim has approved them (requirements-reviewer) | The requirements file and the PRs that changed it | [evals.md](evals.md#requirements) |
| G3 | Users and traction | Real use that isn't us: a usage goal Jim sets in the deck, by default at least 50 distinct weekly visitors (or active users for a signed-in app) in each of the last 8 weeks, from Cloudflare analytics or the product's own counts, never a new tracking vendor | Weekly counts with their source | [free-tiers.md](free-tiers.md), the product's analytics rule (Blue Eel stays analytics-free, so it uses request counts) |
| G4 | Revenue | Self-funding: for each of the last 3 months the product's own revenue in the financial ledger is at least its own money cost, *including* the new domain's renewal spread over 12 months, plus any higher revenue goal Jim sets in the deck | `cost money` ledger lines attributed to the product | [decision 0012](decisions/0012-revenue-and-http-402.md), [decision 0016](decisions/0016-holding-and-handling-money.md), [cost.md](cost.md#accounting-rules) |
| G5 | Cost and free tiers | `docs/cost.toml` is current and `cost check` passes; every service the product uses has stayed green (under the yellow line) on the daily free-tier usage check for the window; the deck states the domain's yearly price and Jim sets its budget in his approval | `cost check` output, the usage check history | [cost.md](cost.md), [free-tiers.md](free-tiers.md) |
| G6 | Stability and observability | The product is watched by the operate project (watchdog and logs) with paging into incident issues; uptime at least 99.5% in the window; no open incident issue; every incident in the last 90 days has a closed follow-up | Watchdog history, incident issues | [Operate decision 0002](../../operate/docs/decisions/0002-observability.md) |
| G7 | Quality and evals | Every `must` requirement is green in production for the whole window; eval coverage at or above 80% of musts with a production-stage eval; no open `FIX` issue in the project; quality findings at or below the ratchet baseline | `mise run evals` results, eval coverage badge, `chores quality` | [evals.md](evals.md), [decision 0015](decisions/0015-code-quality-process.md) |
| G8 | Security and threat | `docs/threat.toml` matches the live surface and the threat check passes; the live check (headers, CSP, TLS) passes; no open Critical or High finding from the last deep review or Dependabot; secrets each have a rotation row | Threat check, live check, Dependabot alerts | [security.md](security.md), [secret-rotation.md](secret-rotation.md) |
| G9 | Data, independence and backups | The product owns its data in tenant-scoped tables and its one-command move-out export works (decision 0021); it has the isolation guide decision 0026 asks for and no runtime request passes through another product's service; every data store has a backups inventory row (RELY-004) and its export passed the backups drill in the last 90 days (RELY-002) | Export run, isolation guide, backups drill result | [decision 0021](decisions/0021-tenant-scoped-product-data.md), decision 0026 (PR #943), [reliability decision 0003](../../reliability/docs/decisions/0003-backups-and-disaster-recovery.md) backups (`reliability/docs/requirements.md`) |
| G10 | User docs | The user guide passes DOC-005 to DOC-008 with no exemption, and covers every main journey in G2 | `chores user-docs` | [documentation.md](documentation.md#user-docs) |
| G11 | Support and feedback | The in-app feedback and support inbox are live on the product's own endpoint; every feedback item in the window became an issue or got an answer; the guide's Getting help section names where support goes | Feedback inbox, the issues it made | [decision 0020](decisions/0020-user-feedback-and-support.md) |
| G12 | Web standard | The WEB rules pass on production: SEO (titles, descriptions, sitemap, canonical), agent readiness and the Lighthouse budgets, accessibility included | `chores site-check` and the Lighthouse run | `web.md`, decision 0028 (PR #988) |
| G13 | Operations and resources | CI and deploy for the project are green on `main`; a rollback has been done or rehearsed; every live resource is claimed in `standards/resources.toml`; a deep review in the last 90 days has no `Poor` in its scorecard | CI history, resources check, the last deck | [resources.md](resources.md), [docs/reviews](../../docs/reviews/README.md) |
| G14 | Name, brand and domain | A domain is chosen and available at a known yearly price; the product name has a name check record (NAM-103) redone for promotion (NAM-105) with no open conflict, and Jim has accepted it; sign-in, if any, still says jimhillr (decision 0027) | The deck's domain slide; the name record; Jim's answer | This page, [name-check.md](name-check.md), decision 0027 (PR #939) |

Gates G1 to G13 are facts an agent can gather. G4's revenue goal, G3's
usage goal, G5's domain budget and G14's name check are Jim's calls, made
in his approval of the deck.

## The promotion review

A promotion review is an executive review deck that makes the case for one
product, in the same Marp format and folder as the weekly deep reviews
([docs/reviews/README.md](../../docs/reviews/README.md#promotion-reviews)),
written with the
[`deep-project-review`](../../.agents/skills/deep-project-review/SKILL.md)
skill's promotion mode.

**When to open one.** When Jim asks, or when an agent finds every
agent-checkable gate (G1, G2 and G5 to G13) met for a `live` product. A product that falls short gets no deck; its unmet gates
become ordinary `TODO` or `FIX` issue files in its own `issues/`, the same
loop as evals, so each product works toward promotion through its normal
issues.

**What the deck holds**, in this order:

1. **Title**: product, date, the domain asked for.
2. **The ask**: one slide. The domain, its yearly price, the redirect from
   `<name>.jimhillr.com`, and the decisions Jim is asked to make (usage
   goal, revenue goal, domain budget, name check, any waiver).
3. **Promotion scorecard**: a `| Gate | Domain | Status | Evidence |` table
   with one row per gate above, Status exactly `Met`, `Not met` or
   `Waiver asked`, under a heading that says Promotion scorecard.
4. **One slide per gate** with its evidence: numbers, links, screenshots.
5. **Cost of promotion**: the domain, any new budget, the Claude Code
   effort of the move, and the product's ledger after the move.
6. **Migration plan**: the steps in "Promoting" below, with who does each.
7. **Downsides**: what could go wrong on the new domain (SEO loss, broken
   sign-in redirects, email), and the rollback.
8. **Questions for Jim**.

**Approval.** The deck's PR carries the `needs-human` label (a domain is
real money and a name is Jim's to choose) and the `cost` label, so it is in
the human review gate (PR-004) and only a human's approval merges it.
Jim's approval of that PR, and his sign-off on the deck in pane once deck
sign-off exists (PR #926), is the promotion decision. His answers to the
ask go into the deck before merge, so the record says what he set.
Agents never approve a promotion deck and never buy a domain.

## Promoting

After the deck merges:

1. Jim buys or assigns the domain: a human task with a runbook, because it
   needs a payment and a name only he picks. Its price goes into the
   product's `docs/cost.toml` and the ledger as a real cost.
2. An agent points the domain at the same Pages project or Worker and sets
   the permanent redirect from `<name>.jimhillr.com`, as the hosting plan
   describes, through `infra` where a provider covers it (decision 0007).
3. The same PR moves the product's URLs everywhere they are written: the
   deploy URL, `docs/threat.toml`'s surface, evals and the live check, the
   user guide, canonical links and the sitemap, Auth0 callback and logout
   URLs, and the support endpoint.
4. The phase becomes `promoted` in `docs/project.toml`, and any resource
   the move replaces is retired in `standards/resources.toml` (never
   deleted on the spot).
5. After 30 days on the new domain, an agent checks G6, G7 and G12 there
   and files issues for anything that slipped.
