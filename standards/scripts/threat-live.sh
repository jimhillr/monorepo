#!/usr/bin/env bash
# The weekly live threat check ("The weekly live check" in
# risk/docs/plans/2026-11-threat-check.md, and "Live check" in
# standards/docs/security.md). The `threat-live` job of All Free Tier Usage
# runs it every Monday with the same read-only Cloudflare token as the usage
# check, so it needs no new secret.
#
#   threat-live.sh            the weekly probe of every surface
#   threat-live.sh surfaces   the weekly public surfaces inventory
#
# 1. Lists every Pages project (with its domains and newest preview URL) and
#    every Worker on the account into account.json.
# 2. Asks `threat live` which URLs to request: each reachable web surface's
#    `url` in every docs/threat.toml, each public site's
#    /.well-known/security.txt (THR-014), and one preview per Pages project.
# 3. Requests each once, without following redirects, into probes.json.
# 4. `threat live` compares both with the threat models: a Pages project or
#    Worker no surface claims (an orphan such as pane-dbc.pages.dev), a
#    `cloudflare-access` surface that doesn't redirect to Access, an API that
#    answers without a token, a public site missing a security header.
#
# The report goes to the job summary, and an issue file for each orphan into
# $THREAT_LIVE_OUT/issues/ (uploaded as the run's artifact) for PR triage to
# commit (standards/docs/repo-health.md). Exit 1 on any finding, or when a
# call fails. Without the token it warns and exits 0. It only reads.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
CF_API=${CF_API:-https://api.cloudflare.com/client/v4}
out=${THREAT_LIVE_OUT:-$(mktemp -d)}
summary=${GITHUB_STEP_SUMMARY:-/dev/null}
mkdir -p "$out"

if [ -z "${CLOUDFLARE_API_TOKEN:-}" ] || [ -z "${CLOUDFLARE_ACCOUNT_ID:-}" ]; then
  if [ "${1:-}" = surfaces ]; then
    # Without the token, the inventory from the repo alone.
    echo "::warning::public surfaces: no Cloudflare token, so the account isn't compared"
    status=0
    (cd "$root" && cargo run --quiet --manifest-path risk/Cargo.toml -p risk_cli -- surfaces --strict) >"$out/surfaces.md" || status=$?
    cat "$out/surfaces.md" | tee -a "$summary"
    exit "$status"
  fi
  echo "::warning::live threat check skipped: CLOUDFLARE_API_TOKEN or CLOUDFLARE_ACCOUNT_ID isn't set"
  echo "Live threat check skipped: no Cloudflare token." >>"$summary"
  exit 0
fi

die() { echo "::error::live threat check: $*"; echo "Live threat check failed: $*" >>"$summary"; exit 1; }

# cf PATH: the API response body, or nothing and status 1. The token goes
# through stdin so it is never on a command line.
cf() {
  printf 'header = "Authorization: Bearer %s"\n' "$CLOUDFLARE_API_TOKEN" |
    curl -fsS -K - -A jimhillr-threat-live "$CF_API/accounts/$CLOUDFLARE_ACCOUNT_ID/$1"
}

threat() { (cd "$root" && cargo run --quiet --manifest-path risk/Cargo.toml -p risk_cli -- "$@"); }

# `threat-live.sh surfaces`: the public surfaces inventory against the
# account ("Public surfaces" in standards/docs/security.md), for the weekly
# Public Surfaces workflow. Lists each Worker's workers.dev and preview URL
# settings, each Pages project's domains and the Access applications into
# surfaces-account.json, then runs `threat surfaces --live --strict`: the
# inventory goes to surfaces.md, surfaces.json and the job summary. Exit 1
# when a public host isn't claimed, a Worker leaves Cloudflare's open
# defaults on, or the account differs from the IaC. Read-only.
if [ "${1:-}" = surfaces ]; then
  subdomain=$(cf "workers/subdomain" | jq -r '.result.subdomain // empty') || die "could not read the workers.dev subdomain"
  workers='[]'
  for name in $(cf "workers/scripts" | jq -r '.result[].id') ; do
    sub=$(cf "workers/scripts/$name/subdomain") || die "could not read $name's workers.dev settings"
    workers=$(jq -c --arg n "$name" --argjson acc "$workers" \
      '$acc + [{name: $n, workers_dev: (.result.enabled // false), previews: (.result.previews_enabled // false)}]' <<<"$sub")
  done
  pages=$(cf "pages/projects?per_page=10" | jq -c '[.result[] | {name, domains: (.domains // [])}]') || die "could not list Pages projects"
  # Reading Access needs Access: Apps and Policies Read; without it the
  # comparison is skipped with a warning.
  access=$(cf "access/apps" 2>/dev/null | jq -c '[.result[] | {name, domain}]' 2>/dev/null) || access=null
  [ -n "$access" ] || access=null
  jq -n --arg s "$subdomain" --argjson w "$workers" --argjson p "$pages" --argjson a "$access" \
    '{subdomain: $s, workers: $w, pages: $p, access: $a}' >"$out/surfaces-account.json"
  threat surfaces --live "$out/surfaces-account.json" --json >"$out/surfaces.json" || true
  status=0
  threat surfaces --live "$out/surfaces-account.json" --strict >"$out/surfaces.md" || status=$?
  cat "$out/surfaces.md"
  cat "$out/surfaces.md" >>"$summary"
  case $status in
    0) ;;
    1) echo "::error::public surfaces: a host or setting breaks deny by default; see the run summary" ;;
    *) die "threat surfaces failed (exit $status)" ;;
  esac
  exit "$status"
fi

# 1. The account.
pages='[]'
page=1
while :; do
  body=$(cf "pages/projects?per_page=10&page=$page") || die "could not list Pages projects"
  jq -e '.success == true' >/dev/null <<<"$body" || die "Pages projects: $(jq -c '.errors' <<<"$body")"
  while IFS=$'\t' read -r name domains; do
    [ -n "$name" ] || continue
    # The newest preview deployment, if any; one missing is not a failure.
    preview=$(cf "pages/projects/$name/deployments?env=preview&per_page=1" 2>/dev/null |
      jq -r 'if .success == true then (.result[0].url // "") else "" end' 2>/dev/null || true)
    pages=$(jq -nc --argjson acc "$pages" --arg n "$name" --argjson d "$domains" --arg p "$preview" \
      '$acc + [{name: $n, domains: $d, preview_url: (if $p == "" then null else $p end)}]')
  done < <(jq -r '.result[] | [.name, ((.domains // []) + [.subdomain // empty] | unique | tojson)] | @tsv' <<<"$body")
  [ "$(jq '.result | length' <<<"$body")" -ge 10 ] || break
  page=$((page + 1))
  [ "$page" -le 20 ] || break
done
# The deploy token may not have Workers Scripts read access; then Workers
# are not listed rather than failing the run (as free-tiers.sh does).
if body=$(cf "workers/scripts" 2>/dev/null) && jq -e '.success == true' >/dev/null <<<"$body"; then
  workers=$(jq -c '[.result[].id]' <<<"$body")
else
  echo "::warning::live threat check: the token can't list Workers (needs Workers Scripts: Read)"
  workers=null
fi
jq -n --argjson p "$pages" --argjson w "$workers" '{pages: $p, workers: $w}' >"$out/account.json"

# 2 and 3. The URLs, requested once each.
urls=$(threat live --account "$out/account.json") || die "threat live could not list the URLs"
probes='[]'
while IFS= read -r url; do
  [ -n "$url" ] || continue
  # A security.txt keeps its body (at most 4 KiB) for THR-014; every
  # other answer only its status and headers.
  body_to=/dev/null
  case $url in */.well-known/security.txt) body_to="$out/body" ;; esac
  code=$(curl -sS -o "$body_to" -D "$out/headers" -w '%{http_code}' --max-time 20 --proto '=https' \
    -A jimhillr-threat-live -H 'x-jimhillr-synthetic: 1' "$url" 2>/dev/null) || code=0
  [ -f "$out/headers" ] || : >"$out/headers"
  body=null
  [ "$body_to" = /dev/null ] || [ ! -f "$out/body" ] || body=$(head -c 4096 "$out/body" | jq -Rs .)
  probes=$(jq -c --arg url "$url" --argjson status "${code:-0}" --argjson body "$body" --argjson acc "$probes" -R -s '
    [split("\n")[] | sub("\r$"; "") | select(test("^[A-Za-z0-9-]+:"))
      | capture("^(?<k>[^:]+):\\s*(?<v>.*)$") | {key: (.k | ascii_downcase), value: .v}]
    | from_entries as $h
    | $acc + [{url: $url, status: $status, location: ($h.location // null), headers: $h, body: $body}]' <"$out/headers")
  rm -f "$out/headers" "$out/body"
done <<<"$urls"
printf '%s\n' "$probes" >"$out/probes.json"

# 4. The report.
status=0
threat live --account "$out/account.json" --probes "$out/probes.json" --issues-dir "$out" >"$out/report.md" || status=$?
cat "$out/report.md"
cat "$out/report.md" >>"$summary"
case $status in
  0) ;;
  1) echo "::error::live threat check: deployed sites don't match their threat models; see the run summary" ;;
  *) die "threat live failed (exit $status)" ;;
esac
exit "$status"
