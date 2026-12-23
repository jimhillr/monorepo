# forge decision 0014: Claude threads write to GitHub only as the agent App, through the broker

- Status: Accepted (Jim, 2026-12-19 21:55 UTC: "Okay let's do it"), with
  the broker choosing the forge (addendum 1). Built in the PR that adds
  this file; see "As built" at the end.
- Date: 2026-12-19
- Deciders: Jim
- Asked by: Jim, 2026-12-19 21:46 UTC: "I really don't want a machine
  user. Can we please do some deep research to find a way to do this
  without one?" Earlier the same evening: "I don't want an agent ever
  acting on my behalf" (no connecting Jim's own account).
- Related: forge [0005](0005-machine-identities.md) (point 4 already says
  sessions write with broker-minted App tokens, not the connector),
  secrets [0001](../../../secrets/docs/decisions/0001-secrets-domain.md),
  [0002](../../../secrets/docs/decisions/0002-broker-hardening.md),
  [0004](../../../secrets/docs/decisions/0004-mint-and-approve-in-pane.md),
  standards decision 0010 (credential changes need Jim's second approval),
  AGENTS.md "GitHub is only a forge".

## Context

Jim deleted the GitHub users `jimhillr-agt` and `jimhillr-reviewer` on
2026-12-19. Claude project threads had been writing to GitHub as the
`jimhillr-agt` user through claude.ai's GitHub connection. Since then no
thread can push or open a PR on github.com.

What we checked on 2026-12-19 (tests run from a cloud thread, docs read
the same day):

1. **The claude.ai GitHub path needs a person's or machine user's
   account.** Claude Code's cloud docs list exactly two ways to connect
   GitHub: authorize the Claude GitHub App as a user, or `/web-setup`,
   which uploads a user's `gh` token. Project threads also need the Claude
   GitHub App installed on the repo. Credentials stay on Anthropic's side
   and a "GitHub proxy" attaches them to every github.com and
   api.github.com request. There's no option to give it a GitHub App
   installation token.
2. **Network secrets are never attached to GitHub traffic.** The GitHub
   proxy is separate from the environment's allow list, so a broker
   `ghs_` token can clone and fetch github.com (verified today), but
   `git push` and api.github.com are refused ("not in this session's
   authorized repository set").
3. **The broker is reachable and already authenticated.**
   `jimhillr-secrets.jim-hill-r.workers.dev` is on the environment's
   allow list and the proxy injects the agent key on every request to it.
   `POST /mint {"host":"github.com"}` returns a 1-hour
   `jimhillr-agt-app` installation token (contents, workflows,
   pull_requests, issues write; checks, statuses, actions read; one
   repo). Other `*.workers.dev` and `*.jimhillr.com` hosts are refused
   unless Jim adds them to the environment.
4. **Self-hosted Claude environments** (our own runner and our own git
   credentials) are a Team and Enterprise feature, so not on this account.
5. **GitLab is unaffected.** The broker mints a GitLab service-account
   token and threads reach gitlab.com directly (ls-remote verified; push
   not tested today).

## Options considered

| Option | Works today? | Identity GitHub records | Least privilege | Effort | Main risks |
| --- | --- | --- | --- | --- | --- |
| **A. Git and API relay in the broker** (recommended) | Needs 2 to 3 PRs; nothing on the platform blocks it | `jimhillr-agt-app[bot]` for pushes, PRs and comments; git author stays `jimhillr-agt <agt@jimhillr.com>` | Best of all options: the token never enters the session, and the relay only allows `refs/heads/claude/*` pushes and a short list of API calls | ~2 thread days | Broker becomes the one path for agent writes (already true for minting); a bug in the ref check could let a branch through that shouldn't be pushed, so main still relies on the ruleset |
| B. GitLab-first: threads push MRs to GitLab, gate lands on both | Yes, with no code (push to confirm) | GitLab service account `jimhillr-agt`; GitHub only sees the gate's main | Good: service account is Developer on one project | Near zero | Every PR moves to GitLab: ~400 CI minutes a month, Jim reviews on GitLab, "new PRs go to GitHub" rule changes; GitHub-only workflows (reviewer bot, Dependabot) keep working |
| C. Machine user connected at claude.ai | Yes | A user account | Weak: user tokens can reach everything the user can | Minutes | Jim refuses it; a user account can be suspended again (2026-11-28) |
| D. Jim's own account connected | Yes | Jim | Worst | Minutes | Jim refuses it; agents act as Jim |
| E. `anthropics/claude-code-action` in GitHub Actions with our App token | Yes, technically | `jimhillr-agt-app[bot]` | Good on GitHub's side | Days, and a second agent setup | Runs on GitHub runners and needs an Anthropic key stored on GitHub; against "GitHub is only a forge" and "our own job engine, not forge crons"; it isn't a project thread, so no checklist, memory or coordinator |
| F. A separate relay Worker on its own host (e.g. `forge-relay.jimhillr.com`) | Needs the host added to the environment and its own auth | Same as A | Same as A | A plus a new Worker, Access app and key | One more key and host to protect for no gain over A |
| G. Wait for Claude to support App or workload identity | No | - | - | - | Unknown date |

### Option A in detail

Two new broker routes, both behind the same agent-key check as `/mint`
(and the Access service token once secrets 0002 layer 1 lands):

1. **Git push relay**, `/git/jimhillr/monorepo.git/...`. Git talks smart
   HTTP to the broker as if it were GitHub:
   - `GET .../info/refs?service=git-receive-pack` and
     `POST .../git-receive-pack` are forwarded to github.com with a
     freshly minted App token. Upload-pack (fetch) isn't relayed, since
     direct clones already work.
   - Before forwarding, the Worker reads the pkt-line ref commands at the
     start of the push body (they come before the pack) and refuses the
     whole push unless every ref is `refs/heads/claude/*`. No tags, no
     `main`, no other branches. Deleting a `claude/*` branch is allowed,
     which also replaces today's "delete branches through the API" work
     around. The pack itself is streamed through, not parsed.
   - Size cap well under the Workers request body limit, and the existing
     `Budget` object's 150 writes an hour applies.
   - Because the thread pushes ordinary local commits, the SHAs are the
     same ones the thread built, which keeps the dual-forge
     identical-SHA rule.
2. **Allowlisted REST relay**, `/gh/...`. Forwards only these to
   `api.github.com/repos/jimhillr/monorepo/...` with the App token:
   create a PR (head must be `claude/*`), edit a PR's title, body or
   draft state, mark ready for review, add assignee or reviewer, post an
   issue or PR comment, and read PRs, comments, check runs, statuses and
   workflow runs. It refuses reviews (no approving), merges, ruleset,
   settings, secrets, Actions writes and everything outside this repo.

Thread side: `chores creds push` points git at the broker URL
(`git push https://jimhillr-secrets.../git/jimhillr/monorepo.git
HEAD:claude/x`), and `chores forge pr create/update/comment/status`
calls `/gh/...` instead of api.github.com. Neither needs a token in the
session. Once both work, the broker can stop handing GitHub tokens to
sessions at all (`/mint {"host":"github.com"}` only for clone, or
replaced by a read-only token), which is stricter than forge 0005 planned.

What threads lose compared with a connected account (already listed in
forge 0005's plan, section 6): claude.ai's PR tools and PR activity
notifications (`subscribe_pr_activity`, auto-fix), and attaching the
repo to the project, so each thread clones from a setup step. The
coordinator learns about reviews and checks through `chores forge pr
status` or the gate and reviewer bots instead.

Bootstrap: the relay PR itself can't be pushed to GitHub by a thread.
Land it as a GitLab MR (option B's path, today) or Jim pushes the branch
from a patch once. The broker deploy is a minting change, so Jim approves
it a second time under decision 0010.

## Decision

1. Claude threads write to GitHub only as `jimhillr-agt-app`, through the
   broker relay in option A. No GitHub user account for agents, and never
   Jim's.
2. Until the relay is live, threads open new changes as GitLab MRs
   (option B) so work doesn't stop; the gate lands them on both forges.
3. When the relay is live, GitHub tokens stop leaving the broker for
   writes, and the "new PRs go to GitHub" rule resumes.

## Cost at scale

$0 a month now, at 5x and at 100x. The relay runs in the existing broker
Worker on Workers Paid (already on). A push is one or two requests and is
mostly waiting on GitHub, not CPU. At 100x agent traffic (a few thousand
pushes and API calls a day) it stays inside the included requests.
Build: about 2 thread days (broker routes with tests, `chores` client
changes, docs, eval).

## Risk changes

- Better: no user account to suspend or leak; the App token never enters
  a session for writes, so a leaked session log can't push.
- Same: whoever holds the agent key can push `claude/*` branches and open
  PRs, as today. Main is still protected by the gate and ruleset.
- New: a relay bug could widen what an agent can do. The ref check and
  API allowlist get unit tests and an eval that tries main, tags and a
  review approval, and every relay change is a minting change under
  decision 0010.

## Sources

- Claude Code docs, "Use Claude Code in the cloud", GitHub authentication
  options and GitHub proxy: https://code.claude.com/docs/en/claude-code-on-the-web
- GitHub REST, Git commits (App installation tokens allowed):
  https://docs.github.com/en/rest/git/commits
- GitHub, installation access tokens (1 hour, scoped permissions):
  https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app
- Claude Code issue on the cloud GitHub App's read-only access:
  https://github.com/anthropics/claude-code/issues/85478
- Smart HTTP Git in a Cloudflare Worker (ref commands parsed, pack
  streamed): https://forge.smol.ai/pub/swyx/forge-blog/making-large-git-pushes-ordinary

## Addendum (Jim, 2026-12-19 21:52 UTC): how sessions authenticate, and the broker picks the forge

Jim: "How do we authenticate to that broker api? This would also allow us
to have the broker api decide where to open a PR with some logic rather
than having an agent decide."

**Authentication, today and next.**

1. Today: the `jimhillr` Claude environment holds the agent key as a
   network secret. The Claude proxy adds `X-Jimhillr-Agent-Key` to every
   request to the broker host *after* the request leaves the sandbox, so
   a session can use the key but never read it, print it or leak it in a
   log. Git and curl need no credential at all.
2. The broker also has approved sessions: `/device/start`, Jim approves
   at `/admin/approve`, and the session gets a 24-hour bearer token
   (`chores creds login`). That is for threads Jim starts by hand.
3. Next (secrets 0002 layers 1 and 3): a Cloudflare Access service token
   in front of the broker, also a network secret, so the broker can't be
   reached from the internet at all, plus 30-day agent key rotation.
4. Later: per-session identity (a platform workload token or mTLS) when
   Claude offers one, so a single thread can be traced and revoked.

**The broker picks the forge.** Make the relay forge-neutral:
`/git/monorepo.git` for pushes and `/changes` for PRs. On a branch's
first push the broker chooses GitHub or GitLab from written rules (forge
health and outages, GitLab CI minutes left, per-forge write budgets, Jim's
"new PRs go to GitHub" default, the gate's queue), records the choice in
its Durable Object, and sends every later push and PR call for that branch
to the same forge (NO MIXING: one change, one forge). Agents never hold a
forge token or choose a forge. The GitLab service-account token then also
stays inside the broker, so both forges get the same protection.

## Addendum 2 (Jim, 2026-12-19 21:53 UTC): keeping a current clone in every thread

Jim: "for the agents to be effective they need an up to date clone of the
repo in their context. How is that achieved?"

Without a repo attached to the project, Claude no longer clones for us, so:

1. **Environment setup script** (runs when a thread's container starts):
   mint a read token from the broker and do a blobless clone,
   `git clone --filter=blob:none`, into a fixed path. Verified from this
   thread on 2026-12-19: the clone works with a broker App token. Once the
   relay serves `git-upload-pack` too, the script clones from the broker
   and the broker picks whichever forge is healthy, so no token is needed
   and a GitHub outage doesn't stop threads.
2. **Fresh at the start of every task**: a SessionStart hook (or the first
   step of `start-a-new-task`) runs `git fetch origin main` and branches
   from it, so a reused container is never stale.
3. **Instructions still load**: Claude reads CLAUDE.md from the working
   directory, and the session starts outside the clone. The setup script
   writes `~/.claude/CLAUDE.md` with one line that points at the clone's
   AGENTS.md, so every thread follows the repo rules from its first turn.

## Amends

- secrets/AGENTS.md, "The broker only issues tokens" (Jim, 2026-12-07).
  The relay forwards git and an allowlist of forge API calls, which that
  rule forbade. Jim chose it on 2026-12-19 knowing it lives in the broker
  ("I like the idea of just having a broker api that lets us do what we
  want"). The rule now names this one exception: forge writes by agent
  sessions, so no forge token leaves the broker. Nothing else is proxied.

## As built (2026-12-19)

Code in [secrets/service](../../../secrets/service/README.md#relay):
`git_relay.rs` (URLs and the push check), `routing.rs` (the forge rules),
`changes.rs` (the allowlisted calls), `glue_relay.rs` (wasm glue). Client:
`chores creds push|delete|pr|change` ([chores/src/relay.rs](../../../chores/src/relay.rs)).

| Route | What |
| --- | --- |
| `GET /git/monorepo.git/info/refs?service=git-upload-pack`, `POST .../git-upload-pack` | Clone and fetch from the default forge, or the other one if it is stopped |
| `GET /git/push/<branch>.git/info/refs?service=git-receive-pack`, `POST .../git-receive-pack` | Push one `claude/*` branch; every ref command must be that branch (delete allowed); 48 MB cap |
| `POST /changes`, `GET`/`PATCH /changes/<branch>`, `POST /changes/<branch>/comments`, `GET /changes/<branch>/checks` | Open, read, edit, close, comment on and read checks of the branch's PR or MR |

Three changes from the draft above:

1. **The push URL names the branch.** Git asks for the ref advertisement
   before it says which refs it will push, so the broker can't pick the
   forge from the push itself. `/git/push/<branch>.git` lets the broker
   choose (and record) the forge on that first request, and also lets it
   refuse any ref other than that branch.
2. **Upload-pack is relayed too** (addendum 2), so a clone needs no token
   and survives one forge being down.

3. **A push to GitHub is copied to GitLab (2026-12-23).** The branch
   only, never a merge request, so the gate can read any head from
   GitLab's git ([secrets/service](../../../secrets/service/README.md#relay)).
   `/git/copy/<branch>.git` sends a head GitLab missed.

The forge rules, in order (`routing.rs`): a branch keeps the forge it
was first pushed to; a stopped forge (a rate-limit stop, or the
`FORGE_STOPPED` var) gets no new changes; with `GITLAB_MINUTES_LOW` set,
new changes avoid GitLab while GitHub is up; otherwise `FORGE_DEFAULT`
(GitHub). Each branch's forge is kept in the `BUDGET` Durable Object named
`routes`. Relay writes (pushes and change edits) count against
`RELAY_WRITES_PER_HOUR` (150) per forge, apart from the mint cap.

Not in this first PR, each an issue file: `chores forge mr` moving onto
`/changes` (`chores/issues/forge-mr-through-relay.md`), the broker
refusing GitHub write tokens to sessions once the relay is proven
(`secrets/issues/relay-only-github-writes.md`), and an eval that pushes
`main`, a tag and a second branch through the relay and expects 403
(`secrets/issues/relay-eval.md`).
