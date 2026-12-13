---
marp: true
theme: default
paginate: true
size: 16:9
title: jimhillr adversarial review, 2026-12-12
style: |
  section { font-size: 20px; padding: 36px 56px; }
  h1 { font-size: 30px; margin-bottom: 0.3em; }
  p, ul, ol, table { margin-top: 0.35em; margin-bottom: 0.35em; }
  table { font-size: 16px; }
  section.lead h1 { font-size: 52px; }
  code { font-size: 15px; }
  pre { font-size: 15px; }
---

<!-- _class: lead -->

# The whole repo, read as an attacker
## Adversarial review, 2026-12-12

Reviewer: Claude (claude-fable-5-2), at Jim's request ("do a deep dive of our entire codebase as an adversarial reviewer ... find problems with our design or implementations that are not yet covered by design improvements").

The evidence, with a diagram of the main attack path, is in [review.md](review.md). Figures are from `main` at `4eb2641` and from read-only looks at GitHub and Cloudflare on 2026-12-12, about 21:00 UTC.

---

# The scope Jim set

Six questions, answered before any review work:

| Question | Jim's answer |
| --- | --- |
| Where to dig deepest | What can hurt end users |
| How far to go to prove a finding | Local attacks, plus read-only looks at live |
| A flaw that exposes users today | Hold it for this deck, with full detail |
| Are Jim's standing rules fair game | Everything is fair game |
| Which attacker | All three: an outsider, a hijacked or misled agent, a compromised vendor or account |
| Credits | One thread, full pass |

**Only new problems.** Each finding was checked against the 1,086 decisions, plans and issue files in the repo, today's `iam` domain and the mint-in-pane plan included. Where an issue already exists, this deck says so and adds evidence instead of a duplicate.

---

# How I worked, and what I could not do

- **Read:** every Worker (broker, merger, reviewer, gate, telemetry, sponsor, both management apps, tofu-state), the shared token check and sign-in flow, `pay`, all 35 workflows, the review rules (`standards/reviewers.toml`, `forge/reviewer`, `forge/ci/gate`), the deploy tasks, pane's rendering, Cookbook's 365 recipe files, and the agent skills and scheduled-task prompts.
- **Live, read-only:** the Cloudflare API (Workers, their binding names, Pages, D1) and the GitHub API (releases, rulesets, today's landings).
- **Not done:** nothing was written to anything live, and no finding was exercised against a live system. The findings marked "confirmed in code" are proven by reading the code and the live settings, not by running the attack.
- **Blocked:** this session's network reaches only the secrets broker, so I could not request our public sites to compare their headers with the repo. The weekly public surfaces audit covers that.

---

# The verdict in one slide

**The code is careful. The seams between the parts are not.**

The Rust is consistently good: the token check refuses `none` and HMAC, the gate pins its OIDC claims, pane escapes raw HTML in Markdown, telemetry keeps fan notes out of the public branch. I found no injection, no broken signature check and no secret in git.

What I found instead is that **three separate paths let one misled agent thread reach every secret we hold and every user we serve, with no person in the loop**, and that the control we lean on to stop that (Jim's approval) is being asked for 47 times a day.

Away from security, the one place our software can hurt someone's body is Cookbook, and its dietary labels are wrong on live pages today.

---

# Findings at a glance

| # | Finding | Who it hurts | Owner | Priority |
| --- | --- | --- | --- | --- |
| AR-01 | The gate runs a binary any agent token can replace | Everyone: it writes `main` | forge, infra | Do first |
| AR-02 | Auto-approved product code runs with the deploy token for every Worker | Everyone: all secrets, Stripe key | deploy, iam | Do first |
| AR-03 | The Dependabot rule trusts the PR's title, not its commits | Everyone: broker and gate dependencies | forge | Do first |
| AR-04 | Cookbook pages say gluten-free, dairy-free and vegan over ingredients that are not | People with celiac disease or allergies | cookbook | Do first |
| AR-05 | Agent-written recipes carry no safe temperatures and no allergen list | Cookbook's cooks | cookbook | Soon |
| AR-06 | Game downloads can be swapped, and the guide teaches turning off the OS check | Controlled Chaos players | controlled_chaos | Soon |
| AR-07 | Known privacy gaps on live Cookbook have sat in `backlog` for two weeks | Cookbook's visitors | standards | Soon |
| AR-08 | Auto-review trusts labels and tags the agent itself can edit | Everyone | forge | Soon |

---

# Findings at a glance, continued

| # | Finding | Who it hurts | Owner | Priority |
| --- | --- | --- | --- | --- |
| AR-09 | The after-the-fact review of auto-approved PRs is a browser checkbox | Everyone | forge | Soon |
| AR-10 | Pane serves agent-written slide HTML, scripts on, where approvals will live | Jim, then everyone | pane | Before mint-in-pane |
| AR-11 | We ask outsiders to report holes privately, then publish our own | Everyone | risk | Soon |
| AR-12 | Files and memory shared between agent threads are unreviewed input | Everyone | genai | Later |
| AR-13 | Any session can stop all token minting for an hour | Agents (availability) | secrets | Later |
| AR-14 | Anyone can post votes and deploy events to telemetry | Bear Down's A/B verdict | telemetry | Later |
| AR-15 | Approval load makes Jim's tap a reflex, not a review | Everyone | standards | Decide |
| AR-16 | The dev plane is the larger attack surface, and it is growing fastest | Everyone | standards | Decide |

Each row is an issue file in its owner's `issues/` folder, added by this PR.

---

# AR-01. The gate runs a binary any agent token can replace

**Confirmed in code and live settings. Not exercised.**

- `gate-land.yml` runs every 5 minutes. With a lease in hand it downloads `chores-x86_64-linux` from the GitHub Release tagged `chores-<tree>` and runs it with the token that pushes `main` and `GITLAB_GATE_PUSH_TOKEN`.
- Its only check is a `.sha256` file **from the same release**.
- Every agent thread can mint a token with `contents: write` (`secrets/broker/src/github.rs`), and on GitHub that permission covers creating releases and deleting and uploading their assets.
- Live: the last five `chores-*` releases all report `immutable: false`, and all three rulesets target branches. Nothing guards tags or assets.

So a misled thread swaps the asset and its checksum, and the next landing runs its code as the gate: any commit on `main`, on both forges, with trailers saying Jim approved it. Forge decision 0006 promised "an MR can't swap a tool" by keeping tools in a separate repository. That is not what was built.

---

# AR-01. What to do

1. **Today, in `infra`:** turn on immutable releases for the repository, and add a tag ruleset so only GitHub Actions on `main` may create `chores-*` and `*-nightly` tags and nobody may move or delete them.
2. **In `forge`:** make the trust anchor the workflow, not the release. `tools-chores.yml` attests each build, and `gate-land.yml`, `all-free-tier-usage.yml` and `all-licenses.yml` verify that attestation names `tools-chores.yml` on `refs/heads/main` before running the binary.
3. **Until both land:** have `gate-land.yml` build `chores` from the commit it checked out. It costs CI minutes; it removes the hole.
4. Fix decision 0006's text or its implementation, whichever Jim prefers, so they agree.

Cost: $0. Step 3 adds about 3 minutes to a landing run until step 2 lands.

---

# AR-02. Auto-approved code runs with the key to everything

**Confirmed in code and live settings. Not exercised.**

The reviewer bot approves an agent's PR with no person when it touches only product-plane files, is under 100 files and 1,500 lines, has green CI and says in its own description that nothing about cost or risk changed (`forge/reviewer/src/rules.rs`). The idea: product code is low impact.

But once it lands, `push-main.yml` runs that project's `mise run deploy`, which compiles the project (its `build.rs`, its dependencies, its own `mise.toml`, none of which is a protected path), **with `CLOUDFLARE_API_TOKEN` in the environment**. That is `jimhillr-deploy`: Pages, Workers Scripts and D1 write over the whole account.

Workers Scripts write means: upload a new version of any Worker, keep its secret bindings, and read them.

---

# AR-02. What that token reaches (live, read 2026-12-12)

| Worker | Plane | Secrets bound to it |
| --- | --- | --- |
| `jimhillr-secrets` | dev | `AGENT_KEY`, `GITHUB_APP_KEY`, `GITLAB_AGT_TOKEN` |
| `jimhillr-forge-merger` | dev | `GITHUB_GATE_APP_KEY`, `MERGE_TOKEN`, webhook and sweep secrets |
| `jimhillr-forge-reviewer` | dev | `GITHUB_APP_KEY` (the account that approves) |
| `jimhillr-tofu-state` | dev | both state passwords, and the D1 database |
| `jimhillr-sponsor` | shared | `STRIPE_PORTAL_KEY` |
| `jimhillr-pane` | dev | none yet; the approval cards are planned here |
| telemetry, both management apps | shared, product | none |

One product PR that no person reads, from one thread that read one poisoned web page, ends with the gate's key, the reviewer's key and the Stripe key. The same build step in `nightly-downloads.yml` holds the Android signing keystore. The `production` environment only checks that the run is on `main`, which an auto-approved PR is.

The mint-in-pane and `iam` plans put passkey approvals in the broker and pane. Both are Workers this token can replace, so those plans inherit this.

---

# AR-02. What to do

1. **In `deploy`: the job that holds a token runs no project code.** Build in a job with no secrets and upload the bundle. A second job downloads it and runs only a pinned `wrangler` on that bundle, with no `[build]` command, from `main`'s own task files. Same for the Android keystore: sign in a job that runs only the signer.
2. **In `iam`: one deploy token per plane, named Workers only.** A product project's deploy can write its own Pages project or Worker and nothing else. The `iam` plan's phase 4 already lists "Workers roles on named Workers"; move it to the front and scope it by plane.
3. **Dev-plane Workers deploy from their own environment** with Jim as a required reviewer, or from a second Cloudflare account. The existing issue [broker-changes-are-minting-changes](../../../secrets/docs/issues/broker-changes-are-minting-changes.md) asks this for the broker alone; it has been open since 2026-11-29.

Cost: $0. More tokens to mint and rotate (Infra Mint does both).

---

# AR-03. The Dependabot rule trusts the title, not the commits

**Confirmed in code. Not exercised.**

The bot approves a Dependabot PR in **any plane, dev included**, when the author is `dependabot[bot]`, the files are manifests and lockfiles, and the **title and body** list only patch and minor bumps (`forge/ci/gate/src/dependabot.rs`, `check_bumps`). Nothing reads the diff or who made the commits. The generated-data rule checks commits; this one does not.

- The agent token can push to `dependabot/**` branches (rulesets guard only `main`) and can edit any PR's title and body.
- So a misled thread adds one commit to an open Dependabot PR: a new dependency, or a `[patch]` line pointing a crate at its own source. The author stays `dependabot[bot]`, the title still says "bump x from 1.2.3 to 1.2.4", the bot approves and the gate lands it.
- `secrets/**` and `forge/**` are not protected paths for this rule. On 2026-12-12 the bot approved landings in `forge` (5), `pane` (2), `jimhillr` (2), `telemetry` and `sponsor`.

Second, with no attacker inside: a poisoned upstream release reaches the broker with no person and no waiting period. `dependabot.yml` sets no cooldown.

---

# AR-03. What to do

1. The reviewer and the gate fetch the PR's commits and require every one to be authored and committed by `dependabot[bot]` with a signature GitHub verifies. One foreign commit means a person reviews it.
2. Compare the diff with the bumps: only version lines of the named packages change in `Cargo.toml`, and the lockfile changes only those packages and what they pull in.
3. Never auto-approve a bump in a project that holds a secret or handles money: `secrets`, `forge`, `infra`, `tofu_state`, `pay`, `sponsor`. `auth_sdk` is already out.
4. Set a 7-day `cooldown` in `.github/dependabot.yml`, so a release has been public for a week before we take it. Security updates stay immediate.

Cost: $0. A few more approvals a week for Jim (item 3).

---

# AR-04. Cookbook's dietary labels are wrong on live pages

**Confirmed in the files that build the live site.**

Cookbook is `live`. 183 of its recipes are `draft`: written by agents "in our own words, not yet kitchen-tested", and shown with their tags on the recipe page. 86 are tagged `gluten-free`, 22 `dairy-free`, 11 `vegan`. Nothing checks a tag against the ingredients.

| Recipe | Tag | Ingredient that breaks it |
| --- | --- | --- |
| Shrimp Summer Rolls with Peanut Sauce | gluten-free | hoisin sauce, soy sauce |
| Vietnamese Caramel Salmon | gluten-free | soy sauce |
| Weeknight Beef Tacos | gluten-free | "corn or flour tortillas" |
| Cheese Enchiladas with Red Sauce | gluten-free | "all-purpose flour or cornstarch" |
| Japanese Salt-Grilled Salmon | gluten-free | white miso (often barley) |
| Honey Garlic Pork Chops | dairy-free | butter |
| Southwestern Quinoa Salad | vegan | honey |
| Lentil Shepherd's Pie | vegetarian | Worcestershire sauce (anchovies) |

A person with celiac disease who trusts the label gets wheat. This is the only place in the repo where our software can make someone ill, and no issue, requirement or eval mentions it.

---

# AR-04 and AR-05. What to do

**AR-04, now:**
1. Take the dietary tags off every recipe that is not `tested`, in one PR, until a check exists. A missing label costs a reader a click; a wrong one costs a person with celiac disease a week.
2. Add a `cookbook` check that fails CI when a `gluten-free`, `dairy-free`, `vegan`, `vegetarian` or nut-free tag sits on a recipe whose ingredients match a deny list for that tag, with "or" alternatives counted.
3. Say on the page that tags are a guide and labels on products vary.

**AR-05, soon.** Of 67 draft recipes with poultry, ground meat or pork, 33 give no temperature and 28 give no doneness cue at all (many are braises where time does the work, but nothing checks). No recipe lists allergens. The public page marks placeholders "Not a real recipe yet" but shows an untested draft like any other recipe.
1. Add safe internal temperatures to the content format and a check that a recipe with poultry, ground meat or pork states one.
2. Derive an allergens line from the ingredients (the major nine).
3. Mark drafts "not yet kitchen-tested" on the page, the mirror of the planned [kitchen-tested mark](../../../cookbook/issues/kitchen-tested-mark.md).

---

# AR-06. Game downloads: swappable, and we teach the bypass

**Confirmed in code and docs.**

- Controlled Chaos players download a macOS zip and an Android APK from the `controlled_chaos-nightly` GitHub Release, whose assets are "replaced in place" each night. The same `contents: write` token as AR-01 can replace them. There is no checksum or signature a player could check.
- The macOS build is not notarized, and our user guide tells players to click **Open Anyway** or run `xattr -dr com.apple.quarantine`. The Android steps say to allow installs from unknown apps.
- We are training our own users to switch off the one check that would catch a swapped download.

**What to do:** the immutable releases and tag ruleset from AR-01 cover the swap. Then either notarize the macOS build and sign the APK with a key the build code can't read (AR-02), or stop offering native downloads to the public until we can and point players at the web build. Remove the quarantine instructions either way. The existing issue to move downloads to R2 changes where the files live, not whether a player can trust them.

Cost: an Apple Developer account is $99 a year and needs Jim's sign-off as a vendor cost; taking the downloads down is $0.

---

# AR-07. Known privacy gaps on a live product wait in backlog

**Confirmed in the issue files.**

`AGENTS.md` rule one, since 2026-12-05: user trust, privacy and safety "are top priorities over all else". The issue files say otherwise:

| Issue (all in `cookbook/issues/`) | Filed | Priority |
| --- | --- | --- |
| Session replay records every visitor, told in one line after it starts | 2026-11-29 | backlog |
| The Auth0 sign-in code reaches PostHog | 2026-11-29 | backlog |
| The production Auth0 app accepts callbacks from any preview and localhost | 2026-11-29 | backlog |
| Move PostHog behind consent | 2026-12-05 | backlog |

There are 885 open issue files: 213 `priority`, 672 `backlog`. An issue has no field for "a user is exposed right now", and `chores next-task` cannot rank one above a feature. On the six days I sampled since 2026-12-05, between 23 and 94 changes a day landed on `main`.

**What to do:** add a third value, `priority: user-hazard`, that `next-task` always picks first and that the weekly digest counts with its age. Require it on any `fix` that names a live exposure. Re-file the four above today. Or switch session replay off until consent exists: one line in `cookbook/web/index.html`, $0.

---

# AR-08 and AR-09. The controls around auto-approval can be undone

**AR-08. The agent can edit what the bot trusts.** Confirmed in code.

The bot skips a PR with a `cost`, `security`, `human-review` or `needs-human` label, or a red tag under `## Attention`. Workflows set the labels; the agent writes the tags. The agent token has `issues: write` and `pull_requests: write`, so it can remove any label and rewrite the description. The rule "agents never remove a red or orange label" binds an honest agent only.

*Do:* the reviewer and gate compute cost, security and human-review from the diff themselves, with the same `chores` code the labels come from, and treat labels and tags as display.

**AR-09. The safety net is a checkbox in one browser.** Confirmed in code.

Decision 0014 allows auto-approval because Jim "reads every merged PR afterwards on pane's Acknowledge page". Acknowledgements live in that browser's `localStorage` (`pane/model/src/acks.rs`). Nothing records them, nothing notices when they stop, and the change is live before he looks.

*Do:* keep acknowledgements in the repo (a data branch, signed by Jim's session), and have the reviewer stop approving when more than 20 landings, or any older than 48 hours, are unacknowledged. A net with no alarm is not a control.

---

# AR-10. Pane runs agent-written scripts where approvals will live

**Confirmed in code.**

- `standards/scripts/review-decks.sh` builds every deck with Marp's `--html` flag, so a deck may carry any HTML and script.
- Pane serves the result from its own origin under `/reviews/*`, with a CSP of `script-src 'unsafe-inline'`, in an `iframe` with no `sandbox`.
- Agents write the decks. This one included.

A script in a deck runs as pane: it can read and write pane's storage (the acknowledgements of AR-09) and call pane's `/api/*` with Jim's Cloudflare Access session. Secrets decision 0004 and the `iam` plan put passkey approval cards for every secret and permission on this origin.

**What to do, before mint-in-pane phase 2:**
1. Drop `--html` from the deck build; demo videos can use a Markdown image link the build rewrites.
2. Serve decks from a separate origin, or add `sandbox` to the frame and a `sandbox` directive to the `/reviews/*` CSP.
3. Drop `'unsafe-eval'` from pane's own CSP; three `document::eval` calls need it and each has a `web_sys` equivalent.

Cost: $0.

---

# AR-11 and AR-12. What we publish, and what threads share

**AR-11. We publish our own unfixed holes.** `SECURITY.md` asks outsiders to report privately and never in a public issue. Our own findings go into public issue files and PRs on a public repository: the broker deploy gap has been readable since 2026-11-29, and this deck is readable from the moment its PR opens (Jim chose that for this review, knowing it).

*Do:* give internal findings the same channel we ask of outsiders. A finding that names a working path to users or secrets is filed as a GitHub private security advisory (free, per repository) with a one-line public issue that names the owner and nothing else, until the fix lands. Forge decision 0009 (private GitHub) removes the problem when it ships; this covers the months before.

**AR-12. Threads trust each other's files.** `/mnt/project-files` holds scripts later threads run (`audits/process/walk-tools/`), and the daily harvest applies each inbox `findings.patch` with `git am` with no limit on which paths it may touch. Memory is written by any thread and read by all. None of it passes review before another agent acts on it.

*Do:* the harvest refuses a patch that touches anything but issue files and audit reports; reusable scripts move into the repo; the memory harvest flags any memory that reads as an instruction rather than a fact.

---

# AR-13 and AR-14. Smaller holes

**AR-13. Any session can stop minting.** `POST /stop` on the broker takes any `host` string from any caller with the agent key and refuses mints for that host for an hour (`secrets/broker/src/glue.rs`). One thread in a loop keeps every thread off both forges, and each new `host` string creates a Durable Object. It was built for honest rate-limit reports.

*Do:* accept only the two known hosts, record which session asked, and let Jim clear a stop from the broker's admin page.

**AR-14. Telemetry believes anyone.** `POST /event` is open by design. So anyone can post `feedback` votes (one a second per address), and the A/B verdict in Bear Down decision 0011 is decided by those counts. Anyone can also post a `deploy` event for any project and commit.

*Do:* accept `deploy` events only with a CI OIDC token. Before a vote count decides anything, cap votes per address per game in the export and say in the summary how many were dropped.

Both cost $0.

---

# Already tracked, with new evidence

These have issue files. I am not filing them again; I am saying they are worse than their priority suggests.

| Existing issue | What I can add |
| --- | --- |
| [cloudflare-connector-standing-access](../../../secrets/issues/cloudflare-connector-standing-access.md) | This thread's connector read every Worker's settings and binding names. Its tool description documents uploading a Worker. I did not test a write. If it can write, it is AR-02 without needing a PR. |
| [broker-changes-are-minting-changes](../../../secrets/docs/issues/broker-changes-are-minting-changes.md) | Open 13 days. `secrets/**` is still in no credential or minting path, and AR-03 shows the bot does approve dev-plane bumps. |
| [broker-agent-key-rotation](../../../secrets/docs/issues/broker-agent-key-rotation.md) and zero-trust phases 2 and 3 | The static `AGENT_KEY` is added to every request from every thread to the broker. All three paths in this deck start from it. |
| [sync-acknowledgements-across-devices](../../../pane/issues/sync-acknowledgements-across-devices.md) | AR-09: syncing is not the point, enforcing is. |
| [forge-phase-1-downloads-to-r2](../../../forge/docs/issues/forge-phase-1-downloads-to-r2.md) | AR-06: moving the files does not make them verifiable. |

---

# Standing rules, challenged: AR-15

**"Jim only taps Approve."**

On 2026-12-12, 74 changes landed on `main`: 47 approval trailers from Jim and 27 from the reviewer bot. One of Jim's taps covered ten weeks of recipes (the AR-04 labels were in changes like it). At 47 a day, an approval is a reflex. The system is designed as if it were a review.

That matters because every plan in the repo, mint-in-pane and `iam` included, ends at "and then Jim approves". Add those cards and the count rises.

**What I would do instead:**
1. Measure it: approvals a day and seconds from "ready" to "approved", on pane's Health page.
2. Set a budget (say 10 a day) and make the system fit it: batch what is alike, auto-approve what a check can fully decide, and refuse to open work that would exceed it.
3. Spend the taps where a person adds something a check can't: changes to what users see and to what holds a secret. AR-02 and AR-03 are exactly the changes a person should have seen and no person did.

---

# Standing rules, challenged: AR-16

**"At least half of the credits go to product work."**

| Plane | Rust lines | Markdown lines | Live Workers |
| --- | --- | --- | --- |
| dev | 119,413 | 53,006 | 5 (broker, merger, reviewer, pane, tofu-state) |
| shared | 26,220 | 9,195 | 2 (sponsor, telemetry) |
| product | 69,868 | 36,358 | 2 (both management apps, each one route) |

The dev plane is the larger codebase and holds every secret. Each service in it (a custom merge gate on two forges, a secrets broker, a reviewer bot, a state backend, an approval UI) is security-critical software written by agents and approved by one person at 47 taps a day. Every finding marked "do first" in this deck is in the dev plane's seams, not in a product.

The rules that drive this are each reasonable alone: two forges with no primary, three vendor seats per domain, a custom gate, post-quantum crypto wherever feasible. Together they build a large attack surface to protect products that, today, store no user data on a server.

**What I would do:** put a budget on dev-plane services, as we do on cost. A new one needs a decision that names what it replaces or why a vendor feature can't do it, and its risk model lists who can redeploy it.

---

# Three more questions for Jim

These follow from "everything is fair game". They are questions, not issue files.

1. **Two forges, twice the roots.** GitLab can't mint short-lived tokens for a service account, so the broker hands the one long-lived `GITLAB_AGT_TOKEN` to every session that asks. The second forge buys availability and costs a second, weaker set of credentials. Is a cold mirror enough?
2. **"Products are separate companies", in one account.** One Cloudflare account, one deploy token and one Auth0 tenant (still named `dev-...`) serve every product and the dev plane. The isolation guides cover product from product. They don't cover the dev plane's keys sitting in the account products deploy to (AR-02).
3. **Post-quantum before provenance.** We have a decision and five issue files on post-quantum TLS, and until today nothing on whether the binary that writes `main` is the one we built. Order the work by what an attacker would try first.

---

# What I looked for and did not find

Worth saying, because it is most of what I read:

- **Token checks.** `auth_sdk/token_check` accepts RS256 only, requires a key ID, checks issuer, audience, expiry and permission in that order. The sign-in flow uses PKCE, `state` and a nonce.
- **The gate's own door.** The lease route pins repository, ref, environment and workflow in the OIDC token. A branch can't ask for a lease.
- **Sponsor and pay.** Amounts are parsed strictly and bounded, the app must be in the catalog, the Stripe key is restricted, and the portal's own risk model already lists card testing and the redirect check.
- **Telemetry's privacy.** Do Not Track is honored before the rate limiter sees an address; free-text notes never reach the public branch.
- **Pane's Markdown.** Raw HTML becomes text; `javascript:` links are dropped.
- **Workflows.** No `pull_request_target`, actions pinned by SHA, credentials not persisted, write permissions per job.
- **Products.** No product stores user data on a server yet, so there is no database to leak. That will change with Blue Eel's accounts; AR-02 should be closed first.

---

# Action items, in order

| Order | Do | Issue file |
| --- | --- | --- |
| 1 | Immutable releases and a tag ruleset | `infra/issues/release-tags-and-assets-unprotected.md` |
| 2 | Gate verifies who built its binary | Fixed the same day by [PR 1489](https://github.com/jimhillr/monorepo/pull/1489), so no issue file |
| 3 | Take dietary tags off untested recipes; add the check | `cookbook/issues/dietary-tags-contradict-ingredients.md` |
| 4 | Deploy job runs no project code | `deploy/issues/deploy-token-reaches-project-build-code.md` |
| 5 | One deploy token per plane, named Workers | `iam/issues/deploy-token-per-plane.md` |
| 6 | Dependabot rule checks commits and diff | `forge/issues/dependabot-rule-trusts-title-not-commits.md` |
| 7 | Dependabot cooldown | `issues/dependabot-cooldown.md` |
| 8 | A `user-hazard` priority that is picked first | `standards/issues/user-hazard-priority.md` |
| 9 | Reviewer computes labels and tags itself | `forge/issues/auto-review-trusts-agent-editable-labels.md` |
| 10 | Auto-approval pauses on unacknowledged landings | `forge/issues/auto-approval-pauses-when-unacknowledged.md` |
| 11 | Downloads a player can trust | `controlled_chaos/issues/downloads-unverifiable-and-bypass-taught.md` |

---

# Action items, continued

| Order | Do | Issue file |
| --- | --- | --- |
| 12 | Safe temperatures, allergens, a draft mark | `cookbook/issues/safe-temperatures-and-allergens.md` |
| 13 | Decks can't run scripts on pane's origin | `pane/issues/decks-run-scripts-on-pane-origin.md` |
| 14 | A private channel for our own findings | `risk/issues/private-channel-for-unfixed-findings.md` |
| 15 | Harvest and shared files take only what was reviewed | `genai/issues/shared-thread-state-is-unreviewed.md` |
| 16 | Broker `/stop` limited and attributed | `secrets/issues/broker-stop-open-to-any-session.md` |
| 17 | Telemetry: signed deploy events, capped votes | `telemetry/issues/forged-votes-and-deploy-events.md` |
| 18 | Measure and budget Jim's approvals | `standards/issues/approval-load-budget.md` |
| 19 | A budget on dev-plane services | `standards/issues/dev-plane-service-budget.md` |

Items 1 to 6 close the three paths from one misled thread to everything. Items 1 and 3 are each one small PR and could land today.

Every item costs $0 a month now, at 5x and at 100x the projects, except notarizing macOS builds (AR-06, $99 a year, Jim's sign-off). The cost is Jim's attention and credits: about 19 PRs, six of them in the dev plane's credential paths.

---

<!-- _class: lead -->

# One sentence

We built careful locks on every door, then gave every agent thread a key to the locksmith.

Fix AR-01 to AR-03 before adding another approval card.
