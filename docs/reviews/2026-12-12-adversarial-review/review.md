# Adversarial review of the whole repo, 2026-12-12: evidence

The slides are in [deck.md](deck.md). This file holds the diagram Marp
can't draw and, for each finding, where to look to check it yourself.
Figures are from `main` at `4eb2641`.

Nothing here was run against a live system. "Confirmed in code" means the
code and the live settings were read and say what the finding says.

## The main path

The diagram shows how one misled agent thread reaches every secret and
every user along three paths (AR-01, AR-02 and AR-03), and that no step on
any of them needs a person.

```mermaid
flowchart TD
    accTitle: Three paths from one misled agent thread to everything
    accDescr: A misled thread mints an agent token from the broker. With it, it can swap the gate's release binary, open a product pull request the reviewer bot approves, or add a commit to a Dependabot pull request. Each path ends with code running with a key that writes main or deploys every Worker.
    thread["A misled agent thread"]
    token["Agent token: contents, pull requests and issues write"]
    swap["AR-01: replace the chores release asset"]
    product["AR-02: product pull request, approved by the reviewer bot"]
    bump["AR-03: extra commit on a Dependabot pull request"]
    gate["Gate job runs the binary with the key that writes main"]
    deploy["Deploy job builds the project with the deploy token"]
    broker["Dependency code runs inside the broker or the gate"]
    main["Any commit on main, on both forges"]
    workers["Every Worker replaced, every secret read"]
    users["Every site and every user"]
    thread --> token
    token --> swap
    token --> product
    token --> bump
    swap --> gate
    product --> deploy
    bump --> broker
    gate --> main
    deploy --> workers
    broker --> workers
    main --> users
    workers --> users
```

## Where to look

### AR-01. The gate runs a binary any agent token can replace

- [.github/workflows/gate-land.yml](../../../.github/workflows/gate-land.yml),
  step "Get chores, prebuilt": `gh release download "chores-$(git rev-parse
  HEAD:chores)"`, then `sha256sum -c` against a file from the same release,
  then the "Land" step runs it with the lease's push token and
  `GITLAB_GATE_PUSH_TOKEN`.
- [secrets/service/src/github.rs](../../../secrets/service/src/github.rs),
  `agent_token_request`: `contents: write`. GitHub's Releases API needs
  only that permission to create a release and to delete and upload assets.
- Live, read with `gh api repos/jimhillr/monorepo/releases`: the five
  newest `chores-*` releases have `"immutable": false`.
  `gh api repos/jimhillr/monorepo/rulesets` lists three rulesets (`CI`,
  `Main`, `Main history`), all with `"target": "branch"`.
- [forge decision 0006](../../../forge/docs/decisions/0006-prebuilt-ci-tools.md),
  point 5, describes a separate tools repository that was not built.
- The same download is in `all-free-tier-usage.yml` and `all-licenses.yml`.

### AR-02. Auto-approved product code runs with the deploy token

- [forge/reviewer/src/rules.rs](../../../forge/reviewer/src/rules.rs),
  `evaluate_agent` and `is_protected_path`: product plane, 100 files, 1,500
  lines, green checks, green tags. `build.rs`, `Cargo.toml` and a project's
  own `mise.toml` are not protected paths (only the root `mise.toml` is).
- [.github/workflows/mise-projects.yml](../../../.github/workflows/mise-projects.yml),
  the deploy step: `CLOUDFLARE_API_TOKEN` in `env`, then `mise run deploy`.
- [standards/docs/threat.toml](../../../standards/docs/threat.toml):
  `jimhillr-deploy` holds "Pages, Workers Scripts and D1 Write, Account
  Analytics Read, this account only".
- Live, read through the Cloudflare API: nine Workers in the one account,
  with the secret bindings the deck's table lists.
- [.github/workflows/nightly-downloads.yml](../../../.github/workflows/nightly-downloads.yml):
  `ANDROID_KEYSTORE_BASE64` and its password are in the environment of
  `mise run release:android`.

### AR-03. The Dependabot rule trusts the title, not the commits

- [forge/ci/gate/src/dependabot.rs](../../../forge/ci/gate/src/dependabot.rs),
  `check_bumps(title, body, files)`: the bumps come from the title and body.
- [forge/reviewer/src/rules.rs](../../../forge/reviewer/src/rules.rs),
  `evaluate_dependabot`: every plane, no look at commits. Compare
  `evaluate_generated`, which calls `check_commits` and `check_signatures`.
- [forge/ci/gate/src/github.rs](../../../forge/ci/gate/src/github.rs),
  `auto_review_eligible`: the gate makes the same call.
- Today's landings: `gh api "repos/jimhillr/monorepo/commits?sha=main&since=2026-12-12T00:00:00Z&per_page=100"`,
  then count the `Approved-by:` and `Gate:` trailers. 74 landings, 47
  trailers naming `jimhillr`, 27 naming `jimhillr-reviewer-app[bot]`, with
  the bot as `change-reviewer for forge` (5), `pane` (2), `jimhillr` (2),
  `cookbook` (2), `telemetry` (1) and `sponsor` (1).
- [.github/dependabot.yml](../../../.github/dependabot.yml) has no
  `cooldown`.

### AR-04 and AR-05. Cookbook

Run from `cookbook/content/`:

```bash
# Real recipes, and their dietary tags.
grep -L 'Status: placeholder' *.md | wc -l        # 183 drafts
grep -l -E '^Tags:.*gluten-free' $(grep -l 'Status: draft' *.md) | wc -l   # 86
# The examples in the deck.
grep -n -iE 'soy sauce|hoisin|flour|miso' 056373e8-*.md 951612d0-*.md 19616b56-*.md 8f13edeb-*.md 0da80b79-*.md
grep -n -i butter 15940cc9-*.md
grep -n -i honey 6f27823e-*.md
# Poultry, ground meat or pork with no temperature.
grep -c -iE 'allerg' *.md | grep -v ':0' | wc -l   # 0
```

[cookbook/web/src/components/recipe.rs](../../../cookbook/web/src/components/recipe.rs)
shows every tag but the `day-` ones on the recipe page.
[cookbook/docs/content-format.md](../../../cookbook/docs/content-format.md)
defines `draft` as "not yet cooked from this text".

### AR-06. Game downloads

[controlled_chaos/docs/user/README.md](../../../controlled_chaos/docs/user/README.md)
and [controlled_chaos/README.md](../../../controlled_chaos/README.md) link
the release assets and give the quarantine steps.
[controlled_chaos/docs/cost.toml](../../../controlled_chaos/docs/cost.toml)
says the assets are replaced in place.

### AR-07. Priorities

The four issue files are in [cookbook/issues/](../../../cookbook/issues/):
`session-replay-privacy-page-and-consent.md`,
`sign-in-code-reaches-analytics.md`,
`auth0-callbacks-trust-previews-and-localhost.md` and
`posthog-behind-consent.md`. Each has `priority: backlog`.
[standards/docs/issue-management.md](../../../standards/docs/issue-management.md)
defines two priorities.

### AR-08 to AR-10

- AR-08: `BLOCKING_LABELS` and `check_agent_attention` in
  [forge/reviewer/src/rules.rs](../../../forge/reviewer/src/rules.rs); the
  agent token's `issues: write` and `pull_requests: write` in
  [secrets/service/src/github.rs](../../../secrets/service/src/github.rs).
- AR-09: [pane/model/src/acks.rs](../../../pane/model/src/acks.rs),
  `STORAGE_KEY`; [decision 0014](../../../standards/docs/decisions/0014-faster-pr-approvals.md).
- AR-10: `--html` in
  [standards/scripts/review-decks.sh](../../../standards/scripts/review-decks.sh);
  the `/reviews/*` block in
  [pane/web/public/_headers](../../../pane/web/public/_headers); the
  `iframe` in [pane/web/src/main.rs](../../../pane/web/src/main.rs).

### AR-11 to AR-14

- AR-11: [SECURITY.md](../../../SECURITY.md).
- AR-12: the Harvest section of
  [.agents/skills/run-an-actor/SKILL.md](../../../.agents/skills/run-an-actor/SKILL.md).
- AR-13: `stop` and `budget_call` in
  [secrets/service/src/glue.rs](../../../secrets/service/src/glue.rs).
- AR-14: [telemetry/src/lib.rs](../../../telemetry/src/lib.rs) and
  [telemetry/src/event.rs](../../../telemetry/src/event.rs).

### AR-15 and AR-16

The landing counts are from the GitHub commits API, as under AR-03. The
line counts are `git ls-files <project> | grep '\.rs$' | xargs cat | wc -l`
(and `\.md$`), summed by the `plane` in each project's `docs/project.toml`.
