# Tech radar

The tech radar lists every technology, technique and vendor this monorepo has
an opinion on: what is approved, what is under evaluation, what to avoid, and
which projects show each one in use. It follows Thoughtworks'
[Technology Radar](https://www.thoughtworks.com/radar) and their advice on
[building your own](https://www.thoughtworks.com/insights/blog/build-your-own-technology-radar)
and on [an enterprise radar](https://www.thoughtworks.com/insights/blog/technology-strategy/how-to-create-your-enterprise-technology-radar).

The data lives in [`standards/radar/radar.json`](../radar/radar.json). The
tables below are generated from it, so edit the JSON, never the tables.

## Rings

Each entry (a "blip") sits in one ring. Thoughtworks' rings, with what they
mean here:

| Ring | Thoughtworks | Here |
| --- | --- | --- |
| **Adopt** | Safe default, "as close to a no brainer as possible". | Approved, and the default for its job. Use it without asking. |
| **Trial** | Shown to work on real project work in certain circumstances. | Approved for limited use: an exception with conditions (RapidAPI on its free plan, inkwell for compilers), or chosen but not yet rolled out (PostHog, D1). Use it within its conditions. |
| **Assess** | Worth exploring to see how it would affect you. | Under evaluation: an open decision record or PR, or named in the standards but never tried. Don't use it in a project until it moves in. |
| **Hold** | Don't start anything new with it. | Rejected, replaced or unsafe to build on. Existing use may stay; new use needs a decision record. |

Every Assess blip links the PR or decision that evaluates it. A vendor moves
into Adopt or Trial only with Jim's sign-off, as the vendor rule in
[AGENTS.md](../../AGENTS.md) says.

## Selection criteria

When choosing between options, in this order:

1. **Cost.** Cost always wins. Every blip has a monthly budget, and it is
   $0 (free plans and open source, [free-tiers.md](free-tiers.md)) unless
   Jim sets one. Today only Claude Code has one: $125 a month (Jim,
   2026-12-23). Raising a budget or giving a blip a new one is Jim's
   decision, so a PR that does is labelled `needs-human`.
2. **Well supported by Claude.** Claude Code is our AI coding platform, so
   prefer technologies Claude knows well and vendors that have a Claude Code
   plugin or an MCP server (Jim, 2026-11-26). We enable those integrations
   **read-only**, to give Claude context (logs, analytics, schemas,
   settings); changes still go through the repo, its workflows and PRs. The
   "Claude support" column below says what exists for each blip.
3. **Fewest vendors.** Reach for an approved vendor first; any other needs
   Jim's sign-off ([AGENTS.md](../../AGENTS.md)).

## Quadrants

The four Thoughtworks quadrants, kept stable so change stays visible:

- **Techniques:** how we work and structure software (processes, policies,
  conventions).
- **Tools:** tools we develop, test and run the repo with.
- **Platforms:** what software runs on or talks to: hosting, databases and
  every outside vendor.
- **Languages & Frameworks:** languages, frameworks and libraries.

## Fields

Each blip in `radar.json` has the five columns Thoughtworks'
[Build Your Own Radar](https://www.thoughtworks.com/radar/byor) tool reads,
plus five of ours:

| Field | Meaning |
| --- | --- |
| `name` | The specific technology, not a broad category. |
| `ring` | `Adopt`, `Trial`, `Assess` or `Hold`. |
| `quadrant` | `Techniques`, `Tools`, `Platforms` or `Languages & Frameworks`. |
| `isNew` | `"TRUE"` if the blip was added or moved in the last refresh, else `"FALSE"`. Shown as "(new)" below. |
| `description` | A sentence or two on why it sits where it does, and any conditions. |
| `kind` | `vendor` for an outside service with an account, else `technology`. |
| `exemplars` | Repo paths of the projects to copy from (for a Hold blip, where it still lives). Empty means no project uses it yet; the first that does becomes its exemplar. |
| `sources` | Repo paths or URLs of the rules, decisions and PRs behind the placement. |
| `claude` | The Claude Code plugin or MCP server for it, if any (empty when none is known). |
| `budget` | The most we spend on it a month, in US dollars. `0` means free plans and open source only. |
| `billing` | Vendors only: how its billing is checked (Jim, 2026-11-27: "the billing check should check every vendor in the tech radar"). `api` names the checks [billing-check.sh](../scripts/billing-check.sh) runs weekly with a read-only credential, `human` is the `standards/settings.toml` id Jim checks (or `""`), and `note` says why. An Adopt or Trial vendor needs at least one of them; one with no account says so in `note`. |

To see it as a picture, give the file's raw GitHub URL to the BYOR tool, or
render it in pane later. The hosted BYOR tool now only accepts its own outer
ring name, "Caution", so map Hold to Caution there, or self-host
[build-your-own-radar](https://github.com/thoughtworks/build-your-own-radar),
which keeps custom names.

## Changing the radar

- **Any PR that adds, approves, rejects or drops a technology or vendor
  updates `radar.json` in the same PR**, then runs
  `bash standards/scripts/radar.sh render`. That includes a decision record
  that changes a ring, and a project that becomes the first user (the
  exemplar) of a blip.
- `mise run ci` in `standards` runs `radar.sh check`: valid rings, quadrants
  and fields, unique names, exemplar and source paths that exist, a source
  for every Assess blip, a billing check for every approved vendor
  (RAD-007), and tables that match the JSON. A vendor that moves into Trial
  or Adopt gets its `billing` check in the same PR: an API check in
  `billing-check.sh` where its API allows, otherwise a settings check.
- **Refresh it twice a year** (Thoughtworks says at least once a year, twice
  is better): set `isNew` to `"FALSE"` on blips that didn't move, move blips
  whose evaluation finished, and drop Hold blips nobody has needed for a year.
  Pending changes this edition knows about are noted in the blips themselves.

## The radar

First edition: 2026-11-26.

<!-- radar:start (generated by standards/scripts/radar.sh render; edit radar.json instead) -->

Total budget: **$125 a month** (Claude Code $125). Everything else is $0: free plans and open source.

### Techniques

| Blip | Ring | Kind | Budget a month | Exemplar projects | Why | Claude support | Sources |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Agent Skills (new) | Adopt | technology | $0 | [.agents/skills](../../.agents/skills) | Repeatable agent procedures as skills in .agents/skills, validated on every PR, so the repo runs without a local clone. | Native to Claude Code: skills in .claude/skills load automatically. | [AGENTS.md](../../AGENTS.md) |
| Decision records in the repo (new) | Adopt | technology | $0 | [standards](../../standards), [bear_down](../../bear_down) | Plans, decisions and retros are Markdown committed next to what they are about, never chat or hosted docs. | - | [README.md](../../standards/docs/decisions/README.md), [AGENTS.md](../../AGENTS.md) |
| Draft-first PRs with an agent merge rule (new) | Adopt | technology | $0 | none yet | PRs open as drafts, go ready only when green, and any agent may squash-merge a mergeable, approved PR. PR triage drives every PR to closure. | - | [pull-requests.md](../../standards/docs/pull-requests.md) |
| Fewest vendors, cost first (new) | Adopt | technology | $0 | none yet | Reach for GitHub, Cloudflare and Squarespace first. Any other vendor needs Jim's sign-off in a decision record, unless it is clearly cheaper. | - | [AGENTS.md](../../AGENTS.md) |
| Files before databases (new) | Adopt | technology | $0 | none yet | Keep data and results as committed Markdown, JSON, JSON Lines, CSV or TOML; when real queries are needed, commit a SQLite .sql dump read with rusqlite; a hosted database (D1) is the last resort (AGENTS.md, decision 0004). | - | [AGENTS.md](../../AGENTS.md), [0004-database-engine.md](../../standards/docs/decisions/0004-database-engine.md) |
| Free tiers only (new) | Adopt | technology | $0 | [standards](../../standards) | Every service runs on its free plan; when a limit is near, stop rather than pay. Anything automation creates on demand goes through the free-tiers guard. | - | [free-tiers.md](../../standards/docs/free-tiers.md), [AGENTS.md](../../AGENTS.md) |
| Nightly CI and CD (new) | Adopt | technology | $0 | [.github/workflows](../../.github/workflows) | Every project runs CI every night, and every deployable project redeploys the latest main that passed, so drift shows up within a day. | - | [0001-deploy-feedback-loop.md](../../standards/docs/decisions/0001-deploy-feedback-loop.md) |
| One file per issue (new) | Adopt | technology | $0 | [cookbook](../../cookbook), [pane](../../pane) | Each TODO or FIX is one Markdown file with front matter in an issues/ folder (root or project), instead of GitHub issues or shared ISSUES.md lists, so parallel PRs don't conflict; tasks only a person can do go in issues/human/ (decisions 0002 and 0006). The list is generated by mise run //:issues. | - | [issue-management.md](../../standards/docs/issue-management.md), [0002-human-issues.md](../../standards/docs/decisions/0002-human-issues.md), [0006-one-file-per-issue.md](../../standards/docs/decisions/0006-one-file-per-issue.md) |
| Shared design tokens (design_system) (new) | Adopt | technology | $0 | [pane/web](../../pane/web) | One TOML source of colour, type and spacing tokens for six themes (earthy, airy, professional, colorful, gamey, stadium) in light, dark and accessible modes, plus custom app themes such as bear_down's Bears theme, generated as CSS custom properties for web apps and Rust constants for Bevy games, with WCAG contrast checked in CI. In use by pane/web (professional theme) since 2026-11-26; the other apps follow the plan's adoption order. | - | [2026-11-design-system.md](../../design_system/docs/plans/2026-11-design-system.md), [PR 657](https://github.com/jimhillr/monorepo/pull/657), [README.md](../../design_system/README.md) |
| Edge flags (Workers KV and Cloudflare Access) (new) | Trial | technology | $0 | [jimhillr](../../jimhillr), [auth_sdk](../../auth_sdk) | How we turn an unreleased feature on for Jim alone on a live site, then for everyone, with no git (Jim chose it 2026-12-12). A Rust Worker in front of a prerendered site reads each flag (off, preview, on) from the site's Workers KV namespace and removes flagged parts of the page unless the flag is on, or preview and the visitor is signed in through Cloudflare Access. The shared crate is auth_sdk/edge_flags; the jimhillr site (jimhillr/www_worker) uses it first, and Jim's personal site still leaves unreleased parts out of its public build until it moves too. Per-user modes for signed-in apps still follow decision 0018's flags Worker. | Cloudflare plugin (workers-best-practices and wrangler skills). | [0018-feature-flags.md](../../standards/docs/decisions/0018-feature-flags.md), [README.md](../../auth_sdk/edge_flags/README.md) |
| Infrastructure as code synthesized from Rust (new) | Trial | technology | $0 | [infra](../../infra) | Accepted in decision 0007 (Jim, 2026-11-26): Rust constructs write committed Terraform JSON (*.tf.json), PR CI plans it, and main applies the saved plan, so generation and apply are decoupled. Dashboard settings move into code when a provider covers them; drift is checked weekly. Trial since phase 1 applied (2026-11-28); the guide is standards/docs/infra.md. | - | [0007-infrastructure-as-code.md](../../standards/docs/decisions/0007-infrastructure-as-code.md), [infra.md](../../standards/docs/infra.md) |
| Preview deploys and recorded smoke UAT (new) | Trial | technology | $0 | [cookbook/web](../../cookbook/web) | A preview per PR and @smoke Playwright tests recorded against previews and production, linked from the PR. Accepted in decision 0001; rollout under way. | - | [0001-deploy-feedback-loop.md](../../standards/docs/decisions/0001-deploy-feedback-loop.md), [2026-11-deploy-feedback.md](../../standards/docs/plans/2026-11-deploy-feedback.md) |
| Eval engine for product requirements (new) | Assess | technology | $0 | none yet | Proposed in decision 0003: requirements with stable IDs, evals tied to each, verdicts computed after CI, CD, chaos runs and observation, plus in-app feedback from Jim. Results stay in committed files. | - | [PR 612](https://github.com/jimhillr/monorepo/pull/612) |
| Shell scripts | Hold | technology | $0 | [standards](../../standards) | The standards say to script in Rust, not shell. The repo scripts in standards/scripts are the existing exception; don't add shell scripts to projects. | - | [README.md](../../standards/docs/README.md) |

### Tools

| Blip | Ring | Kind | Budget a month | Exemplar projects | Why | Claude support | Sources |
| --- | --- | --- | --- | --- | --- | --- | --- |
| cargo-deny (new) | Adopt | technology | $0 | [standards](../../standards) | RustSec advisories and crate sources for every Cargo.lock (SEC-003), as warnings: in the hooks and PR CI where a lockfile changed, and nightly over all of them. Pinned in standards/scripts/deps-check.sh; config in standards/deny.toml. Licence checks come later. | - | [security.md](../../standards/docs/security.md), [deny.toml](../../standards/deny.toml) |
| cargo-llvm-cov (new) | Adopt | technology | $0 | [standards](../../standards) | Line coverage of every Rust project each night (COV-001, a failure under 85% outside the `standards/coverage.toml` baseline), stored on the coverage-results branch with the README badge (Jim, 2026-11-27). Pinned in standards/scripts/coverage.sh. | - | [testing.md](../../standards/docs/testing.md) |
| Claude Code (new) | Adopt | vendor | $125 | [.agents/skills](../../.agents/skills) | Our AI coding platform (Jim, 2026-11-26): agents work the issues/ backlog, open and triage PRs, and run the scheduled reviews and digests. Its support shapes other choices: prefer technologies and vendors Claude knows well or that have a Claude plugin or MCP server we can enable read-only. The one paid service: budget $125 a month (Jim, 2026-12-23; $25 from 2026-11-26). | It is Claude. Skills, plugins and MCP servers extend it. | [AGENTS.md](../../AGENTS.md), [CLAUDE.md](../../CLAUDE.md) |
| criterion | Adopt | technology | $0 | none yet | Benchmarks and regression reports. No project uses it yet. | - | [README.md](../../standards/docs/README.md) |
| cross | Adopt | technology | $0 | none yet | Always use it for cross compilation. No project uses it yet. | - | [README.md](../../standards/docs/README.md) |
| gitleaks (new) | Adopt | technology | $0 | [standards](../../standards) | Secret scanning (SEC-001): the staged diff in pre-commit, the pushed commits in pre-push, the PR's commits in PR CI and the whole history weekly. Pinned in standards/scripts/secrets-check.sh; our rules in .gitleaks.toml. | - | [security.md](../../standards/docs/security.md), [2026-11-threat-check.md](../../risk/docs/plans/2026-11-threat-check.md) |
| Kani (new) | Adopt | technology | $0 | [pay](../../pay), [auth_sdk](../../auth_sdk) | Bounded model checker for Rust (MIT OR Apache-2.0): harnesses prove a property for every input up to a bound. Our formal verification tool (decision 0049); risk-critical crates keep at least 5% of their functions under proof. | - | [formal-verification.md](../../standards/docs/formal-verification.md), [0049-formal-verification-with-kani.md](../../standards/docs/decisions/0049-formal-verification-with-kani.md) |
| lefthook (new) | Adopt | technology | $0 | [standards](../../standards) | Git hooks that run the audit and each affected project's CI before every commit and push. Making them work in cloud sandboxes is an open TODO. | - | [git-hooks.md](../../standards/docs/git-hooks.md), [issues](../../standards/issues) |
| Marp (new) | Adopt | technology | $0 | [docs/reviews](../../docs/reviews) | Slide decks written in Markdown, used for the weekly deep project reviews. | - | [SKILL.md](../../.agents/skills/deep-project-review/SKILL.md) |
| Mermaid (new) | Adopt | technology | $0 | [luggage](../../luggage) | The default for every diagram in docs: Mermaid code blocks in the Markdown they explain, which GitHub, GitLab and Forgejo all render natively, and which agents write and reviewers diff as text (diagrams.md, DIA-101). | - | [diagrams.md](../../standards/docs/diagrams.md) |
| mise (new) | Adopt | technology | $0 | [standards](../../standards), [cookbook](../../cookbook) | The task runner and tool installer for every project: the same ci, fix, build, test, dev, release and deploy tasks everywhere, from shared files in standards/tasks. | - | [mise.md](../../standards/docs/mise.md), [2026-11-cast-to-mise.md](../../jimhillr/docs/plans/2026-11-cast-to-mise.md) |
| Playwright | Adopt | technology | $0 | [bear_down/web](../../bear_down/web), [sparkhill/blue_eel](../../sparkhill/blue_eel), [cookbook/web](../../cookbook/web), [cahokia/web](../../cahokia/web), [pane/web](../../pane/web), [sparkhill/website](../../sparkhill/website) | Browser tests for what needs a browser (layout, pointer and touch, axe, the content security policy, flows across the Worker), and the recorded smoke UAT (screenshots, video, trace) that decision 0001 makes the default evidence on PRs. Decision 0053 keeps it for what the Rust drivers can't do yet (axe scans, the report, the demo recorder; E2E-009) and moves render-only checks to Rust tests. | Playwright MCP server (Microsoft). | [0001-deploy-feedback-loop.md](../../standards/docs/decisions/0001-deploy-feedback-loop.md), [0053-e2e-ui-testing.md](../../standards/docs/decisions/0053-e2e-ui-testing.md) |
| samply | Adopt | technology | $0 | none yet | The profiler. No project uses it yet. | - | [README.md](../../standards/docs/README.md) |
| typos (new) | Adopt | technology | $0 | [standards](../../standards) | Spell check in American English (SPL rules): `chores spelling` runs it in the audit, so in the git hooks and PR CI. Pinned in chores/src/spelling/typos.rs; config in .typos.toml, project words in <project>/docs/spelling.toml. | - | [spelling.md](../../standards/docs/spelling.md) |
| zizmor (new) | Adopt | technology | $0 | [standards](../../standards) | GitHub Actions workflow audit (SEC-005), as warnings: in the hooks and PR CI (Workflow audit) where a workflow changed, and daily over all of them on the job runner. Offline. Pinned in standards/scripts/workflows-check.sh; ignores in .github/zizmor.yml. | - | [security.md](../../standards/docs/security.md), [zizmor.yml](../../.github/zizmor.yml) |
| cargo-apk (new) | Trial | technology | $0 | [controlled_chaos](../../controlled_chaos) | Packages Bevy games as Android APKs for playtesting (release:android). Unmaintained upstream but still what Bevy 0.14's NativeActivity build supports; cross can't make an APK. Revisit (xbuild or Gradle with GameActivity) when Bevy is upgraded. | - | [mise.md](../../standards/docs/mise.md), [bevy-release.sh](../../standards/scripts/bevy-release.sh) |
| Excalidraw (new) | Trial | technology | $0 | none yet | Only for pictures Mermaid can't draw (screen sketches, freeform concepts), exported as SVG with the scene embedded so the image is its own source (DIA-301). | - | [diagrams.md](../../standards/docs/diagrams.md) |
| Kokoro text-to-speech (new) | Trial | technology | $0 | [docs/reviews](../../docs/reviews) | Open-weight voice (kokoro-onnx, Apache 2.0) that narrates the review deck demo videos, run locally with ffmpeg and Playwright's video recording. Brings Python in for that one script only. Decision 0025 (proposed). | - | [0025-review-deck-demo-videos.md](../../standards/docs/decisions/0025-review-deck-demo-videos.md), [link](https://github.com/thewh1teagle/kokoro-onnx) |
| OpenTofu (new) | Trial | technology | $0 | [infra](../../infra) | Accepted in decision 0007 (Jim, 2026-11-26) as the IaC engine: plans and applies the Terraform JSON the infra crate synthesizes, with built-in state encryption and no account. Trial since phase 1 applied (the auth0 stack plans no changes on main, 2026-11-28); the guide is standards/docs/infra.md. | OpenTofu MCP server (registry and resource docs) and HashiCorp's Terraform MCP server, read-only. | [0007-infrastructure-as-code.md](../../standards/docs/decisions/0007-infrastructure-as-code.md), [infra.md](../../standards/docs/infra.md) |
| Playwright on a system browser | Trial | technology | $0 | [bear_down/web](../../bear_down/web), [sparkhill/blue_eel](../../sparkhill/blue_eel) | Decision 0005 chose launching Chromium tests on a browser the machine already has. Built as PLAYWRIGHT_CHROMIUM_PATH in each playwright.config.ts and a browser cache in CI, so sandboxes run the Chromium tests without Playwright's download. | Playwright MCP server (Microsoft). | [0005-browser-testing.md](../../standards/docs/decisions/0005-browser-testing.md), [dioxus-web.toml](../../standards/tasks/dioxus-web.toml) |
| playwright-rs (new) | Trial | technology | $0 | none yet | Rust bindings to the real Playwright server (all three engines, routing, tracing), pre-1.0. Drives Playwright's server on Node (its own download, or the one npm installed), and has no test runner or report. Used only where Skyvern's rustwright lacks a feature (E2E-009): network stubs, the clock, device and touch emulation, Firefox and WebKit, traces. Its trial ported a spec 6 of 6; the Bear Down pilot passed 16 of 16 and stopped, since the move isn't worth it yet (decision 0053). | - | [0053-e2e-ui-testing.md](../../standards/docs/decisions/0053-e2e-ui-testing.md), [link](https://github.com/padamson/playwright-rust) |
| Rustwright (Skyvern) (new) | Trial | technology | $0 | none yet | A Rust rewrite of Playwright for Chromium, built for AI agents. Its Rust crate (0.3.2, alpha) has no role locators, network stubs, fake clock, recording or test runner, no Firefox or WebKit, and reports to PostHog on launch by default. The first-choice Rust browser driver (E2E-009, Jim, 2026-12-21), always with DISABLE_TELEMETRY=1 and DO_NOT_TRACK=1 (E2E-008); alpha is fine for this. Re-reviewed every 30 days. Never rsasaki0109's rustwright. | - | [testing.md](../../standards/docs/testing.md), [link](https://github.com/Skyvern-AI/rustwright) |
| trycmd and vhs (new) | Trial | technology | $0 | none yet | Transcript tests for CLIs, and terminal recordings for PRs that change CLI output. Chosen in decision 0001; rollout not started. | - | [0001-deploy-feedback-loop.md](../../standards/docs/decisions/0001-deploy-feedback-loop.md) |
| wasm-bindgen (new) | Trial | technology | $0 | [controlled_chaos](../../controlled_chaos) | Builds the web (WebAssembly) version of Bevy games for Cloudflare Pages, through the bevy-game release:web task. The CLI version must match wasm-bindgen in the game's Cargo.lock. | - | [mise.md](../../standards/docs/mise.md), [bevy-release.sh](../../standards/scripts/bevy-release.sh) |
| Lighthouse CI (new) | Assess | technology | $0 | none yet | Proposed in decision 0028: @lhci/cli (pinned) runs Lighthouse's performance, SEO, accessibility and Agentic Browsing audits in GitHub Actions on the runner's Chrome, on each site's build in PR CI and on the live site after deploy, with assertions per site (standards/docs/web.md). Reports stay as Actions artifacts, never temporary-public-storage. PageSpeed Insights API, Unlighthouse, sitespeed.io and Cloudflare Observatory were compared. | - | [0028-web-checks.md](../../standards/docs/decisions/0028-web-checks.md), [web.md](../../standards/docs/web.md), [link](https://github.com/GoogleChrome/lighthouse-ci) |
| oha (new) | Assess | technology | $0 | none yet | Chosen by Jim (2026-11-29) in performance decision 0002: a Rust HTTP load generator (MIT), pinned through mise, that the evals CLI's load eval kind runs against a Worker on the runner (wrangler dev --local with a seeded local D1), never against Cloudflare. Budgets live in evals.toml (performance/docs/rules.md). k6, Goose, Artillery, Locust and hosted load services were compared. | - | [0002-performance-testing.md](../../performance/docs/decisions/0002-performance-testing.md), [rules.md](../../performance/docs/rules.md), [link](https://github.com/hatoo/oha) |
| Cast (new) | Hold | technology | $0 | none yet | The old monorepo CLI, replaced by mise and removed. Don't restore it or its project templates. | - | [2026-11-cast-to-mise.md](../../jimhillr/docs/plans/2026-11-cast-to-mise.md), [AGENTS.md](../../AGENTS.md) |
| D2 (new) | Hold | technology | $0 | none yet | Text diagrams with better layout than Mermaid, but no forge renders it natively; it needs a Kroki server or a render step with committed images (diagrams.md). | - | [diagrams.md](../../standards/docs/diagrams.md) |
| Graphviz (new) | Hold | technology | $0 | none yet | DOT graphs; no forge renders them in Markdown, so they need a render step and committed images (diagrams.md). | - | [diagrams.md](../../standards/docs/diagrams.md) |
| k6 (new) | Hold | technology | $0 | none yet | Compared in performance decision 0002 and not chosen: its tests are JavaScript (against the repo's languages rule), it is AGPL-3.0 and its thresholds would duplicate the eval engine's budgets. The fallback if a Worker ever needs a scripted multi-step load flow that oha can't express. Grafana Cloud k6 is a separate vendor and not approved. | - | [0002-performance-testing.md](../../performance/docs/decisions/0002-performance-testing.md), [link](https://github.com/grafana/k6) |
| PlantUML (new) | Hold | technology | $0 | none yet | Text diagrams with many types, but only GitLab can render it, and only with a PlantUML or Kroki server enabled; Java to run (diagrams.md). | - | [diagrams.md](../../standards/docs/diagrams.md) |
| Pulumi (new) | Hold | vendor | $0 | none yet | No Rust SDK, and its state service is a new vendor. Compared in decision 0007 and not chosen. | Pulumi MCP server. | [0007-infrastructure-as-code.md](../../standards/docs/decisions/0007-infrastructure-as-code.md) |

### Platforms

| Blip | Ring | Kind | Budget a month | Exemplar projects | Why | Claude support | Sources |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Auth0 (new) | Adopt | vendor | $0 | [auth_sdk](../../auth_sdk), [cookbook/web](../../cookbook/web), [cahokia/web](../../cahokia/web) | Approved exception, free plan. Always use it for sign-in (CIAM). Tests use mocks, never real tokens. | Official Auth0 MCP server. | [AGENTS.md](../../AGENTS.md), [README.md](../../standards/docs/README.md), [free-tiers.md](../../standards/docs/free-tiers.md) |
| Cloudflare DNS (new) | Adopt | vendor | $0 | [infra](../../infra) | Approved vendor. Authoritative DNS for our zones (jimhillr.com first) on the Free plan, with Single Redirects and zone TLS settings. Records, redirects and settings are code in the infra cloudflare stack, never set in the dashboard. | Cloudflare MCP servers (Claude connector directory) and the Cloudflare Claude Code plugin. | [0001-domain-registrar.md](../../infra/docs/decisions/0001-domain-registrar.md), [0031-jimhillr-com.md](../../standards/docs/decisions/0031-jimhillr-com.md) |
| Cloudflare Pages | Adopt | vendor | $0 | [cookbook/cloudflare](../../cookbook/cloudflare), [cahokia/cloudflare](../../cahokia/cloudflare), [controlled_chaos](../../controlled_chaos) | Approved vendor. Hosts the static web apps, deployed with wrangler pages deploy (direct upload, no Pages builds). New projects are created only through free-tiers.sh. | Cloudflare MCP servers (Claude connector directory) and the Cloudflare Claude Code plugin with Workers, Wrangler and D1 skills. | [AGENTS.md](../../AGENTS.md), [free-tiers.md](../../standards/docs/free-tiers.md) |
| GitHub (Actions, Dependabot, CodeQL) | Adopt | vendor | $0 | [.github/workflows](../../.github/workflows), [jimhillr/workflow_tests](../../jimhillr/workflow_tests), [infra/src/stacks/github.rs](../../infra/src/stacks/github.rs) | Approved vendor. Hosts the repo and runs all CI, CD, nightly runs and maintenance workflows on standard runners, which are free on this public repo. | Official GitHub MCP server, which has a read-only mode; Claude Code's own GitHub integration. | [AGENTS.md](../../AGENTS.md), [free-tiers.md](../../standards/docs/free-tiers.md) |
| Squarespace (new) | Adopt | vendor | $0 | none yet | Approved vendor. Jim's existing account; no automation or project in the repo uses it. | - | [AGENTS.md](../../AGENTS.md), [free-tiers.md](../../standards/docs/free-tiers.md) |
| BALLDONTLIE (new) | Trial | vendor | $0 | [bear_down](../../bear_down) | Live NFL scores for Bear Down on the free plan (5 requests a minute, no card), signed off by Jim on 2026-12-12 after its terms were read: display allowed with no credit, never resold as a sports-data API. One Durable Object polls it every 15 seconds in game windows. | - | [0015-live-data-apart-from-the-simulation.md](../../bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md) |
| Cloudflare D1 (new) | Trial | vendor | $0 | [tofu_state](../../tofu_state) | The hosted database (decision 0004, Jim 2026-11-26), used only when a deployed service must write data at runtime, until a need comes up that it can't meet. Part of an approved vendor, Free plan only. First used by tofu_state for OpenTofu state (decision 0009). | Cloudflare MCP servers (Claude connector directory) and the Cloudflare Claude Code plugin with Workers, Wrangler and D1 skills. | [0004-database-engine.md](../../standards/docs/decisions/0004-database-engine.md), [0009-opentofu-state-http-backend.md](../../standards/docs/decisions/0009-opentofu-state-http-backend.md) |
| Cloudflare R2 (new) | Trial | vendor | $0 | none yet | Approved for build artifacts, prebuilt tools, and game downloads within the 10 GB free allowance (5 GB budget, 5 buckets; decision 0047). | Cloudflare MCP servers (Claude connector directory) and the Cloudflare Claude Code plugin with Workers, Wrangler and D1 skills. | [0047-cloudflare-r2-artifacts.md](../../standards/docs/decisions/0047-cloudflare-r2-artifacts.md), [free-tiers.md](../../standards/docs/free-tiers.md) |
| Cloudflare Turnstile (new) | Trial | vendor | $0 | [bear_down/live](../../bear_down/live), [pay/gate](../../pay/gate) | Part of the approved Cloudflare account, free plan (20 widgets, unlimited checks). First used by Bear Down (cost decision 0005): an invisible widget proves a browser on the product's own site before its API Worker mints a 15-minute site pass (pay_gate). Widgets are made by Infra Mint (turnstile-widget), never OpenTofu, so the secret stays out of state. No ephemeral IDs, and siteverify is sent no IP address. | Cloudflare MCP servers and the Cloudflare Claude Code plugin (turnstile-spin skill). | [0005-product-api-access-and-endpoint-revenue.md](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md), [turnstile-widgets.md](../../standards/docs/runbooks/turnstile-widgets.md) |
| Cloudflare Workers (new) | Trial | vendor | $0 | [pane/cloudflare](../../pane/cloudflare), [telemetry](../../telemetry), [tofu_state](../../tofu_state) | Approved vendor, Free plan only. Written in Rust with workers-rs: tofu_state is OpenTofu's http state backend (decision 0009), telemetry takes events into Analytics Engine with a rate-limit binding (decision 0001), and pane/cloudflare serves pane's Dioxus build as Workers static assets and runs Rust only for /api/* (standards/tasks/cloudflare-worker-assets.toml). Web Analytics is planned. Workers are created only through free-tiers.sh worker. | Cloudflare MCP servers (Claude connector directory) and the Cloudflare Claude Code plugin with Workers, Wrangler and D1 skills. | [0001-deploy-feedback-loop.md](../../standards/docs/decisions/0001-deploy-feedback-loop.md), [0009-opentofu-state-http-backend.md](../../standards/docs/decisions/0009-opentofu-state-http-backend.md), [README.md](../../telemetry/README.md) |
| Distroless static base image (gcr.io/distroless/static-debian13) (new) | Trial | technology | $0 | none yet | The base for every container image (decision 0050, IMG-001): about 2 MB, CA roots, tzdata and a nonroot user, no shell, package manager or libc. Apache-2.0, pulled with no account, pinned by digest and bumped by Dependabot. First user: Bear Down's odds compute Container. | - | [0050-container-images.md](../../standards/docs/decisions/0050-container-images.md), [containers.md](../../standards/docs/containers.md) |
| Porkbun (new) | Trial | vendor | $0 | none yet | Domain registrar for jimhillr.com (infra decision 0001): at-cost-plus pricing, any nameservers, a full API and an OpenTofu provider. Domain renewals only. | - | [0001-domain-registrar.md](../../infra/docs/decisions/0001-domain-registrar.md) |
| PostHog (new) | Trial | vendor | $0 | [cookbook/web](../../cookbook/web) | Approved exception, free tier, for one job: real-user session replay (and game events) on production sites, with all text input masked. First used in cookbook (2026-11-27), loaded only on the production host. | PostHog MCP connector in the Claude directory. | [0001-deploy-feedback-loop.md](../../standards/docs/decisions/0001-deploy-feedback-loop.md), [AGENTS.md](../../AGENTS.md) |
| RapidAPI (Zillow data) (new) | Trial | vendor | $0 | [homer](../../homer) | Approved exception for homer only, and only on its free plan. It must never cost money: no paid plan and no scheduled runs. | - | [AGENTS.md](../../AGENTS.md) |
| Stripe (new) | Trial | vendor | $0 | [cost](../../cost) | Approved 2026-12-06 (cost decision 0001) as the first payment seat for the shared-plane sponsorship portal: hosted Checkout only, so card data never touches us, and restricted keys that can not refund or pay out. 2.9% + 30 cents a US card, no monthly fee, no card on file. People sponsor an app they use: support for a service provided, which Stripe allows; never called a donation (Stripe takes those only for charities). | Stripe MCP server and the official Terraform provider stripe/stripe; no SDK in our code (a thin Rust client in the pay project). | [0001-sponsorship-portal-and-payments.md](../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md), [2026-12-sponsorship-portal.md](../../cost/docs/plans/2026-12-sponsorship-portal.md) |
| Chainguard static base image (cgr.dev/chainguard/static) (new) | Assess | technology | $0 | none yet | The second seat for container bases (decision 0050): the same shape on Wolfi, rebuilt daily. Its free tier serves only latest (digest pins still work) and its free catalog shrank in 2023 and 2024, so it stays designed and unused unless distroless can't be pulled. | - | [0050-container-images.md](../../standards/docs/decisions/0050-container-images.md), [containers.md](../../standards/docs/containers.md) |
| Cloudflare Flagship (new) | Assess | technology | $0 | none yet | Cloudflare's feature flag service, in public beta with pricing after GA not announced, and no workers-rs binding. The second SaaS seat for edge flags, looked at again at GA; until then decision 0018 keeps flag states in Workers KV (edge flags) and per-user modes in our own flags Worker. | Cloudflare plugin (flagship skill) and the Cloudflare MCP server. | [0018-feature-flags.md](../../standards/docs/decisions/0018-feature-flags.md) |
| Cloudflare Monitors and Notifications (new) | Assess | vendor | $0 | none yet | Cloudflare's alerting: email and webhook notifications are free on every plan (PagerDuty destinations need Business); Monitors (SQL alerts on Workers events, beta) are checked for the Free plan in operate decision 0002 phase 1. Same account as Workers. | Cloudflare MCP servers. | [0002-observability.md](../../operate/docs/decisions/0002-observability.md) |
| Neon (new) | Assess | vendor | $0 | none yet | Hosted Postgres with per-PR branches and scale to zero. Decision 0004 chose D1 first; Neon is revisited only if a need comes up that D1 can't meet. Not an approved vendor. | Neon MCP connector in the Claude directory. | [0004-database-engine.md](../../standards/docs/decisions/0004-database-engine.md) |
| ntfy.sh and Pushover (new) | Assess | vendor | $0 | none yet | Other pagers considered in operate decision 0002. ntfy.sh is free but best effort, and its terms rule out being the main alert path for critical systems; Pushover is the best one-person pager but costs $4.99 once per platform, which needs Jim to raise a budget. | - | [0002-observability.md](../../operate/docs/decisions/0002-observability.md) |
| PagerDuty (new) | Assess | vendor | $0 | none yet | Recommended as the pager in operate decision 0002 (free plan: 5 users, app push, 100 SMS and phone calls a month, Events API v2, Terraform provider), but Jim chose GitHub Mobile to add no vendor. First to revisit if a page is missed. | Official PagerDuty MCP server. | [0002-observability.md](../../operate/docs/decisions/0002-observability.md) |
| SpacetimeDB | Assess | technology | $0 | none yet | Named in the standards README for real-time stateful sync, but no project has tried it. | - | [README.md](../../standards/docs/README.md) |
| Watchdog Worker and alert rules as code (new) | Assess | technology | $0 | none yet | Chosen in operate decision 0002, not built yet: one Rust Worker in the operate project, on a Cron Trigger, checks every production URL and error spikes every 5 minutes and opens or closes a GitHub incident issue that pushes to Jim's phone through GitHub Mobile. Rules live in the repo. | - | [0002-observability.md](../../operate/docs/decisions/0002-observability.md) |
| Cloudflare Markdown for Agents (new) | Hold | technology | $0 | none yet | Cloudflare converts HTML to Markdown for clients that ask for text/markdown, but only on Pro plans and up and only for zones, so not for our free *.pages.dev sites. We build our own .md copies instead (web.md WEB-203). | - | [0028-web-checks.md](../../standards/docs/decisions/0028-web-checks.md), [web.md](../../standards/docs/web.md), [link](https://developers.cloudflare.com/fundamentals/reference/markdown-for-agents/) |
| Crossplane (new) | Hold | technology | $0 | none yet | Needs an always-on Kubernetes cluster, which no approved vendor offers free. Compared in decision 0007 and not chosen. | - | [0007-infrastructure-as-code.md](../../standards/docs/decisions/0007-infrastructure-as-code.md) |
| Docker Hardened Images (dhi.io) (new) | Hold | vendor | $0 | none yet | Free and Apache-2.0 since December 2025, but pulling needs docker login with a Docker account, a new vendor account and a hand-made credential for something distroless gives us with none (decision 0050). | - | [0050-container-images.md](../../standards/docs/decisions/0050-container-images.md), [containers.md](../../standards/docs/containers.md) |
| flagd, Unleash and GrowthBook (new) | Hold | technology | $0 | none yet | Open-source feature flag servers considered in decision 0018. Each needs a long-running server and a database with no free host among approved vendors, or a new hosted vendor, so don't start work on them. flagd is the designed-and-off self-hosted seat for edge flags (amendment of 2026-12-12). | - | [0018-feature-flags.md](../../standards/docs/decisions/0018-feature-flags.md) |
| Grafana Cloud, Better Stack, UptimeRobot, Healthchecks.io and Opsgenie (new) | Hold | vendor | $0 | none yet | Monitoring, logging and on-call services considered in operate decision 0002. Each adds a vendor for work Cloudflare and a Worker already do; Worker logs can't reach them without paid export, Better Stack and Healthchecks.io have no phone alerts free, and Opsgenie is being retired. | - | [0002-observability.md](../../operate/docs/decisions/0002-observability.md) |
| Honeycomb, Sentry and Microsoft Clarity (new) | Hold | vendor | $0 | none yet | Considered for observability and session replay in decision 0001 and dropped in favour of Cloudflare plus PostHog, to keep the vendor count down. | Sentry MCP connector in the Claude directory. | [0001-deploy-feedback-loop.md](../../standards/docs/decisions/0001-deploy-feedback-loop.md) |
| RentCast, ATTOM and HouseCanary (new) | Hold | vendor | $0 | none yet | Property data alternatives to RapidAPI. RentCast's free plan bills overage with no hard cap; ATTOM and HouseCanary are paid only. | - | [free-tiers.md](../../standards/docs/free-tiers.md) |
| RWX (new) | Hold | vendor | $0 | none yet | Hosted CI with a cache keyed by each task's inputs and triggers for GitHub, GitLab and Forgejo. Evaluated 2026-12-23: it can't run on Cloudflare or be self-hosted, has no free monthly allowance, and our volume would cost far more than the $10 a month CI budget. We copy the idea (reuse results by input hash) instead. | - | [2026-12-rwx-evaluation.md](../../forge/docs/research/2026-12-rwx-evaluation.md) |
| Self-hosted Uptime Kuma, Gatus, Prometheus and Alertmanager (new) | Hold | technology | $0 | none yet | Open-source monitors considered in operate decision 0002. Each needs a long-running server, and no approved vendor hosts one for free. | - | [0002-observability.md](../../operate/docs/decisions/0002-observability.md) |
| Supabase and Turso (new) | Hold | vendor | $0 | none yet | Compared in decision 0004 and not chosen: Supabase pauses idle projects and has paid-only branching; Turso blocks every database once any one limit is hit and is being acquired. | Supabase MCP connector in the Claude directory. | [0004-database-engine.md](../../standards/docs/decisions/0004-database-engine.md) |
| SurrealDB | Hold | technology | $0 | [luggage](../../luggage) | Used only by luggage (on hold). Decision 0004 puts committed files, committed SQLite and then D1 first, so don't start new work on it. | - | [README.md](../../standards/docs/README.md), [0004-database-engine.md](../../standards/docs/decisions/0004-database-engine.md) |
| Terraform CLI and HCP Terraform (new) | Hold | vendor | $0 | none yet | Business Source License, no state encryption, and HCP Terraform is a new vendor with a 500-resource free tier. OpenTofu reads the same providers and JSON (decision 0007). | HashiCorp Terraform MCP server. | [0007-infrastructure-as-code.md](../../standards/docs/decisions/0007-infrastructure-as-code.md) |

### Languages & Frameworks

| Blip | Ring | Kind | Budget a month | Exemplar projects | Why | Claude support | Sources |
| --- | --- | --- | --- | --- | --- | --- | --- |
| anyhow | Adopt | technology | $0 | [homer](../../homer) | Error handling in applications. | - | [README.md](../../standards/docs/README.md) |
| Axum | Adopt | technology | $0 | [luggage](../../luggage) | The HTTP server framework. Its only user, luggage, is on hold. | - | [README.md](../../standards/docs/README.md) |
| Bevy | Adopt | technology | $0 | [controlled_chaos](../../controlled_chaos) | The game engine. | - | [README.md](../../standards/docs/README.md) |
| Clap | Adopt | technology | $0 | [homer](../../homer) | Argument parsing for traditional CLIs. | - | [README.md](../../standards/docs/README.md) |
| Dioxus | Adopt | technology | $0 | [cookbook/web](../../cookbook/web), [cahokia](../../cahokia), [pane/web](../../pane/web), [av4/desktop](../../av4/desktop) | The framework for web, desktop and mobile apps. New work uses 0.7, and cahokia's version is pinned on purpose (AGENTS.md). | - | [README.md](../../standards/docs/README.md), [AGENTS.md](../../AGENTS.md) |
| dioxus-ssr | Adopt | technology | $0 | [cahokia/ui](../../cahokia/ui), [av4/desktop](../../av4/desktop) | Render Dioxus components in plain Rust tests to check text, links and classes without a browser. | - |  |
| nalgebra | Adopt | technology | $0 | none yet | Linear algebra. No project uses it yet. | - | [README.md](../../standards/docs/README.md) |
| ndarray | Adopt | technology | $0 | none yet | N-dimensional arrays and matrices. No project uses it yet. | - | [README.md](../../standards/docs/README.md) |
| Pingora | Adopt | technology | $0 | none yet | The reverse proxy framework. No project uses it yet. | - | [README.md](../../standards/docs/README.md) |
| Ratatui | Adopt | technology | $0 | none yet | The framework for terminal UIs. No project uses it yet. | - | [README.md](../../standards/docs/README.md) |
| Rayon | Adopt | technology | $0 | none yet | Data parallelism for compute-bound work. No project uses it yet. | - | [README.md](../../standards/docs/README.md) |
| Rust | Adopt | technology | $0 | [cookbook](../../cookbook), [homer](../../homer) | The language for all code in the repo unless an exception says otherwise. | Official rust-analyzer-lsp Claude Code plugin. | [README.md](../../standards/docs/README.md), [rust.md](../../standards/docs/rust.md) |
| thiserror | Adopt | technology | $0 | [auth_sdk](../../auth_sdk), [cahokia/ui](../../cahokia/ui) | Error types in libraries. | - | [README.md](../../standards/docs/README.md) |
| Tokio | Adopt | technology | $0 | [auth_sdk](../../auth_sdk), [luggage](../../luggage) | The async runtime for IO-bound work. | - | [README.md](../../standards/docs/README.md) |
| tracing | Adopt | technology | $0 | [auth_sdk](../../auth_sdk), [cahokia](../../cahokia) | The only logging library. | - | [README.md](../../standards/docs/README.md) |
| utoipa | Adopt | technology | $0 | [luggage](../../luggage) | OpenAPI documents generated from Axum handlers (spelled "Utopia" in the standards README). | - | [README.md](../../standards/docs/README.md) |
| inkwell (LLVM) | Trial | technology | $0 | [my_lang](../../my_lang) | LLVM bindings for the my_lang compiler. Needs LLVM headers, so it can't build in cloud sandboxes. Use only for compiler work. | - | [issues](../../standards/issues) |
| pulldown-cmark (new) | Trial | technology | $0 | [pane/web](../../pane/web) | CommonMark Markdown to HTML in Rust, compiled to wasm; pane renders plans, decisions and retros with it, raw HTML shown as text. | - | [2026-11-review-dashboard.md](../../pane/docs/plans/2026-11-review-dashboard.md) |
| rfd (new) | Trial | technology | $0 | [av4/desktop](../../av4/desktop) | Native file windows and message boxes for a desktop app, where the page in the webview can't open them. Use the version Dioxus desktop already builds with, so only one copy is compiled. Open source, no service behind it. | - | [README.md](../../av4/desktop/README.md) |
| terrars (new) | Trial | technology | $0 | [infra](../../infra) | Generates strongly typed Rust bindings from Terraform provider schemas and writes .tf.json. Accepted in decision 0007 (Jim, 2026-11-26) as the typed layer under the infra crate's constructs. The phase 1 spike passed (2026-11-26): only the resource types we use are generated, which build in seconds. We fix bugs we find upstream rather than work around them (Jim, 2026-11-26). Trial since phase 1 applied (2026-11-28). | - | [0007-infrastructure-as-code.md](../../standards/docs/decisions/0007-infrastructure-as-code.md), [0007-terrars-spike.md](../../standards/docs/decisions/0007-terrars-spike.md), [infra.md](../../standards/docs/infra.md) |
| TypeScript and Node.js | Trial | technology | $0 | [cookbook/web](../../cookbook/web), [cahokia/web](../../cahokia/web) | Allowed only for VS Code extensions, configuration and the Playwright browser tests. Jim dislikes the Node dependency; decision 0053 shrinks the browser layer by moving render-only checks to Rust tests and browser tests to Rust drivers where they can. Node also stays for wrangler. | Official typescript-lsp Claude Code plugin. | [typescript.md](../../standards/docs/typescript.md), [0053-e2e-ui-testing.md](../../standards/docs/decisions/0053-e2e-ui-testing.md) |
| OpenFeature (new) | Assess | technology | $0 | none yet | CNCF standard API for feature flags. Decision 0018 shapes the in-house flags crate and the edge flags reader after it, so a later provider change (Flagship, flagd) stays in one crate. | - | [0018-feature-flags.md](../../standards/docs/decisions/0018-feature-flags.md) |
| WebMCP (new) | Assess | technology | $0 | none yet | Browser API for a page to register tools and declarative forms that AI agents can call; Lighthouse 13 checks it. Too new to require; worth trying in an interactive app (web.md WEB-208). | - | [0028-web-checks.md](../../standards/docs/decisions/0028-web-checks.md), [web.md](../../standards/docs/web.md) |
| CDKTF and CDK Terrain (new) | Hold | technology | $0 | none yet | CDKTF was archived by HashiCorp on 2025-12-10; its community fork CDK Terrain supports TypeScript, Python and Go only. No Rust, and it needs Node (decision 0007). | - | [0007-infrastructure-as-code.md](../../standards/docs/decisions/0007-infrastructure-as-code.md) |
| Perseus and Sycamore 0.8 | Hold | technology | $0 | [sparkhill/website](../../sparkhill/website) | Don't start new sites on them; use Dioxus. The existing sites stay pinned to sycamore 0.8 because perseus 0.4.2 needs it. | - | [AGENTS.md](../../AGENTS.md) |

### Billing checks

How the billing of each vendor is checked: weekly by [billing-check.sh](../scripts/billing-check.sh) through a read-only API, or by Jim through a [settings check](../settings.toml). See [Billing checks](free-tiers.md#billing-checks).

| Vendor | Ring | Read-only API check | Jim checks | Why |
| --- | --- | --- | --- | --- |
| Auth0 | Adopt | - | `auth0-billing` | The Management API has no plan, subscription or payment endpoint. |
| Claude Code | Adopt | - | `claude-code-budget` | claude.ai subscription billing has no API. |
| Cloudflare DNS | Adopt | cloudflare | `cloudflare-billing` | Same Cloudflare account as Pages; Free zones cost nothing. |
| Cloudflare Pages | Adopt | cloudflare | `cloudflare-billing` | One Cloudflare account: Billing Read shows its payment methods and subscriptions. Jim's yearly check is a backstop. |
| GitHub (Actions, Dependabot, CodeQL) | Adopt | github | `github-actions-budget` | The billing usage API shows any charge this month. No API shows a personal account's card or Actions budget, so Jim checks those. |
| Squarespace | Adopt | - | `squarespace-billing` | No public API for account billing. Jim pays for several domains there (2026-11-27), which the settings check confirms are the only charges until the cost framework tracks them. |
| BALLDONTLIE | Trial | - | `balldontlie-free-plan` | No billing API; the free plan takes no card, so the settings check confirms the account stays on Free with no card on file. |
| Cloudflare D1 | Trial | cloudflare | `cloudflare-billing` | Same account as Pages. D1 Free has no billing. |
| Cloudflare R2 | Trial | cloudflare | `cloudflare-billing` | Same account as Workers Paid. 10 GB storage, 1M Class A and 10M Class B ops/month are free; $0 egress. |
| Cloudflare Turnstile | Trial | cloudflare | `cloudflare-billing` | Same account as Pages and Workers; Turnstile's free plan has no charge. The check fails on any Cloudflare charge. |
| Cloudflare Workers | Trial | cloudflare | `cloudflare-billing` | Same account as Pages. The check fails on Workers Paid. |
| Porkbun | Trial | - | `porkbun-billing` | No billing read API. Only domain renewals, about $11.81 a year per .com. |
| PostHog | Trial | posthog | - | GET /api/billing/ with a billing:read key shows any subscription or charge. Adding a card is what starts a subscription. |
| RapidAPI (Zillow data) | Trial | - | `rapidapi-free-plan` | No consumer billing API, and polling the quota header on a schedule would break homer's free-plan rule. |
| Stripe | Trial | - | `stripe-account-settings` | No fixed fee exists to watch: fees come only out of payments received and are booked from balance transactions by the money run. The settings check confirms no paid product or card on file. |
| Cloudflare Monitors and Notifications | Assess | - | - | Same Cloudflare account and billing check as Workers; the check fails on a paid plan. |
| Neon | Assess | - | - | No account, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| ntfy.sh and Pushover | Assess | - | - | No account yet, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| PagerDuty | Assess | - | - | No account yet, so nothing can bill. Before Trial: a read-only billing API check if PagerDuty exposes the plan, otherwise a settings check for Jim (RAD-007). |
| Docker Hardened Images (dhi.io) | Hold | - | - | No account, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| Grafana Cloud, Better Stack, UptimeRobot, Healthchecks.io and Opsgenie | Hold | - | - | No account yet, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| Honeycomb, Sentry and Microsoft Clarity | Hold | - | - | No account, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| Pulumi | Hold | - | - | No account, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| RentCast, ATTOM and HouseCanary | Hold | - | - | No account, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| RWX | Hold | - | - | No account, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| Supabase and Turso | Hold | - | - | No account, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |
| Terraform CLI and HCP Terraform | Hold | - | - | No account, so nothing can bill. Moving it to Trial or Adopt needs a billing check first (RAD-007). |

<!-- radar:end -->
