#!/usr/bin/env bash
# Code coverage (COV-001, standards/docs/testing.md#code-coverage).
#
#   coverage.sh run
#       In a project directory: runs its tests under cargo-llvm-cov and
#       writes one JSON line {project, commit, date, lines: {count, covered,
#       percent}} to $COVERAGE_RESULT (default target/coverage/coverage.json).
#       A project without a Cargo.toml has nothing to measure and is skipped.
#       Line coverage under $COVERAGE_MIN percent (default 85) fails the run
#       (COV-001), unless standards/coverage.toml lists the project with a
#       floor: then it is a warning, and a failure only more than 0.5 points
#       under that floor. A project with no lines has nothing to measure.
#       It builds the features the project's ci task gives `cargo test`.
#   coverage.sh projects
#       Prints the projects to measure as a JSON list, for the workflow's
#       matrix: each project with a Cargo.toml, except one that is a member
#       of another project's Cargo workspace (measuring both would count
#       its lines twice). A project nested in another but with its own
#       workspace, like forge/merger, is measured on its own.
#   coverage.sh check <project> <percent> <lines>
#       COV-001's verdict for one result, as run prints it; exits 1 on a
#       failure. $COVERAGE_BASELINE overrides the baseline file (for tests).
#   coverage.sh badge <label> <percent|none>
#       Prints a flat SVG badge: green from $COVERAGE_MIN, yellow from 60%, red below.
#   coverage.sh summarize <results.json...>
#       Prints the repo summary: every project's result and the total line
#       coverage over all of them (covered lines / lines).
#   coverage.sh store <results.json...>
#       Commits the results to the long-lived coverage-results data branch:
#       projects/<project>.json (latest), history/<yyyy-mm>.jsonl (every run),
#       summary.json, and the README badges badge.svg (total) and
#       badges/<project>.svg. A stored project that no longer has a
#       Cargo.toml on main (deleted or moved) is dropped from the total.
#       nightly-coverage.yml runs it with contents: write; like evals.sh
#       store, its only push is to that branch (SEC-007), never to main.
set -uo pipefail

root=$(git rev-parse --show-toplevel)
min=${COVERAGE_MIN:-85}
baseline=${COVERAGE_BASELINE:-$root/standards/coverage.toml}
# cargo-llvm-cov comes from PATH, or else mise downloads its release (`github:taiki-e/cargo-llvm-cov`).
# Pinned here, not in mise.toml [tools], so only coverage runs install it.
CARGO_LLVM_COV_VERSION=0.9.2

color() {
  awk -v p="$1" -v m="$min" 'BEGIN { if (p == "none") print "#9f9f9f"; else if (p >= m) print "#4c1"; else if (p >= 60) print "#dfb317"; else print "#e05d44" }'
}

badge() {
  local label=$1 pct=$2 value fill lw vw
  if [ "$pct" = none ]; then value="no data"; else value=$(printf '%.0f%%' "$pct"); fi
  fill=$(color "$pct")
  # About 6.5px per character in Verdana 11px, plus padding.
  lw=$(( ${#label} * 13 / 2 + 10 ))
  vw=$(( ${#value} * 13 / 2 + 10 ))
  cat <<SVG
<svg xmlns="http://www.w3.org/2000/svg" width="$((lw + vw))" height="20" role="img" aria-label="$label: $value"><title>$label: $value</title><linearGradient id="s" x2="0" y2="100%"><stop offset="0" stop-color="#bbb" stop-opacity=".1"/><stop offset="1" stop-opacity=".1"/></linearGradient><clipPath id="r"><rect width="$((lw + vw))" height="20" rx="3" fill="#fff"/></clipPath><g clip-path="url(#r)"><rect width="$lw" height="20" fill="#555"/><rect x="$lw" width="$vw" height="20" fill="$fill"/><rect width="$((lw + vw))" height="20" fill="url(#s)"/></g><g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" font-size="11"><text x="$((lw / 2))" y="14">$label</text><text x="$((lw + vw / 2))" y="14">$value</text></g></svg>
SVG
}

summarize() {
  cat "$@" | jq -s '
    (map(.lines.count) | add // 0) as $count
    | (map(.lines.covered) | add // 0) as $covered
    | {
        lines: {
          count: $count,
          covered: $covered,
          percent: (if $count > 0 then ($covered * 10000 / $count | round) / 100 else null end)
        },
        projects: (sort_by(.project) | map({project, percent: .lines.percent}))
      }'
}

slug() { echo "${1//\//-}"; }

# floor <project>: the project's floor in standards/coverage.toml, or nothing
# when it isn't listed there (so it must reach the minimum).
floor() {
  awk -v p="$1" -F' *= *' '
    /^\[/ { below = ($0 == "[below]"); next }
    below && NF == 2 && $1 !~ /^#/ { k = $1; gsub(/"/, "", k); if (k == p) { print $2 + 0; exit } }
  ' "$baseline"
}

# check <project> <percent> <lines>: COV-001's verdict for one result. Exits 1
# when the project fails the minimum (or its floor, if the baseline lists it).
check() {
  local project=$1 pct=$2 lines=$3 listed
  listed=$(floor "$project")
  if [ "$lines" -eq 0 ]; then
    echo "coverage: $project has no lines to measure"
  elif awk -v p="$pct" -v m="$min" 'BEGIN { exit !(p >= m) }'; then
    if [ -n "$listed" ]; then
      echo "::warning::COV-001 $project is at $pct%, over the $min% minimum: remove its line from standards/coverage.toml"
    fi
  elif [ -z "$listed" ]; then
    echo "::error::COV-001 $project line coverage is $pct%, under the $min% minimum (standards/docs/testing.md#code-coverage)"
    return 1
  elif awk -v p="$pct" -v f="$listed" 'BEGIN { exit !(p < f - 0.5) }'; then
    echo "::error::COV-001 $project line coverage is $pct%, more than 0.5 points under its $listed% floor in standards/coverage.toml"
    return 1
  else
    echo "::warning::COV-001 $project line coverage is $pct%, under the $min% minimum; its floor is $listed% (standards/coverage.toml)"
  fi
}

# test_features: the feature flags the project's ci task gives `cargo test`
# (`--all-features`, `--features a,b`), one word a line, or nothing: code and
# tests behind a feature count only when they are built.
test_features() {
  local flags
  [ -f mise.toml ] || return 0
  flags=$(grep -v '^ *#' mise.toml | grep -oE 'report cargo-test cargo test( --all-features| --features [A-Za-z0-9_,/-]+)' | head -n 1)
  flags=${flags#report cargo-test cargo test}
  [ -z "$flags" ] || tr ' ' '\n' <<<"${flags# }"
}

# member <outer> <inner>: the project <inner> is a package of <outer>'s Cargo
# workspace, so measuring <outer> already counts its lines.
member() {
  cargo metadata --quiet --no-deps --format-version 1 --manifest-path "$root/$1/Cargo.toml" 2>/dev/null |
    jq -e --arg m "$root/$2/Cargo.toml" 'any(.packages[]; .manifest_path == $m)' >/dev/null
}

case "${1:-}" in
  run)
    if [ ! -f Cargo.toml ]; then
      echo "coverage: no Cargo.toml in $PWD, nothing to measure"
      exit 0
    fi
    project=${PROJECT:-$(realpath --relative-to="$root" "$PWD")}
    result=${COVERAGE_RESULT:-target/coverage/coverage.json}
    mkdir -p "$(dirname "$result")"
    raw=$(mktemp)
    if command -v rustup >/dev/null; then
      rustup component add llvm-tools-preview >/dev/null 2>&1 || true
    fi
    if cargo llvm-cov --version >/dev/null 2>&1; then
      cmd=(cargo llvm-cov)
    else
      cmd=(mise exec "github:taiki-e/cargo-llvm-cov@$CARGO_LLVM_COV_VERSION" -- cargo llvm-cov)
    fi
    # The same tests as the project's ci task (`cargo test`, so a workspace's
    # default members and with the same features), and bevy games need a display.
    mapfile -t features < <(test_features)
    cmd+=(--summary-only --json --output-path "$raw" "${features[@]}")
    if command -v xvfb-run >/dev/null; then cmd=(xvfb-run -a "${cmd[@]}"); fi
    log=$(mktemp)
    # Streamed and kept, to tell "no coverage data" from failed tests
    # (xvfb-run sends stderr to stdout); pipefail keeps cargo's status.
    if ! "${cmd[@]}" 2>&1 | tee "$log"; then
      # A crate with no functions (a deploy-only project like
      # bear_down/cloudflare) leaves llvm-cov no coverage data at all once its
      # tests pass: that is a project with no lines, not a failure.
      if grep -q 'no coverage data found' "$log"; then
        echo '{"data":[{"totals":{"lines":{"count":0,"covered":0,"percent":0}}}]}' >"$raw"
      else
        echo "coverage: tests failed under cargo llvm-cov in $project" >&2
        exit 1
      fi
    fi
    rm -f "$log"
    jq -c --arg project "$project" --arg commit "${GITHUB_SHA:-$(git rev-parse HEAD)}" \
      --arg date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" '
      .data[0].totals.lines as $l
      | {project: $project, commit: $commit, date: $date,
         lines: {count: $l.count, covered: $l.covered, percent: (($l.percent * 100 | round) / 100)}}' \
      "$raw" >"$result"
    rm -f "$raw"
    pct=$(jq -r '.lines.percent' "$result")
    echo "coverage: $project $pct% of lines"
    if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
      { echo "| Project | Line coverage | Lines |"; echo "| --- | --- | --- |"; } >>"$GITHUB_STEP_SUMMARY"
      echo "| $project | $pct% | $(jq -r '"\(.lines.covered) of \(.lines.count)"' "$result") |" >>"$GITHUB_STEP_SUMMARY"
    fi
    check "$project" "$pct" "$(jq -r '.lines.count' "$result")" || exit 1
    ;;
  projects)
    cd "$root"
    rust=$(mise run --quiet //:projects | jq -r '.[]' | while read -r p; do
      if [ -f "$p/Cargo.toml" ]; then echo "$p"; fi
    done)
    while read -r p; do
      [ -n "$p" ] || continue
      nested=0
      while read -r q; do
        if [ -n "$q" ] && [[ "$p" == "$q/"* ]] && member "$q" "$p"; then nested=1; fi
      done <<<"$rust"
      if [ "$nested" -eq 0 ]; then echo "$p"; fi
    done <<<"$rust" | jq -R . | jq -cs .
    ;;
  badge)
    badge "${2:?label}" "${3:?percent}"
    ;;
  check)
    check "${2:?project}" "${3:?percent}" "${4:?lines}"
    ;;
  summarize)
    shift
    summarize "$@"
    ;;
  store)
    shift
    files=()
    for f in "$@"; do
      [ -s "$f" ] && files+=("$(realpath "$f")")
    done
    if [ ${#files[@]} -eq 0 ]; then
      echo "coverage: no results to store"
      exit 0
    fi
    set -e
    branch=coverage-results
    message="coverage: nightly run ${GITHUB_RUN_ID:-local}"
    work=$(mktemp -d)
    trap 'git -C "$root" worktree remove --force "$work" 2>/dev/null || true' EXIT
    for attempt in 1 2 3 4 5; do
      git -C "$root" worktree remove --force "$work" 2>/dev/null || rm -rf "$work"
      if git -C "$root" ls-remote --exit-code --heads origin "$branch" >/dev/null; then
        git -C "$root" fetch --quiet --depth=1 origin "+refs/heads/$branch:refs/remotes/origin/$branch"
        git -C "$root" worktree add --quiet --detach "$work" "origin/$branch"
      else
        # First run: an orphan branch that shares no history with main.
        git -C "$root" worktree add --quiet --detach "$work"
        git -C "$work" checkout --quiet --orphan "$branch"
        git -C "$work" rm -rfq --ignore-unmatch .
      fi
      mkdir -p "$work/projects" "$work/history" "$work/badges"
      month=$(date -u +%Y-%m)
      for f in "${files[@]}"; do
        project=$(jq -r '.project' "$f")
        cp "$f" "$work/projects/$(slug "$project").json"
        cat "$f" >>"$work/history/$month.jsonl"
        badge "coverage" "$(jq -r '.lines.percent // "none"' "$f")" >"$work/badges/$(slug "$project").svg"
      done
      # A project that was deleted or moved has no Cargo.toml on main any more:
      # drop its last result so it stops counting in the total.
      for f in "$work"/projects/*.json; do
        project=$(jq -r '.project' "$f")
        if [ ! -f "$root/$project/Cargo.toml" ]; then
          echo "coverage: dropping $project, which is gone from main"
          rm -f "$f" "$work/badges/$(slug "$project").svg"
        fi
      done
      # The total covers every project with a stored result, so a project
      # that failed tonight keeps its last number.
      summarize "$work"/projects/*.json >"$work/summary.json"
      badge "coverage" "$(jq -r '.lines.percent // "none"' "$work/summary.json")" >"$work/badge.svg"
      cat >"$work/README.md" <<'MD'
# coverage-results

Data branch written by `nightly-coverage.yml` through
`standards/scripts/coverage.sh store`. Never merge it into `main`.
See `standards/docs/testing.md` on `main`.
MD
      git -C "$work" add -A
      git -C "$work" -c user.name='github-actions[bot]' \
        -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
        commit --quiet -m "$message"
      if git -C "$work" push --quiet origin HEAD:refs/heads/coverage-results; then
        echo "coverage: pushed \"$message\" to $branch"
        exit 0
      fi
      echo "coverage: push to $branch lost a race (attempt $attempt); retrying"
      sleep $((attempt * 5))
    done
    echo "coverage: could not push to $branch after 5 attempts" >&2
    exit 1
    ;;
  *)
    echo "usage: coverage.sh run | check <project> <percent> <lines> | badge <label> <percent|none> | summarize <results...> | store <results...>" >&2
    exit 2
    ;;
esac
