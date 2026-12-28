#!/usr/bin/env bash
# List or check the issue files (one Markdown file per issue, see
# standards/docs/issue-management.md). The list is generated on demand and
# never committed, so it can't cause merge conflicts.
#
#   issues.sh            Agent issues: user hazards first, then priority, backlog
#                        and polish, by project, epic and order.
#   issues.sh --human    Human issues (issues/human/) with their IDs, oldest
#                        first, then low priority (`priority: backlog`),
#                        then blocked (`blocked: <what it waits on>`), then
#                        on hold (`hold: <why>`).
#   issues.sh --check    Validate every issue file; used by the audit.
#
#   ISS-001  ISSUES.md and HUMAN_ISSUES.md are retired: no such file exists.
#   ISS-002  Every issue file starts with front matter and has the required
#            fields with allowed values.
#   ISS-003  Human tasks (tag `human`) live only in issues/human/.
#   ISS-004  Every human task has `## Requirement`, `## Why it can't be
#            automated` and `## Runbook` sections, and a `runbook` front
#            matter field naming a file in standards/docs/runbooks/ that
#            exists.
#   ISS-005  Every human task has an `id: HUM-XXXX` front matter field (four
#            Crockford base32 characters) that no other human task uses, so
#            Jim can name it; `project`, if set, is a top-level project (a
#            folder with docs/project.toml), so pane can show the task with
#            it; `priority`, if set, is priority or backlog, and
#            `blocked`, if set, says what the task waits on, and `hold`, if
#            set, says why Jim put the task on hold.
#            `chores new-human-task` assigns one, `chores human-ids --write`
#            adds missing ones.
#   ISS-006  Every issue is in the project that owns it: the root issues/
#            folder holds only README.md and human/.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

mode=${1:-list}

# Issue files: */issues/*.md and issues/human/*.md, never README.md. Tracked
# and new (untracked, not ignored) files both count, so the list is right
# before a commit.
issue_files() {
  git ls-files --cached --others --exclude-standard -- 'issues/*.md' '*/issues/*.md' |
    grep -v '/README\.md$' | grep -v '^README\.md$' | sort -u |
    while IFS= read -r f; do [ -f "$f" ] && echo "$f"; done
}

# Prints one tab-separated record per file:
# path, kind, priority, tags, epic, order, added, unblocks, first body line
# (headings skipped), runbook, which of the three human task sections are
# present (r, w and b for Requirement, Why and Runbook), id, blocked, whether
# blocked is set, hold, whether hold is set, project, and whether project is
# set.
records() {
  issue_files | while IFS= read -r f; do
    awk -v file="$f" '
      function val(s) {
        sub(/^[^:]*:[ \t]*/, "", s)
        if (s ~ /^".*"$/) { s = substr(s, 2, length(s) - 2); gsub(/\\"/, "\"", s) }
        gsub(/\t/, " ", s)
        return s
      }
      NR == 1 { if ($0 != "---") { bad = 1; exit } fm = 1; next }
      fm && $0 == "---" { fm = 0; next }
      fm {
        key = $0; sub(/:.*/, "", key)
        f[key] = val($0)
        next
      }
      !fm && /^## Requirement[ \t]*$/ { sections = sections "r" }
      !fm && /^## Why it can.t be automated[ \t]*$/ { sections = sections "w" }
      !fm && /^## Runbook[ \t]*$/ { sections = sections "b" }
      !fm && body == "" && $0 != "" && $0 !~ /^#/ { body = $0 }
      END {
        if (bad || fm) { printf "%s\037BAD\n", file; exit }
        gsub(/\t/, " ", body)
        has_blocked = ("blocked" in f) ? "y" : ""
        has_hold = ("hold" in f) ? "y" : ""
        has_project = ("project" in f) ? "y" : ""
        printf "%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\n", file, f["kind"], f["priority"], f["tags"], f["epic"], f["order"], f["added"], f["unblocks"], body, f["runbook"], sections, f["id"], f["blocked"], has_blocked, f["hold"], has_hold, f["project"], has_project
      }' "$f"
  done
}

check() {
  local errors=0
  err() { echo "error[$1] $2"; errors=$((errors + 1)); }
  while IFS= read -r f; do
    err ISS-001 "$f: ISSUES.md files are retired; make one file per issue in an issues/ folder"
  done < <(git ls-files -- 'ISSUES.md' '*/ISSUES.md' 'HUMAN_ISSUES.md')
  local -A ids=()
  while IFS=$'\037' read -r path kind priority tags _epic order added _unblocks body runbook sections id blocked has_blocked hold has_hold project has_project; do
    if [ "$kind" = BAD ]; then
      err ISS-002 "$path: must start with front matter between two '---' lines"
      continue
    fi
    if [[ "$path" =~ ^issues/[^/]+$ ]]; then
      err ISS-006 "$path: move it to the issues/ folder of the project that owns it (standards/docs/issue-management.md, 'Which project owns an issue')"
    fi
    [[ "$added" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || err ISS-002 "$path: 'added' must be a YYYY-MM-DD date"
    [ -n "$body" ] || err ISS-002 "$path: says nothing after the front matter"
    if [[ "$path" == issues/human/* ]]; then
      [[ "$sections" == *r* ]] || err ISS-004 "$path: needs a '## Requirement' section: what to do and what it unblocks"
      [[ "$sections" == *w* ]] || err ISS-004 "$path: needs a '## Why it can't be automated' section"
      [[ "$sections" == *b* ]] || err ISS-004 "$path: needs a '## Runbook' section linking its runbook"
      if [ -z "$runbook" ]; then
        err ISS-004 "$path: needs 'runbook: standards/docs/runbooks/<name>.md' in its front matter"
      elif [[ "$runbook" != standards/docs/runbooks/*.md ]]; then
        err ISS-004 "$path: 'runbook' must be a file in standards/docs/runbooks/ (from the repo root)"
      elif [ ! -f "$runbook" ]; then
        err ISS-004 "$path: runbook $runbook doesn't exist"
      fi
      if [[ ! "$id" =~ ^HUM-[0-9A-HJKMNP-TV-Z]{4}$ ]]; then
        err ISS-005 "$path: needs 'id: HUM-XXXX' in its front matter (run 'cargo run -q --manifest-path chores/Cargo.toml -- human-ids --write')"
      elif [ -n "${ids[$id]:-}" ]; then
        err ISS-005 "$path: id $id is already used by ${ids[$id]}; give one of them another (delete its id and run 'cargo run -q --manifest-path chores/Cargo.toml -- human-ids --write')"
      else
        ids[$id]=$path
      fi
      [[ -z "$priority" || "$priority" =~ ^(priority|backlog)$ ]] || err ISS-005 "$path: 'priority' must be priority or backlog (low), or left out"
      [[ -z "$has_project" || ("$project" =~ ^[a-z0-9_]+$ && -f "$project/docs/project.toml") ]] || err ISS-005 "$path: 'project' must be a top-level project (a folder with docs/project.toml), or be left out for a task about the whole repo"
      [[ -z "$has_blocked" || -n "$blocked" ]] || err ISS-005 "$path: 'blocked' must say what it waits on, or be left out"
      [[ -z "$has_hold" || -n "$hold" ]] || err ISS-005 "$path: 'hold' must say why the task is on hold, or be left out"
      continue
    fi
    [[ "$kind" =~ ^(todo|fix)$ ]] || err ISS-002 "$path: 'kind' must be todo or fix"
    [[ "$priority" =~ ^(user-hazard|priority|backlog|polish)$ ]] || err ISS-002 "$path: 'priority' must be user-hazard, priority, backlog or polish"
    [[ -z "$order" || "$order" =~ ^[0-9]+$ ]] || err ISS-002 "$path: 'order' must be a whole number"
    local t
    for t in $(echo "$tags" | tr -d '[]' | tr ',' ' '); do
      case "$t" in
        agent-generated | agent-ignore) ;;
        human) err ISS-003 "$path: tasks for a person go in issues/human/" ;;
        *) err ISS-002 "$path: unknown tag '$t' (agent-generated or agent-ignore)" ;;
      esac
    done
  done < <(records)
  if [ "$errors" -gt 0 ]; then
    echo "issues: $errors error(s)"
    return 1
  fi
}

case "$mode" in
  --check) check ;;
  --human)
    records | awk -F'\037' '$1 ~ /^issues\/human\// { print ($15 != "" ? 3 : $13 != "" ? 2 : ($3 == "backlog" ? 1 : 0)) "\037" $7 "\037" $0 }' | sort |
      while IFS=$'\037' read -r _ _ path _ priority _ _ _ added unblocks body runbook _ id blocked _ hold _ project _; do
        low=""
        [ "$priority" = backlog ] && low=" (low priority)"
        [ -n "$blocked" ] && low=" (blocked: $blocked)"
        [ -n "$hold" ] && low=" (on hold: $hold)"
        echo "- ${id:-HUM-????} $added$low ${project:+[$project] }$path: $body${unblocks:+ (Unblocks $unblocks.)}${runbook:+ Runbook: $runbook}"
      done
    ;;
  list | --list)
    records | awk -F'\037' '$1 !~ /^issues\/human\// && $2 != "BAD"' |
      awk -F'\037' 'BEGIN { OFS = "\037" } {
        dir = $1; sub(/\/?issues\/[^\/]*$/, "", dir); if (dir == "") dir = "(repo)"
        rank = ($3 == "user-hazard") ? 0 : ($3 == "priority") ? 1 : ($3 == "polish") ? 3 : 2
        epic = $5; sub(/ \/ .*/, "", epic)
        printf "%d\037%s\037%s\037%08d\037%s\n", rank, dir, epic, ($6 == "" ? 99999999 : $6), $0
      }' | sort -t$'\037' -k1,1n -k2,2 -k3,3 -k4,4n -k5,5 |
      while IFS=$'\037' read -r _ dir _ _ path kind priority tags epic _ _ _ body _ _; do
        extra=${tags:+ $tags}
        echo "- [$priority] $(echo "$kind" | tr a-z A-Z)$extra $path${epic:+ ($epic)}: $body"
      done
    ;;
  *)
    echo "usage: issues.sh [--human | --check]" >&2
    exit 2
    ;;
esac
