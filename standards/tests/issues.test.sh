#!/usr/bin/env bash
# Tests ISS-004, ISS-005 and ISS-006 in standards/scripts/issues.sh in a throwaway
# repo: a human task needs the Requirement, Why and Runbook sections, a
# `runbook` field naming a runbook that exists, and an `id` no other task
# uses; no agent issue sits in the root issues/ folder; `user-hazard` is a level, listed first, and `polish` last; and --human lists blocked and low-priority tasks last.
#   bash standards/tests/issues.test.sh
set -uo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=$work/repo
failures=0

mkdir -p "$repo/standards/scripts" "$repo/standards/docs/runbooks" "$repo/issues/human"
cp "$root/standards/scripts/issues.sh" "$repo/standards/scripts/"
echo '# Do it' >"$repo/standards/docs/runbooks/do-it.md"
git -C "$repo" init -q

task() { # task FILE RUNBOOK [SECTIONS...]: write a human task. ID (default
  # HUM-0001, empty for none) and FM (extra front matter lines) adjust it.
  local f=$1 rb=$2 id=${ID-HUM-0001}
  shift 2
  {
    printf -- '---\n'
    [ -n "$id" ] && echo "id: $id"
    [ -n "${FM:-}" ] && printf '%s\n' "$FM"
    printf -- 'added: 2026-11-27\n'
    [ -n "$rb" ] && echo "runbook: $rb"
    printf -- '---\n\n'
    for s in "$@"; do printf '## %s\n\nText.\n\n' "$s"; done
  } >"$repo/issues/human/$f"
}

# expect NAME WANT_EXIT WANT_TEXT: run --check and compare.
expect() {
  local out code
  out=$(cd "$repo" && bash standards/scripts/issues.sh --check 2>&1)
  code=$?
  if [ "$code" != "$2" ] || ! grep -qF -- "$3" <<<"$out"; then
    echo "FAIL $1: exit $code, output:"
    echo "$out"
    failures=$((failures + 1))
  else
    echo "ok   $1"
  fi
  rm -f "$repo"/issues/human/*.md
}

all=("Requirement" "Why it can't be automated" "Runbook")
task good.md standards/docs/runbooks/do-it.md "${all[@]}"
expect "a complete task passes" 0 ""

task no-why.md standards/docs/runbooks/do-it.md "Requirement" "Runbook"
expect "missing why fails" 1 "needs a '## Why it can't be automated' section"

task no-field.md "" "${all[@]}"
expect "missing runbook field fails" 1 "needs 'runbook: standards/docs/runbooks/<name>.md'"

task gone.md standards/docs/runbooks/nope.md "${all[@]}"
expect "missing runbook file fails" 1 "runbook standards/docs/runbooks/nope.md doesn't exist"

task elsewhere.md docs/do-it.md "${all[@]}"
expect "runbook outside the folder fails" 1 "must be a file in standards/docs/runbooks/"

ID= task no-id.md standards/docs/runbooks/do-it.md "${all[@]}"
expect "missing id fails" 1 "needs 'id: HUM-XXXX'"

ID=HUM-00I1 task bad-id.md standards/docs/runbooks/do-it.md "${all[@]}"
expect "an id with I fails" 1 "needs 'id: HUM-XXXX'"

task a.md standards/docs/runbooks/do-it.md "${all[@]}"
task b.md standards/docs/runbooks/do-it.md "${all[@]}"
expect "a shared id fails" 1 "id HUM-0001 is already used by issues/human/a.md"

FM="priority: low" task low.md standards/docs/runbooks/do-it.md "${all[@]}"
expect "an unknown priority fails" 1 "'priority' must be priority or backlog"

FM="blocked:" task empty.md standards/docs/runbooks/do-it.md "${all[@]}"
expect "an empty blocked fails" 1 "'blocked' must say what it waits on"

agent_issue() { # agent_issue FILE: write a well-formed agent issue.
  mkdir -p "$(dirname "$repo/$1")"
  printf -- '---\nkind: todo\npriority: backlog\nadded: 2026-12-26\n---\n\nDo it.\n' >"$repo/$1"
}
echo '# Issues' >"$repo/issues/README.md"
agent_issue pane/issues/owned.md
expect "an issue in its project and a root README pass" 0 ""
agent_issue issues/repo-wide.md
expect "an issue in the root folder fails" 1 "error[ISS-006] issues/repo-wide.md"
rm -f "$repo/issues/repo-wide.md"

sed -i 's/^priority: .*/priority: polish/' "$repo/pane/issues/owned.md"
expect "a polish issue passes" 0 ""
agent_issue zoo/issues/later.md
first=$(cd "$repo" && bash standards/scripts/issues.sh | cut -d' ' -f2,4 | head -1)
if [ "$first" = "[backlog] zoo/issues/later.md:" ]; then
  echo "ok   polish is listed last"
else
  echo "FAIL polish order: $first"
  failures=$((failures + 1))
fi
sed -i 's/^priority: .*/priority: user-hazard/' "$repo/zoo/issues/later.md"
agent_issue pane/issues/first.md
sed -i 's/^priority: .*/priority: priority/' "$repo/pane/issues/first.md"
expect "a user-hazard issue passes" 0 ""
first=$(cd "$repo" && bash standards/scripts/issues.sh | cut -d' ' -f2,4 | head -1)
if [ "$first" = "[user-hazard] zoo/issues/later.md:" ]; then
  echo "ok   a user hazard is listed first"
else
  echo "FAIL user hazard order: $first"
  failures=$((failures + 1))
fi
rm -f "$repo/pane/issues/first.md"
sed -i 's/^priority: .*/priority: someday/' "$repo/pane/issues/owned.md"
expect "an unknown agent priority fails" 1 "'priority' must be user-hazard, priority, backlog or polish"
rm -f "$repo/pane/issues/owned.md" "$repo/zoo/issues/later.md"

# --human: open tasks oldest first, then low priority, then blocked.
ID=HUM-000A FM="blocked: waiting on a lawyer" task a-blocked.md standards/docs/runbooks/do-it.md "${all[@]}"
ID=HUM-000B FM="priority: backlog" task b-low.md standards/docs/runbooks/do-it.md "${all[@]}"
ID=HUM-000C task c-open.md standards/docs/runbooks/do-it.md "${all[@]}"
out=$(cd "$repo" && bash standards/scripts/issues.sh --human | cut -c1-11)
want=$'- HUM-000C \n- HUM-000B \n- HUM-000A '
if [ "$out" = "$want" ]; then
  echo "ok   --human sorts blocked and low priority last"
else
  echo "FAIL --human order: $out"
  failures=$((failures + 1))
fi
rm -f "$repo"/issues/human/*.md

if [ "$failures" -gt 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
