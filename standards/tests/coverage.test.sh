#!/usr/bin/env bash
# Tests standards/scripts/coverage.sh without cargo-llvm-cov: badge colors
# and text, the repo summary, COV-001's verdict, and that a project without
# Rust is skipped.
#   bash standards/tests/coverage.test.sh
set -uo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
script=$root/standards/scripts/coverage.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

ok() { echo "ok   $1"; }
fail() { echo "FAIL $1"; failures=$((failures + 1)); }
expect() { # expect NAME HAYSTACK NEEDLE
  if [[ "$2" == *"$3"* ]]; then ok "$1"; else fail "$1: wanted '$3' in: $2"; fi
}

expect "85% is green" "$(bash "$script" badge coverage 85)" 'fill="#4c1"'
expect "84.9% is yellow" "$(bash "$script" badge coverage 84.9)" 'fill="#dfb317"'
expect "badge shows the rounded percent" "$(bash "$script" badge coverage 79.6)" '>80%<'
expect "60% is yellow" "$(bash "$script" badge coverage 60)" 'fill="#dfb317"'
expect "59.9% is red" "$(bash "$script" badge coverage 59.9)" 'fill="#e05d44"'
expect "no data is grey" "$(bash "$script" badge coverage none)" '>no data<'
expect "badge is labelled" "$(bash "$script" badge coverage 50)" 'aria-label="coverage: 50%"'

echo '{"project":"b","lines":{"count":100,"covered":50,"percent":50}}' >"$work/b.json"
echo '{"project":"a/x","lines":{"count":300,"covered":270,"percent":90}}' >"$work/a.json"
summary=$(bash "$script" summarize "$work/a.json" "$work/b.json")
expect "total is covered lines over all lines" "$(jq -c .lines <<<"$summary")" '{"count":400,"covered":320,"percent":80}'
expect "projects are sorted" "$(jq -c '[.projects[].project]' <<<"$summary")" '["a/x","b"]'

# check: COV-001's verdict against a baseline.
printf '[below]\n"low" = 60.5\n"done" = 70\n' >"$work/baseline.toml"
verdict() { COVERAGE_BASELINE="$work/baseline.toml" bash "$script" check "$@" 2>&1; }
out=$(verdict fine 85 100); status=$?
if [ "$status" -eq 0 ] && [ -z "$out" ]; then ok "85% passes quietly"; else fail "85% gave $status: $out"; fi
out=$(verdict new 84.9 100); status=$?
if [ "$status" -eq 1 ]; then ok "an unlisted project under 85% fails"; else fail "an unlisted project under 85% exited $status"; fi
expect "and says so" "$out" "::error::COV-001 new"
out=$(verdict low 60 100); status=$?
if [ "$status" -eq 0 ]; then ok "a listed project within 0.5 of its floor passes"; else fail "a listed project at its floor exited $status"; fi
expect "with a warning" "$out" "::warning::COV-001 low"
out=$(verdict low 59.9 100); status=$?
if [ "$status" -eq 1 ]; then ok "a listed project more than 0.5 under its floor fails"; else fail "a listed project under its floor exited $status"; fi
expect "a listed project at 85% is told to leave the baseline" "$(verdict done 85 100)" "remove its line"
out=$(verdict empty 0 0); status=$?
if [ "$status" -eq 0 ]; then ok "a project with no lines passes"; else fail "a project with no lines exited $status"; fi
out=$(bash "$script" check genai 0 10 2>&1); status=$?
if [ "$status" -eq 1 ]; then ok "the real baseline is read"; else fail "the real baseline: genai at 0% exited $status: $out"; fi

# run: the features the ci task tests with, with a stand-in for cargo.
mkdir -p "$work/bin" "$work/features"
cat >"$work/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
echo "$*" >>"$CARGO_ARGS"
while [ $# -gt 0 ]; do
  if [ "$1" = --output-path ]; then
    echo '{"data":[{"totals":{"lines":{"count":10,"covered":9,"percent":90}}}]}' >"$2"
  fi
  shift
done
CARGO
chmod +x "$work/bin/cargo"
git init -q "$work/features"
touch "$work/features/Cargo.toml"
cargo_args() { # cargo_args CI_COMMAND: what `run` gives cargo for that ci task
  : >"$work/args"
  printf '[tasks.ci]\nrun = [\n  "report cargo-test %s",\n  "cargo test --test e2e -- --ignored",\n]\n' "$1" >"$work/features/mise.toml"
  (cd "$work/features" && PATH="$work/bin:$PATH" CARGO_ARGS="$work/args" COVERAGE_BASELINE="$work/baseline.toml" PROJECT=fine bash "$script" run >/dev/null 2>&1) || echo "run failed"
  tail -n 1 "$work/args"
}
expect "run counts code behind every feature" "$(cargo_args "cargo test --all-features")" " --all-features"
expect "run counts code behind a named feature" "$(cargo_args "cargo test --features a,b-c")" " --features a,b-c"
out=$(cargo_args "cargo test")
if [[ "$out" == *"llvm-cov"* && "$out" != *"feature"* ]]; then ok "run adds no features the ci task doesn't"; else fail "features without any in ci: $out"; fi

mkdir -p "$work/norust"
out=$(cd "$work/norust" && git init -q && bash "$script" run 2>&1)
status=$?
if [ "$status" -eq 0 ]; then ok "a project without Cargo.toml passes"; else fail "a project without Cargo.toml exited $status"; fi
expect "and says it was skipped" "$out" "nothing to measure"

# store: commits to coverage-results on a throwaway origin, twice.
git init -q --bare "$work/origin.git"
git init -q "$work/repo"
git -C "$work/repo" remote add origin "$work/origin.git"
mkdir -p "$work/repo/a/x" "$work/repo/b" "$work/repo/gone"
touch "$work/repo/a/x/Cargo.toml" "$work/repo/b/Cargo.toml" "$work/repo/gone/Cargo.toml"
echo '{"project":"gone","lines":{"count":1000,"covered":0,"percent":0}}' >"$work/gone.json"
git -C "$work/repo" add -A
git -C "$work/repo" -c user.name=t -c user.email=t@t commit -q -m init
(cd "$work/repo" && bash "$script" store "$work/a.json" "$work/b.json" "$work/gone.json" >/dev/null 2>&1)
# The project "gone" is deleted from main: the next store drops its result.
rm -r "$work/repo/gone"
(cd "$work/repo" && bash "$script" store "$work/b.json" >/dev/null 2>&1)
tree=$(git -C "$work/origin.git" ls-tree -r --name-only coverage-results 2>&1)
expect "store writes the total badge" "$tree" "badge.svg"
expect "store writes a badge per project" "$tree" "badges/a-x.svg"
expect "store keeps the latest result per project" "$tree" "projects/b.json"
case "$tree" in
  *projects/gone.json* | *badges/gone.svg*) fail "store kept a project that is gone from main" ;;
  *) ok "store drops a project that is gone from main" ;;
esac
expect "store writes the summary" "$(git -C "$work/origin.git" show coverage-results:summary.json 2>&1 | jq -c .lines)" '"percent":80'
expect "store appends history" "$(git -C "$work/origin.git" show "coverage-results:history/$(date -u +%Y-%m).jsonl" 2>&1 | wc -l | tr -d ' ')" "4"
expect "store never writes main" "$(git -C "$work/origin.git" branch --list)" "coverage-results"
if git -C "$work/origin.git" rev-parse -q --verify refs/heads/main >/dev/null || git -C "$work/origin.git" rev-parse -q --verify refs/heads/master >/dev/null; then
  fail "store pushed a branch other than coverage-results"
else
  ok "only coverage-results was pushed"
fi

out=$(bash "$script" nope 2>&1)
expect "unknown command prints usage" "$out" "usage: coverage.sh"

if [ "$failures" -gt 0 ]; then
  echo "coverage.test.sh: $failures failure(s)"
  exit 1
fi
echo "coverage.test.sh: all cases passed"
