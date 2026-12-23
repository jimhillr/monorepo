#!/usr/bin/env bash
# Decide whether the checked-out commit may deploy PROJECT. Two promises
# (deploy/docs/retros/2026-12-23-deploys-that-never-had-a-turn.md):
#   - an older commit never deploys over a newer one that is live;
#   - a steady stream of landings never keeps a project from deploying. A run
#     steps aside for a newer commit only while what is live was deployed
#     less than DEPLOY_MAX_WAIT_MINUTES (30) ago; after that the next run
#     deploys, though newer commits are still queued behind it.
#
#   deploy-check.sh [--last-look] PROJECT
#
# mise-projects.yml runs it once a project's job has its turn (one job per
# project deploys at a time), before anything is built, and with --last-look
# right before the upload, which only checks the first promise. Exit status:
#   0  deploy
#   3  skip, with the reason printed: HEAD is not on main, a newer commit is
#      live, or a newer commit on main affects PROJECT and its own run may
#      still go first (above)
#   4  undecided: a newer commit affects PROJECT and what is live can't be
#      read without the Cloudflare token. Ask again where the token is set;
#      there the answer is 0 or 3
#   other  error
#
# What is live comes from $DEPLOY_URL/version.json (deploy/AGENTS.md), and
# for a Worker that doesn't show it (pane is behind Cloudflare Access) from
# the DEPLOY_COMMIT and DEPLOY_TIME vars every Worker deploy sets, when
# CLOUDFLARE_API_TOKEN and CLOUDFLARE_ACCOUNT_ID are set. If neither can be
# read, a run steps aside for any newer commit, since it can't tell that it
# wouldn't undo a newer deploy.
#
# "Affects" is decided by affected.sh, run at main's tip against HEAD, so
# path dependencies and `# affected-by:` lines count too. It runs with the
# same flags as the push run's plan (push-main.yml: --changed-only and
# --deploy), so a change to standards/scripts/ alone doesn't skip deploys
# that its run then leaves out (Blue Eel, 2026-12-13). A project whose
# mise.toml has a `# deploy-on-every-push` line is affected by every commit.
set -euo pipefail

last_look=""
if [ "${1:-}" = "--last-look" ]; then
  last_look=1
  shift
fi
project=${1:?usage: deploy-check.sh [--last-look] PROJECT}
cd "$(git rev-parse --show-toplevel)"
max_wait=${DEPLOY_MAX_WAIT_MINUTES:-30}
depth=${DEPLOY_CHECK_DEPTH:-200}

live_commit="" live_time="" live_none=""

# Take "commit<newline>time" as what is live, if it names a full SHA.
take_live() {
  local commit time
  { read -r commit; read -r time; } <<<"$1"$'\n' || true
  [[ "$commit" =~ ^[0-9a-f]{40}$ ]] || return 1
  live_commit=$commit live_time=$time
}

read_live() {
  local answer body status name
  if [ -n "${DEPLOY_URL:-}" ]; then
    answer=$(curl -sS -L --max-time 10 --retry 2 -H 'Cache-Control: no-cache' \
      -A jimhillr-deploy "${DEPLOY_URL%/}/version.json" 2>/dev/null \
      | jq -r '.commit // "", .deployed_at // ""' 2>/dev/null) || answer=""
    take_live "$answer" && return 0
  fi
  [ -n "${CLOUDFLARE_API_TOKEN:-}" ] && [ -n "${CLOUDFLARE_ACCOUNT_ID:-}" ] || return 0
  grep -q 'standards/tasks/cloudflare-worker' "$project/mise.toml" 2>/dev/null || return 0
  name=$(sed -n 's/^name *= *"\(.*\)"/\1/p' "$project/wrangler.toml" 2>/dev/null | head -n 1)
  [ -n "$name" ] || return 0
  body=$(curl -sS --max-time 15 --retry 2 -K - -w '\n%{http_code}' \
    "https://api.cloudflare.com/client/v4/accounts/$CLOUDFLARE_ACCOUNT_ID/workers/scripts/$name/settings" \
    <<<"header = \"Authorization: Bearer $CLOUDFLARE_API_TOKEN\"" 2>/dev/null) || return 0
  status=${body##*$'\n'}
  if [ "$status" = 404 ]; then
    live_none=1
    return 0
  fi
  # Only these two vars leave jq; the other bindings' values never print.
  answer=$(jq -r '[.result.bindings[]? | select(.type == "plain_text") | {(.name): .text}] | add // {}
    | .DEPLOY_COMMIT // "", .DEPLOY_TIME // ""' <<<"${body%$'\n'*}" 2>/dev/null) || answer=""
  take_live "$answer" || true
}

head=$(git rev-parse HEAD)
# Read what is live before main, so a live commit that landed on main is
# always in the history fetched next.
read_live
git fetch --quiet --no-tags --depth="$depth" origin \
  +refs/heads/main:refs/remotes/origin/main
tip=$(git rev-parse refs/remotes/origin/main)

if ! git merge-base --is-ancestor "$head" "$tip" 2>/dev/null; then
  echo "skip: $head is not in the last $depth commits of main"
  exit 3
fi

# HEAD is in the fetched history, so every newer commit of main is too: a
# live commit that isn't there is older (or never landed), not newer.
if [ -n "$live_commit" ] && [ "$live_commit" != "$head" ] \
  && git merge-base --is-ancestor "$live_commit" "$tip" 2>/dev/null \
  && git merge-base --is-ancestor "$head" "$live_commit" 2>/dev/null; then
  echo "skip: $live_commit is live for $project, which is newer than $head and includes it"
  exit 3
fi

if [ -n "$last_look" ]; then
  echo "deploy: nothing newer than $head is live for $project"
  exit 0
fi

if [ "$head" = "$tip" ]; then
  echo "deploy: $head is the tip of main"
  exit 0
fi

newer=""
if grep -qE '^# *deploy-on-every-push' "$project/mise.toml" 2>/dev/null; then
  newer="$project deploys on every push"
else
  worktree=$(mktemp -d)
  trap 'git worktree remove --force "$worktree" >/dev/null 2>&1 || rm -rf "$worktree"' EXIT
  git worktree add --quiet --detach "$worktree" "$tip"
  affected=$(cd "$worktree" && AFFECTED_CHANGED_ONLY=1 AFFECTED_DEPLOY=1 \
    bash standards/scripts/affected.sh "$head")
  if jq -e --arg p "$project" 'index($p)' <<<"$affected" >/dev/null; then
    newer="a newer commit changes $project"
  fi
fi

if [ -z "$newer" ]; then
  echo "deploy: main moved to $tip, but nothing newer changes $project"
  exit 0
fi
if [ -n "$live_none" ]; then
  echo "deploy: main moved to $tip and $newer, but nothing is live for $project yet"
  exit 0
fi
if [ -z "$live_commit" ]; then
  if [ -z "${CLOUDFLARE_API_TOKEN:-}" ]; then
    echo "undecided: main moved to $tip and $newer, and what is live can't be read here"
    exit 4
  fi
  echo "skip: main moved to $tip and $newer; what is live can't be read, so that commit's run deploys it"
  exit 3
fi
if [ "$live_commit" = "$head" ]; then
  echo "skip: $head is already live for $project; main moved to $tip and $newer, so that commit's run deploys next"
  exit 3
fi
# A time that can't be read counts as long ago, so it never holds a deploy.
deployed=$(date -u -d "${live_time:-1970-01-01}" +%s 2>/dev/null || echo 0)
minutes=$((($(date -u +%s) - deployed) / 60))
if [ "$minutes" -ge "$max_wait" ]; then
  echo "deploy: main moved to $tip and $newer, but $project last deployed $minutes minutes ago ($live_commit), so this older run goes first"
  exit 0
fi
echo "skip: main moved to $tip and $newer; that commit's run deploys it ($project last deployed $minutes minutes ago)"
exit 3
