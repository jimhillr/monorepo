#!/usr/bin/env bash
# Check the repo against its project standards. Exits non-zero on any error.
#
#   STD-001  Every top-level project directory has a mise.toml.
#   STD-002  Every mise.toml (except the root) includes exactly one
#            standards/tasks/<type>.toml, and that file exists.
#   STD-003  Every shared task file defines the standard tasks.
#   STD-004  The root mise.toml lists every project in [monorepo].config_roots.
#   STD-005  No tracked file holds an unresolved merge conflict marker
#            (`chores conflict-markers`, Rust).
#   BIG-001 to BIG-004  Big files go in Git LFS (`chores big-files`,
#            standards/docs/big-files.md); BIG-003 (the change's total)
#            needs the PR base: RESOURCES_BASE, AFFECTED_BASE or BASE_REF.
#   PID-101, PID-102  No database keeps an email or a phone number outside an
#            open request (`chores email-columns`, standards/docs/account-ids.md).
#   NAM-001  Project directory names are snake_case.
#   NAM-002, NAM-004, DOC-*, LIN-*  Package names, README.md and
#            CONTRIBUTING.md, Cargo lints (project-check.sh); DOC-* and
#            LIN-* are warnings only for now.
#   DOC-005 to DOC-008  User guides against the baseline in
#            standards/user-docs.toml (`chores user-docs`, Rust).
#   DOC-013, DOC-014  Plans outside a project's docs/plans/ (`chores plans-check`, Rust).
#   FAV-001, FAV-002  Every project has a favicon in the jimhillr favicon
#            system (`chores favicons`, design_system/docs/favicons.md).
#   ISS-*    Issue files (issues.sh --check): one file per issue, valid
#            front matter, human tasks only in issues/human/.
#   EVL-*    Requirements and evals (`chores evals-check`); warnings only
#            for now, except a file that can't be read (EVL-009) or a broken rule
#            (EVL-010).
#   COST-*   Each project's docs/cost.toml (cost-check.sh); warnings only for now.
#   API-*    Each product API's docs/api.toml: one access category per
#            endpoint (`cost api-check`, cost/docs/api.md).
#   ROY-001, RTOML-*  Each project's royalty.toml (`chores royalty-check`).
#   THR-*    Each project's docs/threat.toml and docs/risks/ (`chores
#            threat-check`); warnings only for now, except THR-002 and THR-015.
#   AUZ-*    Sealed grants in each product's authz/ folder (`chores authz
#            check`, auth_sdk/authz/README.md).
#   PQC-1xx  Post-quantum Rust dependencies in every Cargo.lock (`chores pqc-deps`,
#            risk/docs/rust-post-quantum.md); warnings only for now.
#   SEC-008, SEC-009  No deploy task or workflow step builds while it holds
#            a secret (`chores secret-builds`, standards/secret-builds.toml).
#   NAM-202, NAM-203, NAM-207, NAM-209  Fixed names are resource IDs with a
#            record (`chores name-mutability`, standards/fixed-names.toml).
#   SEC-010, SEC-011  Rust projects carry the effect list and declare each
#            side effect (`chores effects`, standards/effects/).
#   HLT-001  The Repo health tables in README.md and
#            standards/docs/repo-health.md match standards/repo-health.toml
#            (`chores repo-health`), the one source pane reads too.
#   QUAL-404 No new tracked .sh files: the ones left to port are listed in
#            standards/shell-scripts.toml (`chores shell-scripts`).
#   QUAL-408 No new tracked .py files: the ones left to port are listed in
#            standards/python-files.toml (`chores python-files`).
#   PRI-001  Jim's work priorities, genai/priorities.toml, within their caps
#            (`chores priorities --check`, genai/docs/priorities.md).
#   ISS-008  A fix whose text names a hazard to users is `user-hazard`, or
#            says in `not_live` why nobody can be harmed today (same command).
#   LIC-*    Licenses of npm packages and vendored assets, and every Cargo.lock
#            matches its manifests (`chores licenses --offline`,
#            standards/docs/licenses.md); crates in All Licenses and on our job runner.
#   SPL-*    Spelling in American English, with typos and each project's
#            docs/spelling.toml (`chores spelling`, standards/docs/spelling.md).
#   I18N-*   Fluent files, translations and the text-literal ratchet of
#            projects with a locales/ folder (`chores i18n check` and
#            `chores i18n strings`, design_system/docs/i18n.md).
#   SCH-001  Agent scheduled task docs have valid front matter
#            (`chores schedules --check`, standards/docs/scheduled-tasks/).
#   SYS-*    Each project's docs/system.toml agrees with its deploy files, planes,
#            to-dos and links (`chores system-map check`, standards/docs/system-diagrams.md).
#   RES-*    Resources (resources.sh check, standards/docs/resources.md):
#            dropped claims retired (with a base), no references to
#            retired names, artifact retention, valid resources.toml.
#   SEC-*    Secret files ignored and Dependabot covering every lockfile
#            (security-check.sh, standards/docs/security.md).
#   DS-*     Projects that adopted the design system use its tokens, not raw
#            colours (design-check.sh).
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

standard_tasks=(ci fix build test dev release deploy evals)
errors=0
err() { echo "error[$1] $2"; errors=$((errors + 1)); }

# Top-level directories that are not projects.
skip_top='^(\.[^/]*|docs|issues)$'  # hidden directories are not projects; docs/ holds only review decks (docs/reviews), issues/ only human tasks

for d in $(git ls-files | cut -d/ -f1 | sort -u); do
  [ -d "$d" ] || continue
  [[ "$d" =~ $skip_top ]] && continue
  [ -f "$d/mise.toml" ] || err STD-001 "$d has no mise.toml"
done

for f in $(git ls-files -- '*/mise.toml'); do
  d=$(dirname "$f")
  includes=$(grep -oE 'standards/tasks/[a-z0-9-]+\.toml' "$f" | sort -u || true)
  n=$(printf '%s' "$includes" | grep -c . || true)
  if [ "$n" -ne 1 ]; then
    err STD-002 "$f must include exactly one standards/tasks/<type>.toml (found $n)"
  elif [ ! -f "$includes" ]; then
    err STD-002 "$f includes $includes, which does not exist"
  fi
  for part in ${d//\// }; do
    [[ "$part" =~ ^[a-z][a-z0-9_]*$ ]] || err NAM-001 "$d: '$part' is not snake_case"
  done
done

# STD-004: the root mise.toml lists every project in [monorepo].config_roots.
listed=$(sed -n '/^config_roots = \[/,/^\]/p' mise.toml | grep -oE '"[^"]+"' | tr -d '"' | sort)
actual=$(git ls-files -- '*/mise.toml' | xargs -r -n1 dirname | sort -u)
if [ "$listed" != "$actual" ]; then
  err STD-004 "[monorepo].config_roots in mise.toml does not match the project list: $(diff <(echo "$listed") <(echo "$actual") | grep '^[<>]' | tr '\n' ' ')"
fi

# ISS-*: issue files (see standards/docs/issue-management.md).
bash standards/scripts/issues.sh --check || errors=$((errors + 1))

for t in standards/tasks/*.toml; do
  for task in "${standard_tasks[@]}"; do
    grep -qE "^\[\"?$task\"?\]" "$t" || err STD-003 "$t does not define task '$task'"
  done
done

# NAM-002, NAM-004 (errors), DOC-*, LIN-* (warnings): per-project checks.
bash standards/scripts/project-check.sh || errors=$((errors + 1))

# JIMHILLR_TOOLS_DIR (pull request CI, .github/actions/prebuilt-clis) holds
# the CLIs main already built; one that isn't there is compiled.
chores=("${JIMHILLR_TOOLS_DIR:-}/chores")
[ -n "${JIMHILLR_TOOLS_DIR:-}" ] && [ -x "${chores[0]}" ] || chores=(cargo run --quiet --manifest-path chores/Cargo.toml --)
cost=("${JIMHILLR_TOOLS_DIR:-}/cost")
[ -n "${JIMHILLR_TOOLS_DIR:-}" ] && [ -x "${cost[0]}" ] || cost=(cargo run --quiet --manifest-path cost/Cargo.toml -p cost_cli --)
if command -v cargo >/dev/null 2>&1; then
  # DOC-005 to DOC-008: every project's user guide (standards/docs/documentation.md#user-docs).
  "${chores[@]}" user-docs || errors=$((errors + 1))
  # DOC-013, DOC-014: plans live in a project's docs/plans/ (standards/docs/documentation.md#plans-and-decisions).
  "${chores[@]}" plans-check || errors=$((errors + 1))
  # DIA-102, DIA-103, DIA-201, DIA-202, DIA-205, DIA-301, DIA-302: diagrams (standards/docs/diagrams.md).
  "${chores[@]}" diagrams || errors=$((errors + 1))
  # PRV-001, PRV-002: no new public-GitHub dependencies in deployed code (forge Phase 6).
  "${chores[@]}" private-ready || errors=$((errors + 1))
  # FAV-001, FAV-002: every project has a favicon (design_system/docs/favicons.md).
  "${chores[@]}" favicons || errors=$((errors + 1))
  # HLT-001: the README badges and pane read one source.
  "${chores[@]}" repo-health || errors=$((errors + 1))
  # STD-005: no unresolved merge conflict markers in tracked files.
  "${chores[@]}" conflict-markers || errors=$((errors + 1))
  # BIG-001 to BIG-004: big files go in Git LFS (forge decision 0021). The
  # pre-push hook sets RESOURCES_BASE, GitHub PR CI AFFECTED_BASE and GitLab
  # CI BASE_REF; with none (pre-commit, main) BIG-003 is skipped.
  "${chores[@]}" big-files --base "${RESOURCES_BASE:-${AFFECTED_BASE:-${BASE_REF:-}}}" || errors=$((errors + 1))
  # PID-101, PID-102: account IDs, never emails, in databases.
  "${chores[@]}" email-columns || errors=$((errors + 1))
  # PQC-101 to PQC-106: post-quantum Rust dependencies (risk/docs/rust-post-quantum.md).
  # Warnings only until risk/docs/issues/rustls-off-ring.md is done.
  "${chores[@]}" pqc-deps || true
  # SEC-008, SEC-009: nothing builds while a secret is set (standards/docs/security.md#checks).
  "${chores[@]}" secret-builds || errors=$((errors + 1))
  # NAM-202, NAM-203, NAM-207, NAM-209: every name can change (standards/docs/name-mutability.md).
  "${chores[@]}" name-mutability || errors=$((errors + 1))
  # SEC-010, SEC-011: side effects are declared (standards/docs/security.md#checks).
  "${chores[@]}" effects || errors=$((errors + 1))
  # QUAL-404: no new shell scripts (standards/shell-scripts.toml).
  "${chores[@]}" shell-scripts || errors=$((errors + 1))
  # QUAL-408: no new Python (standards/python-files.toml).
  "${chores[@]}" python-files || errors=$((errors + 1))
  # PRI-001: genai/priorities.toml within its per-half caps (genai decision 0002).
  "${chores[@]}" priorities --check || errors=$((errors + 1))
  # AUZ-001 to AUZ-008: sealed grants (auth_sdk/authz/README.md).
  "${chores[@]}" authz check || errors=$((errors + 1))
  # PER-001 to PER-005: per-user flags and personas (auth_sdk/authz/README.md).
  "${chores[@]}" personas || errors=$((errors + 1))
  # LIC-001 to LIC-007: licenses of npm packages and vendored assets against
  # standards/licenses.toml, and every staged Cargo.lock is up to date
  # (standards/docs/licenses.md). Crates' licenses need crates.io, so the All
  # Licenses workflow checks those.
  "${chores[@]}" licenses --offline || errors=$((errors + 1))
  # SPL-001 to SPL-004: spelling, American English (standards/docs/spelling.md).
  "${chores[@]}" spelling || errors=$((errors + 1))
  # I18N-001 to I18N-012: Fluent files and the text-literal ratchet
  # (design_system/docs/i18n.md). Only projects with a locales/ folder.
  "${chores[@]}" i18n check || errors=$((errors + 1))
  "${chores[@]}" i18n strings || errors=$((errors + 1))
  # SCH-001: every agent scheduled task doc has valid front matter.
  "${chores[@]}" schedules --check || errors=$((errors + 1))
  # EVT-001 to EVT-005: who listens to the event hub (operate/docs/subscription-format.md).
  "${chores[@]}" subscriptions --check || errors=$((errors + 1))
  # SYS-001 to SYS-005: each project's docs/system.toml (standards/docs/system-diagrams.md).
  "${chores[@]}" system-map check || errors=$((errors + 1))
  # ROY-001, RTOML-*: every project's royalty.toml. A royalty CLI that
  # doesn't build or run fails too.
  "${chores[@]}" royalty-check || errors=$((errors + 1))
  # EVL-*: requirements and evals. Warnings only, except a file that can't
  # be read (EVL-009) or a rule that doesn't hold (EVL-010).
  "${chores[@]}" evals-check || errors=$((errors + 1))
  # ISO-001 to ISO-005: each project's isolation guide
  # (standards/docs/project-isolation.md). Warnings only until the "Project
  # isolation" epic is done, then --strict. ISO-006 to ISO-009: each
  # product's identity file (standards/docs/product-identity.md), errors.
  "${chores[@]}" isolation || errors=$((errors + 1))
else
  echo "warning: user docs, conflict marker, shell script, spelling, royalty, evals and threat checks skipped: cargo is not installed"
fi

# COST-*: per-project cost analyses against the budgets. Warnings only.
bash standards/scripts/cost-check.sh

# API-001 to API-009: each product API endpoint declares one access
# category, site-only, monetized or flags, that agrees with its sources
# and money fields (cost/docs/api.md, cost decision 0005).
if command -v cargo >/dev/null 2>&1; then
  "${cost[@]}" api-check --root . || errors=$((errors + 1))
fi

# THR-*: per-project risk models against the security rules. Warnings
# only, except a file that can't be read (THR-002) and an ID listed twice
# (THR-015). COST_PROJECTS (or THREAT_PROJECTS) picks the affected projects.
if command -v cargo >/dev/null 2>&1; then
  "${chores[@]}" threat-check || errors=$((errors + 1))
fi

# SEC-002, SEC-006: repo-wide security guards (see standards/docs/security.md).
bash standards/scripts/security-check.sh || errors=$((errors + 1))

# DS-*: no raw colours in projects that adopted the design system.
bash standards/scripts/design-check.sh || errors=$((errors + 1))

# RES-*: resource claims and retirements (see standards/docs/resources.md).
# RES-001 runs when RESOURCES_BASE or AFFECTED_BASE names the PR base.
bash standards/scripts/resources.sh check || errors=$((errors + 1))

# FT-*: free tier guards (see standards/docs/free-tiers.md).
bash standards/scripts/free-tiers.sh check || errors=$((errors + 1))

if [ "$errors" -gt 0 ]; then
  echo "audit: $errors error(s)"
  exit 1
fi
echo "audit: ok"
