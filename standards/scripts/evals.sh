#!/usr/bin/env bash
# Eval engine steps for the shared mise tasks and CI (standards/docs/evals.md).
#
#   evals.sh report <name> <command...>
#       Runs the command, saves its output to target/evals-reports/<name>.log
#       in the current project, and exits with the command's status. The
#       shared `ci` tasks save `cargo test` this way.
#   evals.sh run
#       From a project directory: turns the reports this run saved
#       (target/evals-reports/cargo-test.log and playwright.json) into eval
#       results for the stage in $EVALS_STAGE (default ci), appended to
#       $EVALS_RESULTS (default target/evals-reports/evals-results.jsonl).
#       Does nothing when the top-level project has no evals.toml. This is
#       the shared `evals` task.
#       With EVALS_STAGE=cd (the step after `deploy` in mise-projects.yml)
#       it reads reports from target/evals-reports/cd/ instead (a `smoke`
#       task's), makes the requests of the `http` evals against
#       $DEPLOY_URL, and exits 1 when an eval of a `must` requirement
#       failed.
#       At stage ci, a top-level project whose evals.toml has a `cost` eval
#       also runs `cost check --evals-results`, which appends those results.
#   evals.sh smoke
#       From a deploying project's directory (cookbook/cloudflare): runs the
#       `@smoke` tests of the Playwright project named by SMOKE_DIR in its
#       mise.toml [env] (relative to it, such as "../web") against
#       $DEPLOY_URL, before `run` with EVALS_STAGE=cd. That project's
#       playwright.config.ts must read BASE_URL: when set, run against it
#       with no dev server. SMOKE_PROJECT picks the Playwright project
#       (default chromium); only Chromium is installed, so it must be a
#       Chromium one, which keeps the run to a minute or two (PR CI already
#       ran every browser). Writes the JSON report to
#       target/evals-reports/cd/playwright.json and each failing
#       test's video, screenshot and trace to target/evals-reports/cd/test-results/.
#       Exits 0 with a note when there is no SMOKE_DIR, 2 when DEPLOY_URL
#       or SMOKE_DIR's package.json is missing, else with Playwright's
#       status. Outside CI (CI unset), a tool that can't be installed, such
#       as Playwright's browser in a cloud sandbox, skips with a note.
#   evals.sh perf
#       From a Worker project's directory (tofu_state, bear_down/live): the
#       shared `perf` task (PERF-102 in performance/docs/rules.md). Runs the
#       top-level project's `load` evals for this Worker (`worker` unset in
#       the project itself, else this sub-project's path below it) against
#       the Worker on this machine, never Cloudflare: builds it with
#       wrangler.toml's [build] command, applies its D1 migrations to a
#       fresh local D1 and seeds it from perf/seed.sql (PERF-106), starts
#       `wrangler dev --local` (no Containers) on 127.0.0.1:$PERF_PORT
#       (default 8790) with JIMHILLR_PERF set and the project's PERF_VARS
#       ("NAME:value ...", from its mise.toml [env]; `$PERF_PASSWORD` in a
#       value is a random lab password made for this run, also exported for
#       the evals' `${PERF_PASSWORD}`), runs `evals run --load-url` with
#       oha, and stops it. Results go to $EVALS_RESULTS like `run`. Exits 1
#       when a load budget broke (a new one only warns until its
#       warn_until), 0 with a note when there are no load evals. Outside CI
#       (CI unset), a missing oha or wrangler skips with a note.
#   evals.sh browsers [BROWSER...]
#       From a folder with Playwright in node_modules: installs Playwright's
#       browsers (the ones named, else $PLAYWRIGHT_BROWSERS, else all) and
#       installs their system packages from the Ubuntu mirror only when a
#       browser is missing a library. A slow mirror once took 47 minutes
#       (run 48099660937), and CI's runner image already has what
#       Chromium needs. The check is ldd on each browser file, as
#       Playwright's own launch check does, the same as the `e2e` task in
#       standards/tasks/dioxus-web.toml (keep the two in step). Exits with
#       the status of the install that failed, else 0. `smoke`, the
#       sparkhill/website e2e task and the Review decks workflow use it.
#   evals.sh publish
#       Writes the job summary for $EVALS_RESULTS ($GITHUB_STEP_SUMMARY, or
#       standard output). Does nothing when the file doesn't exist.
#   evals.sh store <results.jsonl...>
#       Commits the results to the long-lived evals-results data branch:
#       appends them to results/<project>/<yyyy-mm>.jsonl, moves months
#       older than 12 into results/<project>/archive/<yyyy>.jsonl.gz,
#       rewrites verdicts.json, and pushes one commit, retrying when another
#       run pushed first. Creates the branch on its first run. The
#       evals-store.yml workflow runs it with contents: write; it is the only push CI
#       makes, and only to evals-results (SEC-007), never to main.
#   evals.sh verdicts [--project <p>] [--json]
#       Fetches the evals-results branch and prints every requirement's
#       current verdict (evals verdicts).
#   evals.sh triage [--dry-run]
#       Files the work the verdicts call for (evals triage): in a worktree of
#       origin/main, writes a FIX or TODO issue file for each requirement
#       that is not green and has no open issue naming it, commits them, and
#       force-pushes that one commit to the evals-triage branch, which PR
#       triage opens a pull request from. Does nothing while a pull request
#       from evals-triage is open, and deletes a leftover evals-triage
#       branch when there is nothing to file. The evals-triage.yml workflow
#       runs it daily; its pushes go only to evals-triage (SEC-007).
#
# The evals CLI is built from evals/ with cargo the first time it is needed.
set -uo pipefail

root=$(git rev-parse --show-toplevel)
reports_dir="$PWD/target/evals-reports"
results=${EVALS_RESULTS:-$reports_dir/evals-results.jsonl}

evals_cli() {
  cargo run --quiet --manifest-path "$root/evals/Cargo.toml" -p evals_cli -- "$@"
}

# browsers_missing_libs: prints the libraries a browser in Playwright's
# folder can't find, one per line; fails when none are missing. Each
# browser file is checked with its own folder on the library path, for its
# bundled libraries.
browsers_missing_libs() {
  local dir=${PLAYWRIGHT_BROWSERS_PATH:-$HOME/.cache/ms-playwright} missing
  [ -d "$dir" ] || { echo "no browsers in $dir"; return 0; }
  missing=$(find "$dir" -type f \( -perm -u+x -o -name '*.so' -o -name '*.so.*' \) \
    -exec sh -c 'for f; do LD_LIBRARY_PATH="${f%/*}" ldd "$f" 2>/dev/null; done' sh {} + \
    | grep 'not found' | sort -u)
  [ -n "$missing" ] && printf '%s\n' "$missing"
}

# install_browsers [BROWSER...]: `evals.sh browsers`.
install_browsers() {
  local missing
  npx playwright install "$@" || return 1
  missing=$(browsers_missing_libs) || return 0
  echo "browsers: installing Playwright's system packages, for:" >&2
  printf '%s\n' "$missing" >&2
  npx playwright install-deps "$@"
}

case "${1:-}" in
  browsers)
    shift
    if [ "$#" -eq 0 ]; then
      # shellcheck disable=SC2086 # a space-separated list of browsers
      set -- ${PLAYWRIGHT_BROWSERS:-}
    fi
    install_browsers "$@"
    exit $?
    ;;
  report)
    name=${2:?usage: evals.sh report <name> <command...>}
    shift 2
    mkdir -p "$reports_dir"
    "$@" 2>&1 | tee "$reports_dir/$name.log"
    exit "${PIPESTATUS[0]}"
    ;;
  run)
    rel=$(realpath --relative-to="$root" "$PWD")
    top=${rel%%/*}
    if [ "$rel" = . ] || [ ! -f "$root/$top/evals.toml" ]; then
      echo "evals: $top has no evals.toml, nothing to collect"
      exit 0
    fi
    stage=${EVALS_STAGE:-ci}
    args=(run --root "$root" --stage "$stage" --project "$top" --out "$results")
    # The ci task's reports are for the build in the runner; cd evals read
    # only what ran against the deployed site.
    if [ "$stage" = cd ]; then
      reports_dir="$reports_dir/cd"
      args+=(--fail-on-must)
      # A sub-project (sparkhill/blue_eel_cloudflare) runs only the `http`
      # evals that name it, or no deploy, against its own DEPLOY_URL.
      if [ "$rel" != "$top" ]; then args+=(--deployer "${rel#"$top"/}"); fi
    fi
    [ -f "$reports_dir/cargo-test.log" ] && args+=(--cargo-output "$reports_dir/cargo-test.log")
    [ -f "$reports_dir/playwright.json" ] && args+=(--playwright-report "$reports_dir/playwright.json")
    # A sub-project (cookbook/web), or a top-level project that has
    # sub-projects, reports only the evals its own tests cover; the other
    # parts' jobs report the rest.
    if [ "$rel" != "$top" ] || git -C "$root" ls-files -- "$top/*/mise.toml" | grep -q .; then
      args+=(--partial)
    fi
    mkdir -p "$(dirname "$results")"
    evals_cli "${args[@]}"
    status=$?
    # `cost` evals: `cost check` writes their ci results itself, once, from
    # the top-level project's own job. It never fails the job.
    if [ "$stage" = ci ] && [ "$rel" = "$top" ] \
      && grep -Eq '^[[:space:]]*kind[[:space:]]*=[[:space:]]*"cost"' "$root/$top/evals.toml"; then
      cargo run --quiet --manifest-path "$root/cost/Cargo.toml" -p cost_cli -- \
        check --root "$root" --projects "$top" --evals-results "$results" >/dev/null \
        || echo "warning: cost check couldn't write $top's cost eval results"
    fi
    exit "$status"
    ;;
  smoke)
    out="$reports_dir/cd"
    if [ -z "${SMOKE_DIR:-}" ]; then
      echo "smoke: no smoke tests yet (set SMOKE_DIR in this project's mise.toml [env])"
      exit 0
    fi
    if [ -z "${DEPLOY_URL:-}" ]; then
      echo "smoke: DEPLOY_URL is not set" >&2
      exit 2
    fi
    if [ ! -f "$SMOKE_DIR/package.json" ]; then
      echo "smoke: SMOKE_DIR $SMOKE_DIR has no package.json" >&2
      exit 2
    fi
    skip() {
      echo "smoke: $1" >&2
      if [ -n "${CI:-}" ]; then exit 1; fi
      echo "smoke: smoke tests not run here; the deploy job runs them" >&2
      exit 0
    }
    mkdir -p "$out"
    rm -rf "$out/playwright.json" "$out/test-results"
    cd "$SMOKE_DIR" || exit 2
    npm ci || skip "couldn't install the npm packages"
    install_browsers chromium || skip "couldn't install Playwright's Chromium"
    project=${SMOKE_PROJECT:-chromium}
    echo "smoke: running the @smoke tests in $SMOKE_DIR ($project) against $DEPLOY_URL"
    BASE_URL="$DEPLOY_URL" PLAYWRIGHT_JSON_OUTPUT_FILE="$out/playwright.json" \
      npx playwright test --grep @smoke --project "$project" \
      --output "$out/test-results" --reporter=list,json
    ;;
  perf)
    rel=$(realpath --relative-to="$root" "$PWD")
    top=${rel%%/*}
    evals_file="$root/$top/evals.toml"
    if [ "$rel" = . ] || [ ! -f "$evals_file" ] \
      || ! grep -Eq '^[[:space:]]*kind[[:space:]]*=[[:space:]]*"load"' "$evals_file"; then
      echo "perf: $top/evals.toml has no load evals, nothing to load"
      exit 0
    fi
    [ -f wrangler.toml ] || { echo "perf: $rel has no wrangler.toml, so no Worker to load" >&2; exit 2; }
    for tool in wrangler oha; do
      command -v "$tool" >/dev/null && continue
      echo "perf: $tool is not installed (add it to $rel/mise.toml [tools]; oha is \"github:hatoo/oha\")" >&2
      [ -n "${CI:-}" ] && exit 1
      echo "perf: load evals not run here; PR CI runs them" >&2
      exit 0
    done
    # No tool telemetry, here as in CI (forge decision 0020).
    export WRANGLER_SEND_METRICS=false DO_NOT_TRACK=1
    work=$(mktemp -d)
    cfg=".wrangler.perf.toml"
    dev_pid=""
    cleanup() {
      [ -z "$dev_pid" ] || kill "$dev_pid" 2>/dev/null || true
      wait 2>/dev/null || true
      rm -rf "$work" "$cfg"
    }
    trap cleanup EXIT
    # Build first, then serve from a copy of wrangler.toml without [build],
    # beside it so relative paths hold, so the timed Worker is never
    # rebuilding (as deploy does, cloudflare-worker.toml).
    build=$(sed -n '/^\[build\]/,/^\[/s/^command *= *"\(.*\)"/\1/p' wrangler.toml | head -n 1)
    if [ -n "$build" ]; then
      echo "perf: building with: $build"
      bash -c "$build" || { echo "perf: the build failed" >&2; exit 1; }
    fi
    sed '/^\[build\]/,/^\[/{/^\[build\]/d;/^\[/!d;}' wrangler.toml > "$cfg"
    # A fresh local D1 for each run: migrations, then the seed (PERF-106).
    d1=$(sed -n '/^\[\[d1_databases\]\]/,/^\[/s/^binding *= *"\(.*\)"/\1/p' wrangler.toml | head -n 1)
    if [ -n "$d1" ]; then
      if [ -d migrations ]; then
        wrangler d1 migrations apply "$d1" --local --persist-to "$work/state" -c "$cfg" >"$work/migrate.log" 2>&1 ||
          { cat "$work/migrate.log" >&2; echo "perf: D1 migrations failed" >&2; exit 1; }
      fi
      if [ -f perf/seed.sql ]; then
        wrangler d1 execute "$d1" --local --persist-to "$work/state" -c "$cfg" --file perf/seed.sql >"$work/seed.log" 2>&1 ||
          { cat "$work/seed.log" >&2; echo "perf: seeding from perf/seed.sql failed" >&2; exit 1; }
        echo "perf: seeded the local D1 $d1 from perf/seed.sql"
      else
        echo "::warning::perf: $rel uses D1 but has no perf/seed.sql; an empty table makes every query look fast (PERF-106)"
      fi
    fi
    PERF_PASSWORD="perf-$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
    export PERF_PASSWORD
    vars=(--var "JIMHILLR_PERF:1")
    for v in ${PERF_VARS:-}; do vars+=(--var "${v//\$PERF_PASSWORD/$PERF_PASSWORD}"); done
    port=${PERF_PORT:-8790}
    url="http://127.0.0.1:$port"
    # No Containers: a Worker's [[containers]] image would need Docker and
    # is an upstream, never part of the timed Worker (PERF-107).
    wrangler dev -c "$cfg" --local --enable-containers=false --ip 127.0.0.1 --port "$port" \
      --persist-to "$work/state" "${vars[@]}" >"$work/dev.log" 2>&1 &
    dev_pid=$!
    code=000
    for _ in $(seq 1 120); do
      code=$(curl -s -o /dev/null -w '%{http_code}' "$url/" || true)
      [ "$code" != 000 ] && break
      kill -0 "$dev_pid" 2>/dev/null || break
      sleep 1
    done
    if [ "$code" = 000 ]; then
      tail -n 30 "$work/dev.log" >&2
      echo "perf: wrangler dev did not start on $url" >&2
      exit 1
    fi
    echo "perf: loading $rel at $url (never Cloudflare, PERF-102)"
    args=(run --root "$root" --stage ci --project "$top" --out "$results" --load-url "$url")
    if [ "$rel" != "$top" ]; then args+=(--worker "${rel#"$top"/}"); fi
    mkdir -p "$(dirname "$results")"
    evals_cli "${args[@]}"
    exit $?
    ;;
  publish)
    if [ ! -f "$results" ]; then
      echo "evals: no results in $results"
      exit 0
    fi
    evals_cli publish --results "$results"
    ;;
  store)
    shift
    files=()
    for f in "$@"; do
      [ -s "$f" ] && files+=("$(realpath "$f")")
    done
    if [ ${#files[@]} -eq 0 ]; then
      echo "evals: no results to store"
      exit 0
    fi
    set -e
    branch=evals-results
    projects=$(cat "${files[@]}" | jq -rs 'map(.project) | unique | join(" ")')
    stages=$(cat "${files[@]}" | jq -rs 'map(.stage) | unique | join("+")')
    message="evals: ${stages} ${projects} run ${GITHUB_RUN_ID:-local}"
    # Build once, before the retry loop.
    cargo build --quiet --manifest-path "$root/evals/Cargo.toml" -p evals_cli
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
        git -C "$work" rm -rfq .
      fi
      args=(store --root "$root" --dir "$work")
      for f in "${files[@]}"; do args+=(--results "$f"); done
      evals_cli "${args[@]}"
      # Months older than 12 go into a yearly gzip archive (gzip members
      # concatenate, so zcat reads the whole year).
      cutoff=$(date -u -d "$(date -u +%Y-%m-01) -12 months" +%Y-%m)
      for f in "$work"/results/*/[0-9][0-9][0-9][0-9]-[0-9][0-9].jsonl; do
        [ -f "$f" ] || continue
        month=$(basename "$f" .jsonl)
        [[ "$month" < "$cutoff" ]] || continue
        mkdir -p "$(dirname "$f")/archive"
        gzip -9nc "$f" >> "$(dirname "$f")/archive/${month%%-*}.jsonl.gz"
        rm "$f"
      done
      git -C "$work" add -A
      git -C "$work" -c user.name='github-actions[bot]' \
        -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
        commit --quiet -m "$message"
      if git -C "$work" push --quiet origin HEAD:refs/heads/evals-results; then
        echo "evals: pushed \"$message\" to $branch"
        exit 0
      fi
      echo "evals: push to $branch lost a race (attempt $attempt); retrying"
      sleep $((attempt * 5))
    done
    echo "evals: could not push to $branch after 5 attempts" >&2
    exit 1
    ;;
  verdicts)
    shift
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    if git -C "$root" fetch --quiet --depth=1 origin "+refs/heads/evals-results:refs/remotes/origin/evals-results" 2>/dev/null; then
      git -C "$root" archive origin/evals-results | tar -x -C "$work"
    else
      echo "evals: no evals-results branch yet, so no results" >&2
    fi
    evals_cli verdicts --root "$root" --dir "$work" "$@"
    ;;
  triage)
    shift
    set -e
    branch=evals-triage
    summary=${GITHUB_STEP_SUMMARY:-/dev/stdout}
    dry=false
    [ "${1:-}" = --dry-run ] && dry=true
    repo=${GITHUB_REPOSITORY:-jimhillr/monorepo}
    if ! $dry && command -v gh >/dev/null; then
      open=$(gh api "repos/$repo/pulls?state=open&head=${repo%%/*}:$branch" --jq '.[0].number // empty')
      if [ -n "$open" ]; then
        echo "evals: pull request #$open from $branch is still open; filing nothing until it closes" | tee -a "$summary"
        exit 0
      fi
    fi
    results=$(mktemp -d)
    work=$(mktemp -d)
    trap 'rm -rf "$results"; git -C "$root" worktree remove --force "$work" 2>/dev/null || true' EXIT
    if ! git -C "$root" fetch --quiet --depth=1 origin "+refs/heads/evals-results:refs/remotes/origin/evals-results"; then
      echo "evals: no evals-results branch yet, so nothing to triage"
      exit 0
    fi
    git -C "$root" archive origin/evals-results | tar -x -C "$results"
    git -C "$root" fetch --quiet origin "+refs/heads/main:refs/remotes/origin/main"
    rmdir "$work"
    git -C "$root" worktree add --quiet --detach "$work" origin/main
    cargo build --quiet --manifest-path "$root/evals/Cargo.toml" -p evals_cli
    args=(triage --root "$work" --dir "$results")
    $dry || args+=(--write)
    report=$(evals_cli "${args[@]}")
    mapfile -t files < <(git -C "$work" status --porcelain --untracked-files=all | sed 's/^?? //')
    {
      echo "## Eval triage"
      echo
      if $dry; then
        echo "Dry run: nothing written."
      elif [ ${#files[@]} -eq 0 ]; then
        echo "Nothing new to file: every requirement is green, already has an open issue, or waits on a human check."
      else
        echo "New issue files:"
        echo
        printf -- '- `%s`\n' "${files[@]}"
      fi
      echo
      echo '```text'
      echo "$report"
      echo '```'
    } >>"$summary"
    if $dry; then
      exit 0
    fi
    if [ ${#files[@]} -eq 0 ]; then
      if git -C "$root" ls-remote --exit-code --heads origin "$branch" >/dev/null; then
        git -C "$work" push --quiet origin --delete refs/heads/evals-triage
        echo "evals: nothing to file; deleted the leftover $branch branch"
      fi
      exit 0
    fi
    ids=$(for f in "${files[@]}"; do basename "$f" .md; done \
      | sed -E 's/^eval-([a-z]+-[0-9]+)-.*/\1/' | tr a-z A-Z | sort -u | paste -sd, - | sed 's/,/, /g')
    git -C "$work" add -A
    git -C "$work" -c user.name='github-actions[bot]' \
      -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
      commit --quiet -F - <<EOF2
evals: triage files issues for $ids

Eval triage (evals-triage.yml run ${GITHUB_RUN_ID:-local}) found requirements
that are not green and have no open issue, and filed one issue file each.
Agents work them like any other issue. Only issue files change.

$report
EOF2
    git -C "$work" push --quiet --force origin HEAD:refs/heads/evals-triage
    echo "evals: pushed the triage commit to $branch for PR triage to open"
    ;;
  *)
    echo "usage: evals.sh report <name> <command...> | run | smoke | publish | store <results...> | verdicts | triage [--dry-run]" >&2
    exit 2
    ;;
esac
