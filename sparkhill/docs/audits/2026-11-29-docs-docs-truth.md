# sparkhill docs-truth audit, 2026-11-29

- Actor: docs
- Audit: docs-truth
- Target: sparkhill

## Since last look

First run of the docs actor, on any target, so there is nothing to
compare with. The blueeel actor's `live-ux` run of the same app today
(`2026-11-29-blueeel-live-ux-sparkhill` in the audit inbox) looked at the
running app; this run looked at what the docs say about it.

## Scope

Every Markdown and config file in `sparkhill/` at `main` `b80444a`: the
folder's README, CONTRIBUTING, requirements, decision 0001 and its index,
the three user guide pages, the four issue files and the epic notes, and
the README, CONTRIBUTING, `mise.toml`, `wrangler.toml`, `_headers` and
`Cargo.toml` of `website`, `cloudflare`, `blue_eel` and `blue_eel_cloudflare`,
with `evals.toml`, `docs/cost.toml` and `docs/threat.toml`. Each claim was
checked against the code: the letter and capital groups, `RETRY_LIMIT`
and `STABILIZE_COUNT` (`blue_eel/src/state.rs`), every string the user
guide quotes (`practice.rs`, `main.rs`, `not_found.rs`,
`congratulations.rs`), the menu's version and "© 2020", the Pattern dot
colours (`canvas_js.rs`), every `@smoke` tag in `blue_eel/e2e/`, the shared
tasks in `standards/tasks/dioxus-web.toml` and `docs.toml`, the website's
template, head and e2e tests, the config tests, and the root files that
name sparkhill (AGENTS.md pins, the tech radar, infra's web app list,
decision 0031's plan). Rules held: [documentation.md](../../../standards/docs/documentation.md)
and the [glossary](../../../standards/docs/glossary.md).

What is true: the Blue Eel user guide matches the app closely (every
button label, message, the ⋮ and ☰ menus, the three techniques, the
Sequence rules, the version at the foot of the menu, the settings
screenshot); every one of the 27 `cargo` eval filters in `evals.toml`
names a test that exists; the deploy READMEs match their `mise.toml`
and `wrangler.toml`; the AGENTS.md pin on `sycamore` 0.8 holds
(`=0.8.2`).

## Findings

1. **The website guide says a fixed bug is still being fixed** (fix).
   `docs/user/website.md` tells visitors a section link "sometimes misses
   the jump; it is being fixed", but PR #955 fixed it and an e2e test
   guards it.
   [website-guide-section-jump-is-fixed.md](../../issues/website-guide-section-jump-is-fixed.md)
2. **Blue Eel's analytics-free rule isn't in its own requirements, and a
   root issue would break it.** The rule is written in product-lifecycle
   G3, decisions 0018 and 0028 and web.md, but SPRK-006 never names
   analytics; `issues/infra-blue-eel-web-analytics.md` asked to turn
   Cloudflare Web Analytics on for Blue Eel, and `infra/src/stacks/mod.rs`
   says it "isn't on yet". This patch deletes that issue; the new one
   fixes the comment and adds the words to SPRK-006 (a must, so Jim
   reviews it).
   [blue-eel-analytics-free-in-requirements.md](../../issues/blue-eel-analytics-free-in-requirements.md)
3. **The live website has no requirements or evals.**
   `docs/requirements.md` says so itself; `evals.toml` covers only Blue
   Eel and `cloudflare/mise.toml` has no `SMOKE_DIR`, so nothing checks
   the website after a deploy, though its e2e tests already describe
   what it promises.
   [website-requirements-and-evals.md](../../issues/website-requirements-and-evals.md)
4. **Decision 0001 says the webapp isn't deployed.** It has deployed to
   its own Pages project since 2026-11-27; the issue 0001 points to is
   about the `blueeel` stub; and `blue_eel_cloudflare/README.md` cites 0001,
   which decides only the website, for the webapp.
   [decision-0001-webapp-status.md](../../issues/decision-0001-webapp-status.md)
5. **No README says why its project is named that**, as documentation.md
   asks, and nothing in sparkhill tells a reader that the top-level
   `blueeel` folder is a different, older stub.
   Fixed 2026-12-20: each sparkhill README now has a "Why it's named"
   line, and the folder README points out the `blueeel` stub.
6. **The webapp and website dev docs drift from their mise tasks**: an
   incomplete `@smoke` list and bare `cargo build` / `dx serve` in the
   webapp README; no Node and no mention that `test` and `ci` run
   Playwright in the website CONTRIBUTING.
   [dev-docs-match-mise-tasks.md](../../issues/dev-docs-match-mise-tasks.md)

The patch also rewrites two existing issues so they are true:
[website-web-standard-agent-files.md](../../issues/website-web-standard-agent-files.md)
said the site was server-rendered and lacked meta descriptions (it is a
static export with a description and Open Graph tags), and
[jimhillr-com-phase-4-move-to-subdomain.md](../../issues/jimhillr-com-phase-4-move-to-subdomain.md)
named the new address as "sparkhill" instead of `sparkhill.jimhillr.com`.

## Smaller notes

- `website/_headers` says Cloudflare Web Analytics is "injected by
  Pages", but infra creates the site with `auto_install = false`, so
  nothing is injected until the beacon lands
  (`issues/web-analytics-beacon-snippet.md`). When it does, the website's
  user guide, `docs/threat.toml` (its surface says `data = "public"`) and
  `docs/cost.toml` (no Web Analytics service listed) should say so.
- The top-level `blueeel/README.md` promises phonological awareness,
  comprehension, fluency and vocabulary lessons that don't exist; its
  user guide is honest about it. A `docs-truth` run on `blueeel` should
  take it next.
- `sparkhill/issues/README.md` ("Epic notes") is mostly the history of
  finished parity work; it could shrink to what is still open and the
  BlueSteel and `practice/` warnings.
- Neither `sparkhill` nor `blueeel` has `docs/project.toml`, which the
  run-an-actor skill reads for planes and kinds; the facets live only in
  decision 0019's table.
- Decision 0031's plan asks each moved project to list the zone in
  `docs/isolation.md`; sparkhill has none yet, and promotion gate G9 asks
  for one.
- `blue_eel/README.md` doesn't mention `REINTRODUCE_COUNT` (8), how long a
  missed letter waits before it comes back.
- Root `issues/pages-deploys-smoke-playwright-tests-blueeel.md` asks for a
  deploy of the `blueeel` stub, which shows nothing users can use; worth
  asking whether the stub should be deployed at all.

## Already tracked

- The menu ignores Escape, though SPRK-010 says Escape closes it:
  `blue-eel-keyboard-menus.md`, in the blueeel actor's live-ux patch
  waiting in today's harvest.
- `blue_eel_cloudflare/README.md` and `wrangler.toml` say the bundle has
  no `404.html`; GitLab MR !40 adds one and should update both.
- Moving both sites to `jimhillr.com`:
  [jimhillr-com-phase-4-move-to-subdomain.md](../../issues/jimhillr-com-phase-4-move-to-subdomain.md).
- Blue Eel's help and feedback:
  [user-feedback-phase-6-blue-eel.md](../../issues/user-feedback-phase-6-blue-eel.md).

## Not checked

- The live sites: the sandbox can't reach `*.pages.dev`, so the guides
  were checked against the code, not the deploy.
- The Blue Eel `practice=` and `tech=` links and the Sequence split were
  read in code and tests, not run.
- The GitLab copy of `main`; this run read the GitHub mirror at
  `b80444a` (2026-11-29 15:40 UTC).
- `user-docs` (the actor's second audit) wasn't run as its own audit;
  the guide claims above were checked as part of this one.
