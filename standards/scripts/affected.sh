#!/usr/bin/env bash
# Print a JSON array of project directories (dirs with a mise.toml, other than
# the repo root) that changes since BASE touch.
#
#   affected.sh [--all] [--changed-only] [--deploy] [--with-docs] [BASE | --files]
#
# BASE defaults to $AFFECTED_BASE, then origin/main. An empty BASE, or one of
# all zeros (a new branch push), lists every project. With --files the changed
# paths are read from stdin, one per line, instead of from git.
#
# A project is affected when:
#   - a changed file is inside it and in no deeper project;
#   - a shared task file it includes (standards/tasks/<type>.toml) changed;
#   - a Cargo path dependency of it changed. Path dependencies are read from
#     every Cargo.toml in the project and in the directories above it, so a
#     workspace member sees the workspace's path dependencies;
#   - a directory named on an `# affected-by: <dir>` line in its mise.toml
#     changed, or is itself an affected project (for example a cloudflare
#     project names the web app it deploys). The entry may be a glob, such
#     as `../../*/docs/public.toml` (`*` also matches `/`);
#   - code in it reads a changed docs file (see below).
# Docs don't build (Jim, 2026-12-08: "we should not do code builds if only
# docs change, with the exception of any .md files that are used in
# buildable artifacts"). A docs file is one under a project's docs/ or
# issues/, or a Markdown file at the project's top (README.md), except
# docs/requirements.md and docs/requirements/, which the project's evals
# check. A change to
# one affects no project by itself, only the projects whose code reads it,
# found two ways:
#   - derived: code that compiles it in (`include_str!`, `include_bytes!`,
#     `cargo:rerun-if-changed`) is affected, wherever it is;
#   - declared: code that reads it at run or test time (a test that checks
#     a generated doc is current, a site that renders it) names it on an
#     `# affected-by:` line, which may name the project's own files
#     (`# affected-by: docs/contrast.md`).
# A dir on an `affected-by` line that is itself a project doesn't count its
# docs files as changes; a file, glob or other dir does. The nightly runs
# check every project, so a reader nobody declared fails within a day. With
# --with-docs (or AFFECTED_WITH_DOCS=1) a docs file
# affects its project as before: the audit's per-project cost and threat
# checks use that list, since they read docs/cost.toml and docs/threat.toml.
# Changes to the root mise.toml, standards/scripts/ or the mise CI workflows
# affect every project, except with --changed-only (or AFFECTED_CHANGED_ONLY=1),
# which PR CI and the git hooks use. Then such a change affects only:
#   - the projects that test those files (`standards` and `jimhillr`, through
#     their own paths and affected-by lines);
#   - for a script in standards/scripts/, the projects whose mise.toml or
#     included standards/tasks file names it.
# Pull requests and pushes to main use it; the nightly runs check every
# project.
# With --deploy (or AFFECTED_DEPLOY=1), which push-main.yml uses, projects
# whose mise.toml has a `# deploy-on-every-push` line are always listed, for
# sites built from the whole repo (pane's snapshot).
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

all_flag="" changed_only="${AFFECTED_CHANGED_ONLY:-}" deploy="${AFFECTED_DEPLOY:-}"
with_docs="${AFFECTED_WITH_DOCS:-}"
[ "$with_docs" = 0 ] && with_docs=""
files_flag="" base_arg=""
while [ $# -gt 0 ]; do
  case "$1" in
    --all) all_flag=1 ;;
    --changed-only) changed_only=1 ;;
    --deploy) deploy=1 ;;
    --with-docs) with_docs=1 ;;
    --files) files_flag=1 ;;
    *) base_arg=$1 ;;
  esac
  shift
done

projects() {
  git ls-files -- '*/mise.toml' | xargs -r -n1 dirname | sort -u
}

to_json() { jq -R . | jq -cs .; }

if [ -n "$all_flag" ]; then
  projects | to_json
  exit 0
fi

if [ -n "$files_flag" ]; then
  mapfile -t changed
else
  base="${base_arg:-${AFFECTED_BASE:-origin/main}}"
  if [ -z "$base" ] || [[ "$base" =~ ^0+$ ]]; then
    projects | to_json
    exit 0
  fi
  mapfile -t changed < <(git diff --name-only "$base"...HEAD; git diff --name-only HEAD)
fi

mapfile -t all < <(projects)

# Normalise a path relative to the repo root.
norm() { realpath -m --relative-to=. "$1"; }

# Directories outside project $1 whose changes affect it.
watched_dirs() {
  local p=$1 f d dep
  {
    git ls-files -- "$p/Cargo.toml" "$p/**/Cargo.toml"
    d=$(dirname "$p")
    while [ "$d" != "." ]; do
      [ -f "$d/Cargo.toml" ] && echo "$d/Cargo.toml"
      d=$(dirname "$d")
    done
  } | while read -r f; do
    { grep -E '^[A-Za-z0-9_-]+ *= *\{[^}]*path *= *"' "$f" || true; } \
      | sed -E 's/.*path *= *"([^"]+)".*/\1/' \
      | while read -r dep; do norm "$(dirname "$f")/$dep"; done
  done
  { grep -E '^# *affected-by:' "$p/mise.toml" || true; } \
    | sed -E 's/^# *affected-by: *//' \
    | while read -r dep; do norm "$p/$dep"; done
}

# Whether project $1's mise.toml, or a standards/tasks file it includes,
# names the script $2.
uses_script() {
  local t
  grep -qF "$2" "$1/mise.toml" && return 0
  for t in $(grep -oE 'standards/tasks/[A-Za-z0-9_-]+\.toml' "$1/mise.toml" | sort -u); do
    [ -f "$t" ] && grep -qF "$2" "$t" && return 0
  done
  return 1
}

# The deepest project directory that contains path $1, if any.
owner() {
  local p best=""
  for p in "${all[@]}"; do
    case "$1" in
      "$p"/*) [ ${#p} -gt ${#best} ] && best=$p ;;
    esac
  done
  echo "$best"
}

# Whether $1, a path relative to its project, is a docs file.
is_docs() {
  case "$1" in
    docs/requirements.md|docs/requirements/*) return 1 ;;  # what the project's evals check
    docs/*|issues/*) return 0 ;;
    */*) return 1 ;;
    *.md) return 0 ;;
  esac
  return 1
}

# Code that compiles a docs file in: an include_str!, include_bytes! or
# cargo:rerun-if-changed line, outside docs and Markdown, naming the file.
# A literal path that resolves to another file doesn't count; one that can't
# be resolved (concat!, env!) does, so a doubtful match builds.
docs_readers() {
  local f=$1 line file text lit
  git grep -I -F -e "$(basename "$f")" -- . \
    ':(exclude,glob)**/docs/**' ':(exclude,glob)**/issues/**' ':(exclude,glob)**/*.md' \
    | grep -E 'include_(str|bytes)!|rerun-if-changed' \
    | while IFS= read -r line; do
      file=${line%%:*} text=${line#*:}
      text=${text#"${text%%[![:space:]]*}"}
      case "$text" in //*) continue ;; esac
      lit=$(sed -nE 's/.*include_(str|bytes)!\( *"([^"]+)" *\).*/\2/p' <<<"$text")
      if [ -n "$lit" ] && [ "$(norm "$(dirname "$file")/$lit")" != "$f" ]; then
        continue
      fi
      echo "$file"
    done | sort -u
}

declare -A hit=()
declare -A watch=()
declare -A is_project=()
docs_files=()
for p in "${all[@]}"; do is_project[$p]=1; done
for p in "${all[@]}"; do
  # Its own folders are already covered, but not its own docs files.
  watch[$p]=$(watched_dirs "$p" | while read -r w; do
    case "$w" in
      "$p") ;;
      "$p"/*) if is_docs "${w#"$p"/}"; then echo "$w"; fi ;;
      *) echo "$w" ;;
    esac
  done | sort -u || true)
done

for f in "${changed[@]}"; do
  [ -n "$f" ] || continue
  case "$f" in
    mise.toml|standards/scripts/*|.github/workflows/pull-request-ci.yml|.github/workflows/push-main.yml|.github/workflows/nightly-ci.yml|.github/workflows/weekly-cd.yml|.github/workflows/mise-projects.yml)
      if [ -z "$changed_only" ] || [ "$changed_only" = 0 ]; then
        for p in "${all[@]}"; do hit[$p]=1; done
        continue
      fi
      case "$f" in
        standards/scripts/*)
          for p in "${all[@]}"; do
            uses_script "$p" "$f" && hit[$p]=1
          done ;;
      esac ;;
    standards/tasks/*.toml)
      t=$(basename "$f")
      for p in "${all[@]}"; do
        grep -q "standards/tasks/$t" "$p/mise.toml" && hit[$p]=1
      done
      continue ;;
  esac
  best=$(owner "$f")
  [ -n "$best" ] || continue
  if [ -z "$with_docs" ] && is_docs "${f#"$best"/}"; then
    docs_files+=("$f")
    continue
  fi
  hit[$best]=1
done

# Projects whose code reads a changed docs file.
for f in "${docs_files[@]}"; do
  while read -r r; do
    o=$(owner "$r")
    [ -n "$o" ] && hit[$o]=1
  done < <(docs_readers "$f")
done

# Follow path dependencies and affected-by lines until nothing new is hit.
# Changed files plus every affected project's directory count as changes;
# a project's docs files count only for a watched entry that isn't a
# project (a file, a glob, another folder).
declare -A docs_set=()
for f in "${docs_files[@]}"; do docs_set[$f]=1; done
touched() {
  printf '%s\n' "${changed[@]}"
  for p in "${!hit[@]}"; do echo "$p/"; done
}
while :; do
  mapfile -t now < <(touched)
  added=0
  for p in "${all[@]}"; do
    [ -n "${hit[$p]:-}" ] && continue
    [ -n "${watch[$p]}" ] || continue
    while read -r w; do
      for f in "${now[@]}"; do
        [ -n "$f" ] || continue
        [ -n "${is_project[$w]:-}" ] && [ -n "${docs_set[$f]:-}" ] && continue
        case "$w" in
          *[*?[]*)
            # shellcheck disable=SC2053 # $w is a glob on purpose
            [[ $f == $w ]] || continue ;;
          *)
            case "$f" in
              "$w"/*|"$w") ;;
              *) continue ;;
            esac ;;
        esac
        hit[$p]=1; added=1; break 2
      done
    done <<< "${watch[$p]}"
  done
  [ $added -eq 1 ] || break
done

# Sites built from the whole repo deploy on every push to main.
if [ -n "$deploy" ] && [ "$deploy" != 0 ]; then
  for p in "${all[@]}"; do
    grep -qE '^# *deploy-on-every-push' "$p/mise.toml" && hit[$p]=1
  done
fi

printf '%s\n' "${!hit[@]}" | sed '/^$/d' | sort | to_json
