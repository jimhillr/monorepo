# Give every thread a current clone (environment setup script)

- **Kind:** one-time setting in the Claude `jimhillr` cloud environment; re-check when secret management URL changes
- **Time:** about 3 minutes, desktop browser
- **Cost:** $0
- **Design:** [forge decision 0014](../decisions/0014-app-only-push-through-broker.md), addendum 2

## What it's for

With no GitHub repository attached to the project, Claude doesn't clone for threads. This setup script gives every thread container a blobless clone of the repo at `/home/user/jimhillr`, fetches `main` at the start of every session, and points Claude at `AGENTS.md`, since a session starts outside the clone and wouldn't load it.

It clones through the relay (in secret management until forge decision 0015 moves it) (`/git/monorepo.git`), which picks whichever forge is up, so the script holds no token: the environment's network secret adds the agent key. Until the relay is deployed, it falls back to a shallow clone of GitLab with a secrets-minted token (a blobless clone would need that token again for every later blob fetch).

## Why a person

The environment's setup script is a claude.ai setting that no API or IaC we have can change.

## Steps

1. Claude project settings > cloud environment **jimhillr** > gear > **Setup script**. Paste this, replacing anything already there that clones the repo, and save:

```bash
set -u
DIR=/home/user/jimhillr
SECRETS=https://jimhillr-secrets.jim-hill-r.workers.dev
if [ ! -d "$DIR/.git" ]; then
  git clone -q --filter=blob:none "$SECRETS/git/monorepo.git" "$DIR" || {
    rm -rf "$DIR"
    TOK=$(curl -fsS -X POST "$SECRETS/mint" -H 'content-type: application/json' -d '{"host":"gitlab.com"}' | sed -E 's/.*"token":"([^"]+)".*/\1/')
    git -c http.extraHeader="Authorization: Basic $(printf 'oauth2:%s' "$TOK" | base64 -w0)" \
      clone -q --depth 50 https://gitlab.com/jim.hill.r/monorepo.git "$DIR"
    unset TOK
  }
fi
git -C "$DIR" config user.name Claude
git -C "$DIR" config user.email noreply@anthropic.com
mkdir -p /home/user/.claude
[ -f /home/user/.claude/CLAUDE.md ] || printf '%s\n' \
  'The jimhillr repo is cloned at /home/user/jimhillr. Read /home/user/jimhillr/AGENTS.md before any work and follow it; it holds all project rules.' \
  > /home/user/.claude/CLAUDE.md
[ -f /home/user/.claude/settings.json ] || printf '%s\n' \
  '{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"git -C /home/user/jimhillr fetch -q origin main 2>/dev/null || true"}]}]}}' \
  > /home/user/.claude/settings.json
exit 0
```

2. Tell the thread "done".

## Verify

A new thread runs `git -C /home/user/jimhillr log -1 origin/main` and sees today's main, and its first reply follows AGENTS.md (it posts a checklist and names the repo rules).

## Undo or change

Clear the setup script in the same place. Nothing is stored outside the container. No secret is involved: the script holds no key, and the fallback token lives only in the script's shell for one clone.
