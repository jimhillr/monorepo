# Set up Gemini (Antigravity)

- **Kind:** one-time (keep for a rebuild), plus a 30-second browser approval (`chores creds login`) per new cloud session (or every 5 days).
- **Status:** done 2026-12-01
- **Time:** about 15 minutes from scratch; under 1 minute per new session
- **Cost:** $0 extra in the repo (uses existing Gemini/Antigravity access and the Cloudflare Zero Trust Free plan, 50 seats, 1 seat used). **Note:** enabling Cloudflare Zero Trust for the first time requires putting a payment method on file with Cloudflare even on the $0 Free plan — check [cost/AGENTS.md](../../../cost/AGENTS.md) before signing up if Zero Trust is not already active.

## What it's for

Runs Gemini cloud agent sessions (Antigravity) against `jimhillr/monorepo` as `jimhillr-agt <agt@jimhillr.com>` with no dependency on Claude Code and without connecting a personal GitHub account:

- Clones `https://github.com/jimhillr/monorepo.git` anonymously when each cloud VM starts.
- Links `~/.agents/skills` to `~/jimhillr/monorepo/.agents/skills` so `/start-orchestrator` and every repo Agent Skill are discovered globally in new conversations.
- Overrides the devbox default git identity (`Antigravity <noreply@github.com>`) with `jimhillr-agt <agt@jimhillr.com>` (forge decision 0005).
- Clears `/etc/gitconfig`'s default `git-credential-github-token` helper, compiles `chores` and `genai`, symlinks both into `~/.local/bin/`, and wires `chores creds` as the git credential helper for `github.com` and `gitlab.com`.
- Authenticates each session via browser-approved short-lived tokens from `jimhillr-secrets` (`chores creds login`: 24-hour access token, single-use rotating refresh token capped at 5 days), so no static secret ever lives in Antigravity.

Without this setup, `github.com`, `crates.io`, and `jimhillr-secrets` fail DNS resolution from the VM, sessions start without the repo cloned or global skills linked, and git falls back to the devbox's default identity or a personal OAuth plugin.

## Why a person

Configuring Antigravity's global network allow-list, persisting `/home/antigravity/env-setup.sh`, keeping personal OAuth plugins disconnected, and approving each cloud session through Cloudflare Access all require the account owner. Agents must never widen their own network permissions or use a person's personal GitHub token.

## Before you start

- [Set up the GitHub repository](github-repo-setup.md) done (`jimhillr/monorepo` must be public for anonymous HTTPS cloning).
- [Enable Cloudflare Access browser approval on `jimhillr-secrets`](../../../secrets/docs/runbooks/browser-approval.md) done (one-time per repo; skip if another owner already enabled it).
- Do **not** connect your personal GitHub OAuth plugin in Antigravity Customizations. Connecting it exposes your personal GitHub identity to the VM, which violates the [AGENTS.md](../../../AGENTS.md) rule that every agent commit and PR is authored by `jimhillr-agt`.

## Steps

### 1. Allow-list required hosts in Antigravity (one-time)

Open Antigravity's global **network access permissions** and set every host below to **Allow** (always permitted).

> [!IMPORTANT]
> Setting hosts to **Ask** does not work for cloud VM shell commands (`git`, `cargo`, `curl`) or non-interactive `/home/antigravity/env-setup.sh` runs — DNS resolution fails with `Could not resolve host` unless each host is set to **Allow**.

**Required for anonymous clone, `chores`, `genai`, Rust builds, secret management auth, and dual-forge pushes:**

| Host | Purpose |
| --- | --- |
| `github.com` | Anonymous HTTPS clone/fetch and `jimhillr-agt` pushes |
| `api.github.com` | GitHub REST API reads with the read-only token (`genai bootstrap`, CI status checks); writes go through secret management |
| `gitlab.com` | Dual-forge pushes (`chores creds push`, sent with `-o ci.skip`) |
| `jimhillr-secrets.jim-hill-r.workers.dev` | secret management (`/device/*` session login/refresh and `/mint` 1-hour forge tokens) |
| `index.crates.io` | Cargo sparse registry index |
| `static.crates.io` | Cargo crate downloads |
| `static.rust-lang.org` | Rust toolchain/target downloads if needed |

**Optional (only if you want `mise`, git hooks, or local Playwright/npm inside the VM):**

| Host | Purpose |
| --- | --- |
| `registry.npmjs.org` | `npm ci` for Playwright e2e tests and `lefthook` fallback |
| `mise.run` | `mise` installer |
| `mise-versions.jdx.dev` | `mise` tool version resolution |
| `objects.githubusercontent.com` | GitHub release asset downloads (`mise`, `lefthook`) |

Without the optional hosts, Rust CI (`cargo fmt`, `cargo clippy`, `cargo build`, `cargo test`, `wasm32-unknown-unknown` checks) and `bash standards/scripts/audit.sh` still run locally, and Playwright/npm checks run in GitHub Actions PR CI (following the fallback in [standards/docs/git-hooks.md](../git-hooks.md)).

### 2. Persist `/home/antigravity/env-setup.sh` (one-time)

Start a Gemini/Antigravity session for this project, save the idempotent setup script below to `/home/antigravity/env-setup.sh`, and run `bash /home/antigravity/env-setup.sh` **twice in a row** to confirm both runs exit `0`. When the turn ends, Antigravity persists `/home/antigravity/env-setup.sh` and runs it automatically whenever a new cloud VM starts.

```bash
#!/usr/bin/env bash
set -euo pipefail

# Ensure non-interactive bash shells (which source ~/.bashrc via BASH_ENV)
# pick up PATH exports.
sed -i '/case \$- in/,/esac/d' "$HOME/.bashrc" 2>/dev/null || true
mkdir -p "$HOME/.local/bin"
grep -qxF 'export PATH="$HOME/.local/bin:$PATH"' "$HOME/.bashrc" \
  || echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.bashrc"
export PATH="$HOME/.local/bin:$PATH"

REPO_DIR="$HOME/jimhillr/monorepo"
REPO_URL="https://github.com/jimhillr/monorepo.git"
CHORES_MANIFEST="$REPO_DIR/chores/Cargo.toml"
CHORES_BIN="$REPO_DIR/chores/target/debug/chores"
GENAI_MANIFEST="$REPO_DIR/genai/Cargo.toml"
GENAI_BIN="$REPO_DIR/genai/target/debug/genai"

# 1. Clone jimhillr/monorepo anonymously if not already present.
mkdir -p "$(dirname "$REPO_DIR")"
if [ ! -d "$REPO_DIR/.git" ]; then
  GIT_TERMINAL_PROMPT=0 git clone "$REPO_URL" "$REPO_DIR"
fi

# 2. Link ~/.agents/skills so Antigravity discovers repo skills globally.
mkdir -p "$HOME/.agents"
ln -sfn "$REPO_DIR/.agents/skills" "$HOME/.agents/skills"

# 3. Configure agent git identity (forge decision 0005), overriding /etc/gitconfig.
git config --global user.name "jimhillr-agt"
git config --global user.email "agt@jimhillr.com"

# 4. Build chores and genai, wire up jimhillr-agt git credentials and remotes.
#    If chores fails to compile on the current main commit, still clear the
#    default devbox GitHub user helper and configure the chores creds helper
#    and remotes so git never falls back to a personal GitHub helper.
configure_git_creds_fallback() {
  local host key
  for host in github.com gitlab.com; do
    key="credential.https://${host}.helper"
    git config --global --unset-all "$key" 2>/dev/null || true
    git config --global --add "$key" ""
    git config --global --add "$key" "!'$CHORES_BIN' creds"
  done
  git -C "$REPO_DIR" remote get-url github >/dev/null 2>&1 \
    || git -C "$REPO_DIR" remote add github "https://github.com/jimhillr/monorepo.git"
  git -C "$REPO_DIR" remote get-url gitlab >/dev/null 2>&1 \
    || git -C "$REPO_DIR" remote add gitlab "https://gitlab.com/jim.hill.r/monorepo.git"
}

if cargo build --manifest-path "$CHORES_MANIFEST"; then
  ln -sfn "$CHORES_BIN" "$HOME/.local/bin/chores"
  (cd "$REPO_DIR" && "$CHORES_BIN" creds setup)
else
  echo "env-setup: warning: failed to build chores; configured jimhillr-agt git credential helpers and remotes anyway" >&2
  configure_git_creds_fallback
fi

if [ -f "$GENAI_MANIFEST" ]; then
  if cargo build --manifest-path "$GENAI_MANIFEST" -p genai_cli; then
    ln -sfn "$GENAI_BIN" "$HOME/.local/bin/genai"
  else
    echo "env-setup: warning: failed to build genai; run via cargo run when needed" >&2
  fi
fi
```

### 3. Authenticate a session with `chores creds login` (per new session or every 5 days)

Each fresh cloud VM starts without a cached secrets session. When `/start-orchestrator` (`genai bootstrap --fetch`) reports `status: needs_login` — or when authenticating manually:

1. Run in the VM:
   ```bash
   chores creds login --label antigravity
   ```
2. Open the printed `https://secrets.jimhillr.com/admin/approve?code=XXXX-XXXX` URL in your browser (if you open `/admin/approve` directly without `?code=...`, paste the 8-character code shown by `chores creds login`).
3. Sign in through Cloudflare Access and tap **Approve session**.
4. The terminal exits `0`, prints the active session ID, and saves `~/.cache/jimhillr/creds/session.json` (`0600`). Access tokens last 24 hours and refresh automatically up to a 5-day hard cap.

### 4. Working in a Gemini session

1. **Orchestrate multiple workers in one step:** open any conversation and run `/start-orchestrator` (from `.agents/skills/start-orchestrator/SKILL.md`), or run `genai bootstrap --fetch`. This verifies repo state and credentials, counts active `jimhillr-agt` draft PRs, picks balanced tasks via `chores next-task`, isolates each worker in its own `git worktree` under `~/worktrees/<slug>`, and passes explicit `Model: "pro"` or `Model: "flash"` per task (avoiding Plan-Execute `inherit` degradation).
2. **Or pick one task directly:** Run `chores next-task` and follow `.agents/skills/start-a-new-task/SKILL.md` on a descriptive branch (`antigravity/<short-slug>`) off `origin/main`.
3. **Run local checks before pushing:**
   - Rust crates: `cargo fmt --all -- --check`, `cargo clippy -- -D warnings`, `cargo build`, `cargo test` (and `cargo check -p <web-pkg> --target wasm32-unknown-unknown` for Dioxus web apps), plus `chores quality --check --project <project>`.
   - Repo audit: `bash standards/scripts/audit.sh`.
   - Note any checks that could not run locally (such as Playwright when `registry.npmjs.org` is not allow-listed) in the PR's `## Details` section.
4. **Push and open a PR on one forge only:**
   - Generate and check the PR body with `chores pr-body --base origin/main ... --out <scratch-file>`.
   - Push the branch through the relay with `chores creds push`; secret management sends it to the forge it picks for the branch (forge decision 0014). Sessions hold no GitHub write token.
   - Open the draft PR on **GitHub only** with `chores creds pr --title "<title>" --body-file <scratch-file>`. Never open a duplicate GitLab MR — once approved with green checks, the merger service lands the single squash commit to `main` on both forges ([standards/docs/pull-requests.md](../pull-requests.md#one-forge-per-pull-request)).
5. **Watch CI and mark ready:**
   - Check GitHub Actions status via `chores creds change checks <branch>`, or the read-only `chores creds token github.com` piped into `curl -K -` (never echo tokens or pass them in command arguments).
   - Once all checks are green, mark the PR ready for review with `chores creds change update <branch> --ready`. Never approve your own PR or enable auto-merge.

## Where secrets go

None in `/home/antigravity/env-setup.sh`, git, or chat transcripts.

- Only per-session credentials live in the VM at `~/.cache/jimhillr/creds/session.json` (`0600`), alongside short-lived 1-hour forge tokens cached in `~/.cache/jimhillr/creds/`.
- Secret management stores only SHA-256 hashes of session and refresh tokens and can revoke any individual session immediately at `https://secrets.jimhillr.com/admin/sessions`.

## Common gotchas

- **`Could not resolve host` on `git`, `cargo`, or `curl`:** The host is set to **Ask** instead of **Allow** in Antigravity's global network access permissions.
- **`git` uses `Antigravity <noreply@github.com>` or prompts for personal GitHub auth:** Re-run `bash /home/antigravity/env-setup.sh` so `~/.gitconfig` overrides `/etc/gitconfig` with `jimhillr-agt` and clears `git-credential-github-token`.
- **`/start-orchestrator` is not found in a new conversation:** Re-run `bash /home/antigravity/env-setup.sh` so `~/.agents/skills` points to `~/jimhillr/monorepo/.agents/skills`.
- **GitHub API returns HTTP 403 rate-limit exceeded:** Unauthenticated `curl` calls to `api.github.com` share a 60 req/hr IP limit. Pipe an Authorization header on stdin instead:
  ```bash
  printf 'header = "Authorization: Bearer %s"\n' "$(chores creds token github.com)" \
    | curl -sS -K - "https://api.github.com/repos/jimhillr/monorepo/..."
  ```
- **`cargo clippy --all-targets` fails on pre-existing test `.unwrap()` calls:** Match CI (`standards/tasks/rust.toml`, `standards/tasks/dioxus-web.toml`) and run `cargo clippy -- -D warnings`.
- **Opening a duplicate GitLab MR alongside a GitHub PR:** Don't — close the duplicate (`chores forge mr update <iid> --repo gitlab --close`) and keep only the GitHub PR open so the merger service handles landing to both forges cleanly.

## Verify

Run these checks in a fresh Gemini/Antigravity session after approving `chores creds login`:

```bash
# 1. Confirm setup script is idempotent and chores, genai, and skills symlink are ready
bash /home/antigravity/env-setup.sh
which chores genai
readlink "$HOME/.agents/skills"

# 2. Confirm git identity and credential helpers override /etc/gitconfig
git -C ~/jimhillr/monorepo config --list --show-origin | grep -E 'user\.|credential\.'

# 3. Confirm secret management token minting for both forges (without printing token values)
chores creds token github.com >/dev/null && echo "github mint ok"
chores creds token gitlab.com >/dev/null && echo "gitlab mint ok"

# 4. Confirm genai profiles and orchestrator bootstrap run cleanly
genai agents --check
genai bootstrap --fetch
```

Expected results:
- `which chores genai` prints `/home/antigravity/.local/bin/chores` and `/home/antigravity/.local/bin/genai`.
- `readlink "$HOME/.agents/skills"` prints `/home/antigravity/jimhillr/monorepo/.agents/skills`.
- `user.name=jimhillr-agt` and `user.email=agt@jimhillr.com` in `~/.gitconfig`, and both `github.com` and `gitlab.com` credential helpers start with `""` followed by `!'.../chores' creds`.
- Both `github mint ok` and `gitlab mint ok` print with exit code `0`.
- `genai agents --check` and `genai bootstrap --fetch` exit `0` with `status: ready`.

## Undo or rotate

- **Revoke one session immediately:** Open `https://secrets.jimhillr.com/admin/sessions` in a browser and click **Revoke**. The VM's `session.json` is cleared automatically on the next secrets call.
- **Tear down Gemini/Antigravity access:** Remove `/home/antigravity/env-setup.sh` from the Antigravity project configuration, revoke any active sessions at `/admin/sessions`, and remove the allow-listed hosts in Antigravity's network permissions. No static credentials need rotating because none are stored in Antigravity.
