#!/usr/bin/env bash
# Tests for infra/scripts/tofu.sh with stub `tofu`, `curl` and `infra`: they
# log their arguments and the credentials they were given, so the tests can
# check which secret reaches which provider variable, the lock flag, and
# that apply refuses a plan whose hash doesn't match.
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
script="$here/scripts/tofu.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0
fail() { echo "FAIL: $*"; failures=$((failures + 1)); }
ok() { echo "ok: $*"; }

mkdir -p "$work/bin"
cat >"$work/bin/tofu" <<EOF
#!/usr/bin/env bash
{
  echo "tofu \$*"
  echo "  AUTH0_DOMAIN=\${AUTH0_DOMAIN:-} AUTH0_CLIENT_ID=\${AUTH0_CLIENT_ID:-} CLOUDFLARE_API_TOKEN=\${CLOUDFLARE_API_TOKEN:-} GITHUB_TOKEN=\${GITHUB_TOKEN:-}"
  echo "  TF_VAR_tofu_state_passphrase=\${TF_VAR_tofu_state_passphrase:-} TF_HTTP_PASSWORD=\${TF_HTTP_PASSWORD:-}"
  echo "  TF_VAR_tofu_state_passphrase_old=\${TF_VAR_tofu_state_passphrase_old-unset} TF_ENCRYPTION=\${TF_ENCRYPTION-unset}"
} >>"$work/tofu.log"
case "\$1 \${2:-}" in
  "state pull") echo '{"plain":"state"}' ;;
  "state push") echo "  pushed: \$(cat)" >>"$work/tofu.log" ;;
esac
case "\$1" in
  plan)
    for a in "\$@"; do
      case "\$a" in -out=*) echo "encrypted plan" >"\${a#-out=}" ;; esac
    done
    exit "\${STUB_PLAN_EXIT:-2}" ;;
  show)
    if [ "\$2" = "-json" ]; then echo '{"resource_changes":[]}'; else echo "  # auth0_client.cookbook will be updated in-place"; fi ;;
  output)
    echo '{"pane_access_aud":{"sensitive":false,"value":"aud-123"},"pane_access_team":{"sensitive":false,"value":"jimhillr"},"secret_thing":{"sensitive":true,"value":"nope"}}' ;;
esac
EOF
# cargo: only drift may still build (operate/issues/jobs-infra-drift.md).
cat >"$work/bin/cargo" <<EOF
#!/usr/bin/env bash
# cargo run --quiet -- <subcommand> ...
echo "cargo \$*" >>"$work/cargo.log"
shift 3
exec "$work/bin/infra" "\$@"
EOF
cat >"$work/bin/infra" <<EOF
#!/usr/bin/env bash
case "\$1" in
  encryption)
    if [ "\$2" -gt 1 ]; then echo "{\"state\":{\"method\":\"method.aes_gcm.gen_\$2\"}}"; else echo '{"state":{"method":"method.aes_gcm.state"}}'; fi ;;
  backend-config)
    echo "-backend-config=address=\$3/states/\$2" ;;
  guard)
    report=""
    while [ \$# -gt 0 ]; do [ "\$1" = "--report" ] && report=\$2; shift; done
    echo "{\"credential_change\": \${STUB_CREDENTIAL:-false}, \"changes\": [], \"delete\": \${STUB_DELETE:-false}, \"only_unread\": \${STUB_UNREAD:-false}, \"deletes\": [{\"address\": \"auth0_client.old\", \"verb\": \"deletes\"}]}" >"\$report"
    echo "guard: ok"
    exit "\${STUB_GUARD_EXIT:-0}" ;;
  drift)
    echo 'plan-summary: {"resources":1}'
    echo "{\"only_unread\": \${STUB_UNREAD:-false}}" >"\$4" ;;
esac
EOF
# curl: answers tofu_state raw reads and Cloudflare ephemeral token / Worker settings calls.
cat >"$work/bin/curl" <<EOF
#!/usr/bin/env bash
method=GET url=""
for ((i = 1; i <= \$#; i++)); do
  case "\${!i}" in
    -X) j=\$((i + 1)); method=\${!j} ;;
    http*) url=\${!i} ;;
  esac
done
{ echo "curl \$*"; echo "  config: \$(cat)"; } >>"$work/curl.log"
case "\$method \$url" in
  "GET https://cf/accounts/acct/tokens/permission_groups"*)
    if [ -n "\${STUB_CF_GROUPS:-}" ]; then
      printf '%s\n' "\$STUB_CF_GROUPS"
    else
      echo '{"success":true,"result":[{"id":"e1","name":"Account Settings Write","scopes":["com.cloudflare.api.account"]},{"id":"zone-access-write","name":"Access: Apps and Policies Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"acct-access-write","name":"Access: Apps and Policies Write","scopes":["com.cloudflare.api.account"]},{"id":"w1","name":"Workers Scripts Write"},{"id":"pw1","name":"Pages Write","scopes":["com.cloudflare.api.account"]},{"id":"z1","name":"Zone Read","scopes":["com.cloudflare.api.account.zone"]},{"id":"dw1","name":"DNS Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"zsw1","name":"Zone Settings Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"rw1","name":"Dynamic URL Redirects Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"wrw1","name":"Workers Routes Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"waf1","name":"Zone WAF Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"esw1","name":"Email Sending Write","scopes":["com.cloudflare.api.account"]},{"id":"eraw1","name":"Email Routing Addresses Write","scopes":["com.cloudflare.api.account"]},{"id":"r2w1","name":"Workers R2 Storage Write","scopes":["com.cloudflare.api.account"]},{"id":"errw1","name":"Email Routing Rules Write","scopes":["com.cloudflare.api.account.zone"]}]}'
    fi ;;
  "POST https://cf/accounts/acct/tokens")
    echo '{"success":true,"result":{"id":"eph-1","value":"eph-token-val"}}' ;;
  "DELETE https://cf/accounts/acct/tokens/eph-1")
    echo '{"success":true,"result":{}}' ;;
  "GET https://cf/accounts/acct/workers/scripts/jimhillr-pane/settings")
    echo '{"success":true,"result":{"bindings":[{"type":"assets","name":"ASSETS"},{"type":"plain_text","name":"DEPLOY_PROJECT","text":"pane/cloudflare"},{"type":"secret_text","name":"EXISTING_SECRET"}]}}' ;;
  "PATCH https://cf/accounts/acct/workers/scripts/jimhillr-pane/settings")
    echo '{"success":true,"result":{}}' ;;
  "POST https://read.auth0/oauth/token")
    printf '%s\n' "\${STUB_A0_READ_TOKEN:-}" ;;
  "POST https://a0.example/oauth/token")
    echo '{"access_token":"a0-mgmt-token"}' ;;
  "GET https://a0.example/api/v2/client-grants?"*)
    if [ -n "\${STUB_A0_GRANTS:-}" ]; then
      printf '%s\n' "\$STUB_A0_GRANTS"
    else
      echo '[{"id":"cgr-1","scope":["read:clients","update:clients","read:client_grants","create:client_grants","update:client_grants","custom:keep"]}]'
    fi ;;
  "GET https://gh/repos/o/r/rulesets"*)
    printf '%s\n' "\${STUB_RULESETS:-[]}" ;;
  "GET https://state.example.com/states/github")
    [ -z "\${STUB_WRITTEN_AT:-}" ] || printf 'HTTP/2 200\r\nx-state-written-at: %s\r\n\r\n' "\$STUB_WRITTEN_AT" ;;
  "PATCH https://a0.example/api/v2/client-grants/cgr-1")
    echo '{"id":"cgr-1"}' ;;
  *)
    printf '%s' "\${STUB_STATE:-}" ;;
esac
EOF
chmod +x "$work/bin/tofu" "$work/bin/cargo" "$work/bin/infra" "$work/bin/curl"
: >"$work/cargo.log"
export PATH="$work/bin:$PATH"

base_env() {
  env -i PATH="$PATH" HOME="$HOME" INFRA_BIN="$work/bin/infra" \
    TOFU_STATE_ORIGIN=https://state.example.com TF_HTTP_PASSWORD=state-pw TOFU_STATE_PASSPHRASE=pass \
    AUTH0_INFRA_READ_DOMAIN=read.auth0 AUTH0_INFRA_READ_CLIENT_ID=read-id AUTH0_INFRA_READ_CLIENT_SECRET=read-secret \
    AUTH0_INFRA_APPLY_DOMAIN=apply.auth0 AUTH0_INFRA_APPLY_CLIENT_ID=apply-id AUTH0_INFRA_APPLY_CLIENT_SECRET=apply-secret \
    GITHUB_STEP_SUMMARY="$work/summary.md" "$@"
}

# ready: names what is missing, with exit 3.
code=0
out=$(env -i PATH="$PATH" TOFU_STATE_ORIGIN=x bash "$script" ready auth0 read) || code=$?
[ "$code" = 3 ] && grep -q AUTH0_INFRA_READ_CLIENT_SECRET <<<"$out" && grep -q TOFU_STATE_PASSPHRASE <<<"$out" &&
  ok "ready names the missing secrets" || fail "ready: code $code, output: $out"
base_env bash "$script" ready auth0 read >/dev/null && ok "ready passes when set" || fail "ready with everything set"
code=0
base_env bash "$script" ready auth0 credentials >/dev/null || code=$?
[ "$code" = 3 ] && ok "credentials role needs its own secrets" || fail "credentials role: code $code"

# plan with the read role: read credentials, no lock for a PR plan.
: >"$work/tofu.log"
base_env TOFU_LOCK=false bash "$script" plan auth0 read "$work/plan" >/dev/null 2>&1 || fail "plan exited non-zero"
grep -q "AUTH0_DOMAIN=read.auth0 AUTH0_CLIENT_ID=read-id" "$work/tofu.log" && ok "read role maps the read secrets" || fail "read secrets: $(cat "$work/tofu.log")"
grep -q -- "-lock=false" "$work/tofu.log" && ok "PR plans don't lock" || fail "no -lock=false"
grep -q "TF_VAR_tofu_state_passphrase=pass" "$work/tofu.log" && ok "passphrase reaches tofu" || fail "passphrase"
grep -q -- "init .*-backend-config=address=https://state.example.com/states/auth0" "$work/tofu.log" && ok "init uses the stack's state URL" || fail "init args"
[ -f "$work/plan/plan.tfplan" ] && [ -f "$work/plan/plan.sha256" ] && [ -f "$work/plan/report.json" ] && ok "plan writes the plan, its hash and the report" || fail "plan outputs"
[ ! -e "$work/plan/plan.json" ] && ok "the JSON plan isn't kept" || fail "plan.json left behind"
grep -q "changes=yes" "$work/plan/result" && grep -q "credential_change=no" "$work/plan/result" && ok "result records changes" || fail "result: $(cat "$work/plan/result")"
grep -q "^stack=auth0$" "$work/plan/result" && ok "result names its stack" || fail "no stack line: $(cat "$work/plan/result")"
grep -q "Plan SHA-256" "$work/summary.md" && ok "summary has the plan hash" || fail "summary"
# A read scope declared but not yet granted by Infra Mint: the PR plan leaves
# those resources out instead of failing (infra/issues/mint-scope-deadlock.md).
! grep -q -- "-exclude=" "$work/tofu.log" && ok "no excludes when the granted scopes are unknown" || fail "excluded without scopes"
: >"$work/tofu.log"
all="read:clients read:resource_servers read:roles read:actions read:branding read:custom_domains read:tenant_settings read:guardian_factors read:mfa_policies"
base_env TOFU_LOCK=false STUB_A0_READ_TOKEN="{\"access_token\":\"t\",\"scope\":\"$all read:flows\"}" \
  bash "$script" plan auth0 read "$work/scoped" >/dev/null 2>&1 || fail "scoped plan"
grep -q -- "-exclude=auth0_form.verify_email" "$work/tofu.log" &&
  grep -q -- "-exclude=auth0_flow_vault_connection.verify_email" "$work/tofu.log" &&
  ! grep -q -- "-exclude=auth0_flow\.\|-exclude=auth0_client" "$work/tofu.log" &&
  ok "plan leaves out only resources whose read scope is missing" || fail "excludes: $(grep plan "$work/tofu.log")"
grep -q -- "-exclude=data.auth0_connection.username_password" "$work/tofu.log" &&
  grep -q -- "-exclude=auth0_connection.username_password" "$work/tofu.log" &&
  ok "plan leaves out data sources whose read scope is missing" || fail "data excludes: $(grep plan "$work/tofu.log")"
grep -q "Not planned: auth0" "$work/summary.md" && ok "summary names what wasn't planned" || fail "not-planned summary"

# A credential change is flagged.
base_env STUB_CREDENTIAL=true bash "$script" plan auth0 read "$work/cred" >/dev/null 2>&1 || fail "credential plan"
grep -q "credential_change=yes" "$work/cred/result" && grep -q "Credential change" "$work/summary.md" && ok "credential changes are flagged" || fail "credential flag"

# A delete is flagged and listed, so the PR says what goes down (infra decision 0003).
base_env STUB_DELETE=true bash "$script" plan auth0 read "$work/del" >/dev/null 2>&1 || fail "delete plan"
grep -q "delete=yes" "$work/del/result" && grep -q "auth0_client.old" "$work/summary.md" && ok "deletes are flagged" || fail "delete flag: $(cat "$work/del/result")"
grep -q "delete=no" "$work/plan/result" && ok "no delete, no flag" || fail "delete=no missing"

# Failing guards fail the plan.
code=0
base_env STUB_GUARD_EXIT=1 bash "$script" plan auth0 read "$work/bad" >/dev/null 2>&1 || code=$?
[ "$code" != 0 ] && ok "failing guards fail the plan" || fail "guard failure ignored"

# Plans lock by default (main).
: >"$work/tofu.log"
base_env bash "$script" plan auth0 read "$work/main" >/dev/null 2>&1 || fail "main plan"
grep -q -- "-lock=true" "$work/tofu.log" && ok "plans on main lock" || fail "main plan lock"

# apply: apply credentials, exactly the saved plan, refuses a changed plan.
: >"$work/tofu.log"
base_env bash "$script" apply auth0 apply "$work/main" >/dev/null 2>&1 || fail "apply exited non-zero"
grep -q "AUTH0_DOMAIN=apply.auth0" "$work/tofu.log" && ok "apply role maps the apply secrets" || fail "apply secrets"
grep -q "tofu apply -no-color -input=false $work/main/plan.tfplan" "$work/tofu.log" && ok "apply applies the saved plan" || fail "apply args: $(cat "$work/tofu.log")"
echo tampered >>"$work/main/plan.tfplan"
: >"$work/tofu.log"
code=0
base_env bash "$script" apply auth0 apply "$work/main" >/dev/null 2>&1 || code=$?
[ "$code" != 0 ] && ! grep -q "tofu apply" "$work/tofu.log" && ok "apply refuses a plan whose hash changed" || fail "tampered plan applied"

# drift: exit 2 on drift, refresh-only without a lock.
code=0
base_env STUB_PLAN_EXIT=2 bash "$script" drift auth0 >/dev/null 2>&1 || code=$?
[ "$code" = 2 ] && grep -q -- "-refresh-only -lock=false" "$work/tofu.log" && ok "drift exits 2 on drift" || fail "drift: code $code"
base_env STUB_PLAN_EXIT=0 bash "$script" drift auth0 >/dev/null 2>&1 && ok "no drift passes" || fail "no drift"

grep -q "Drift: auth0: none" "$work/summary.md" && ok "no drift is in the summary" || fail "drift summary"
# Only settings the read credential can't see: no drift, unless a ruleset was
# edited since the last apply or it can't be told.
base_env STUB_UNREAD=true bash "$script" drift auth0 >"$work/drift.log" 2>&1 && grep -q "plan-summary: " "$work/drift.log" &&
  ok "auth0 options the read app can't see aren't drift" || fail "unread auth0 drift: $(cat "$work/drift.log")"
drift_edits='[{"name":"Main","updated_at":"2026-12-08T18:00:00Z"},{"name":"Main history","updated_at":"2026-12-08T18:00:00Z"},{"name":"CI","updated_at":"2026-12-24T01:48:01Z"}]'
github_drift() {
  local want=$1 what=$2 code=0
  shift 2
  base_env GH_INFRA_READ_TOKEN=gh-read GITHUB_REPOSITORY=o/r GH_API=https://gh \
    STUB_UNREAD=true STUB_WRITTEN_AT=2026-12-24T01:48:02Z STUB_RULESETS="$drift_edits" "$@" \
    bash "$script" drift github >"$work/drift.log" 2>&1 || code=$?
  [ "$code" = "$want" ] && ok "$what" || fail "$what: code $code, $(cat "$work/drift.log")"
}
github_drift 0 "settings the read App can't see aren't drift"
github_drift 0 "no difference and no edited ruleset isn't drift" STUB_PLAN_EXIT=0
github_drift 2 "a setting the read App sees changed is drift" STUB_UNREAD=false
github_drift 2 "a ruleset edited by hand is drift" STUB_WRITTEN_AT=2026-12-24T01:48:00Z
grep -q 'ruleset `CI` was edited' "$work/drift.log" && ok "drift names the edited ruleset" || fail "edited ruleset: $(cat "$work/drift.log")"
github_drift 2 "an edited ruleset is drift even when the refresh shows nothing" STUB_PLAN_EXIT=0 STUB_WRITTEN_AT=2026-12-24T01:48:00Z
github_drift 2 "can't tell when the last apply was counts as drift" STUB_WRITTEN_AT=
github_drift 1 "a drift plan that fails is an error" STUB_PLAN_EXIT=1

# Passphrase generations: 1 sets no TF_ENCRYPTION; later ones pass the
# generation's block and the old passphrase.
: >"$work/tofu.log"
base_env bash "$script" plan auth0 read "$work/gen1" >/dev/null 2>&1 || fail "generation 1 plan"
grep -q "TF_VAR_tofu_state_passphrase_old=unset TF_ENCRYPTION=unset" "$work/tofu.log" &&
  ok "generation 1 uses the committed encryption block" || fail "generation 1: $(cat "$work/tofu.log")"
: >"$work/tofu.log"
base_env TOFU_STATE_KEY_GEN=3 TOFU_STATE_PASSPHRASE_OLD=old-pass bash "$script" plan auth0 read "$work/gen3" >/dev/null 2>&1 || fail "generation 3 plan"
grep -q 'TF_VAR_tofu_state_passphrase_old=old-pass TF_ENCRYPTION={"state":{"method":"method.aes_gcm.gen_3"}}' "$work/tofu.log" &&
  ok "a later generation passes its block and the old passphrase" || fail "generation 3: $(cat "$work/tofu.log")"
bad_gen=no
for gen in 0 x 1.5 -2; do
  base_env TOFU_STATE_KEY_GEN=$gen bash "$script" plan auth0 read "$work/badgen" >/dev/null 2>&1 && bad_gen=$gen
done
[ "$bad_gen" = no ] && ok "bad generations are refused" || fail "generation '$bad_gen' accepted"

# rekey: skips a stack with no state or already on the current key, and
# otherwise pipes state pull into state push.
: >"$work/tofu.log"
: >"$work/curl.log"
code=0
env -i PATH="$PATH" TOFU_STATE_ORIGIN=https://state.example.com bash "$script" rekey auth0 >/dev/null 2>&1 || code=$?
[ "$code" = 3 ] && ok "rekey names what is missing" || fail "rekey without secrets: code $code"
base_env TOFU_STATE_KEY_GEN=2 bash "$script" rekey auth0 >/dev/null 2>&1 || fail "rekey with no state"
grep -q "^curl .*https://state.example.com/states/auth0" "$work/curl.log" && grep -q 'config: user = "tofu:state-pw"' "$work/curl.log" &&
  ok "rekey reads the raw state with the password on stdin" || fail "rekey curl: $(cat "$work/curl.log")"
! grep "^curl " "$work/curl.log" | grep -q state-pw && ok "the password isn't a curl argument" || fail "password on the command line"
! grep -q "tofu state" "$work/tofu.log" && ok "no state, nothing to rekey" || fail "rekeyed an empty state"
base_env TOFU_STATE_KEY_GEN=2 STUB_STATE='{"meta":{"key_provider.pbkdf2.gen_2":"x"}}' bash "$script" rekey auth0 >/dev/null 2>&1 || fail "rekey current"
! grep -q "tofu state" "$work/tofu.log" && ok "state on the current key is left alone" || fail "rekeyed current state"
base_env TOFU_STATE_KEY_GEN=2 TOFU_STATE_PASSPHRASE_OLD=old-pass STUB_STATE='{"meta":{"key_provider.pbkdf2.state":"x"}}' \
  bash "$script" rekey auth0 >/dev/null 2>&1 || fail "rekey old"
grep -q "tofu state pull" "$work/tofu.log" && grep -q 'pushed: {"plain":"state"}' "$work/tofu.log" &&
  grep -q "TF_VAR_tofu_state_passphrase_old=old-pass" "$work/tofu.log" &&
  ok "state on the old key is pulled and pushed back" || fail "rekey: $(cat "$work/tofu.log")"
grep -q "Rekey: auth0: re-encrypted with key_provider.pbkdf2.gen_2" "$work/summary.md" && ok "rekey writes a summary" || fail "rekey summary"

# Settings the read App can't see: no change when the last apply set them and
# no ruleset was edited since; a change when one was, or when it can't be told.
unread_plan() {
  base_env GH_INFRA_READ_TOKEN=gh-read STUB_CREDENTIAL=true GITHUB_REPOSITORY=o/r GH_API=https://gh "$@" \
    bash "$script" plan github read "$work/unread" >"$work/unread.log" 2>&1 || fail "unread plan: $(cat "$work/unread.log")"
}
rulesets='[{"name":"Main","updated_at":"2026-12-08T10:00:00.123-08:00"},{"name":"Main history","updated_at":"2026-12-08T18:00:00Z"},{"name":"CI","updated_at":"2026-12-24T01:48:01Z"},{"name":"Default","updated_at":"2027-01-01T00:00:00Z"}]'
unread_plan STUB_UNREAD=true STUB_WRITTEN_AT=2026-12-24T01:48:02Z STUB_RULESETS="$rulesets"
grep -q "^changes=no" "$work/unread/result" && grep -q "^credential_change=no" "$work/unread/result" &&
  grep -q "Nothing to apply" "$work/unread.log" && ok "settings the read App can't see don't ask for an apply" || fail "unread: $(cat "$work/unread/result")"
unread_plan STUB_UNREAD=true STUB_WRITTEN_AT=2026-12-24T01:48:00Z STUB_RULESETS="$rulesets"
grep -q "^changes=yes" "$work/unread/result" && grep -q "^credential_change=yes" "$work/unread/result" &&
  grep -q 'Ruleset `CI` was edited after the last apply' "$work/unread.log" && ok "a ruleset edited by hand asks for an apply" || fail "edited: $(cat "$work/unread/result")"
for unknown in "STUB_WRITTEN_AT=" "STUB_WRITTEN_AT=garbage" "STUB_RULESETS=[]"; do
  unread_plan STUB_UNREAD=true STUB_WRITTEN_AT=2026-12-24T01:48:02Z STUB_RULESETS="$rulesets" "$unknown"
  grep -q "^changes=yes" "$work/unread/result" && ok "can't tell counts as a change ($unknown)" || fail "$unknown: $(cat "$work/unread/result")"
done
base_env STUB_CREDENTIAL=true STUB_UNREAD=true bash "$script" plan auth0 read "$work/unread" >"$work/unread.log" 2>&1 || fail "unread auth0 plan"
grep -q "^changes=no" "$work/unread/result" && ok "auth0 options the read app can't see don't ask for an apply" || fail "unread auth0: $(cat "$work/unread/result")"
unread_plan STUB_WRITTEN_AT=2026-12-24T01:48:02Z STUB_RULESETS="$rulesets"
grep -q "^changes=yes" "$work/unread/result" && ok "any other change still asks" || fail "other change: $(cat "$work/unread/result")"

# github: the read App's token for plans, the infra App's for credential
# applies, and no everyday apply level (decision 0010).
code=0
base_env bash "$script" ready github read >/dev/null || code=$?
[ "$code" = 3 ] && ok "github needs its read token" || fail "github ready without a token: code $code"
: >"$work/tofu.log"
base_env GH_INFRA_READ_TOKEN=gh-read bash "$script" plan github read "$work/gh" >/dev/null 2>&1 || fail "github plan"
grep -q "GITHUB_TOKEN=gh-read" "$work/tofu.log" && ok "github plans read with the read App's token" || fail "github read token: $(cat "$work/tofu.log")"
: >"$work/tofu.log"
base_env GH_INFRA_CREDENTIALS_TOKEN=gh-write bash "$script" apply github credentials "$work/gh" >/dev/null 2>&1 || fail "github apply"
grep -q "GITHUB_TOKEN=gh-write" "$work/tofu.log" && ok "github applies with the infra App's token" || fail "github write token"
code=0
out=$(base_env GH_INFRA_READ_TOKEN=gh-read bash "$script" apply github apply "$work/gh" 2>&1) || code=$?
[ "$code" != 0 ] && grep -q "only in infra-credentials" <<<"$out" && ok "github has no everyday apply" || fail "github apply role: code $code, $out"

# cloudflare credentials apply mints an ephemeral token from the bootstrap
# token, runs tofu apply, syncs ACCESS_TEAM and ACCESS_AUD to jimhillr-pane's
# Worker settings while preserving existing bindings, and deletes the ephemeral
# token on exit.
base_env CLOUDFLARE_ACCOUNT_ID=acct CLOUDFLARE_INFRA_READ_TOKEN=read-cf \
  bash "$script" plan cloudflare read "$work/cf" >/dev/null 2>&1 || fail "cloudflare plan"
: >"$work/tofu.log"
: >"$work/curl.log"
base_env CF_API=https://cf CLOUDFLARE_ACCOUNT_ID=acct CLOUDFLARE_INFRA_CREDENTIALS_TOKEN=boot-cf \
  bash "$script" apply cloudflare credentials "$work/cf" >/dev/null 2>&1 || fail "cloudflare credentials apply"
grep -q "CLOUDFLARE_API_TOKEN=eph-token-val" "$work/tofu.log" &&
  ok "cloudflare credentials apply uses the short-lived ephemeral token" || fail "ephemeral token: $(cat "$work/tofu.log")"
grep -q 'POST.*"permission_groups":\[{"id":"e1"},{"id":"acct-access-write"},{"id":"w1"},{"id":"pw1"},{"id":"esw1"},{"id":"eraw1"},{"id":"r2w1"}\].*tokens' "$work/curl.log" &&
  ! grep -q "zone-access-write" "$work/curl.log" &&
  ok "ephemeral Cloudflare token picks account-scoped Access permission group, never zone-scoped" || fail "ephemeral permission scope: $(cat "$work/curl.log")"
grep -q 'POST.*"resources":{"com.cloudflare.api.account.acct":{"com.cloudflare.api.account.zone.\*":"\*"}},"permission_groups":\[{"id":"z1"},{"id":"dw1"},{"id":"zsw1"},{"id":"rw1"},{"id":"wrw1"},{"id":"waf1"},{"id":"errw1"}\]' "$work/curl.log" &&
  ok "ephemeral Cloudflare token can change DNS, zone settings and redirect rules on the account's zones" || fail "ephemeral zone policy: $(cat "$work/curl.log")"
grep -q "PATCH.*workers/scripts/jimhillr-pane/settings" "$work/curl.log" &&
  grep -q '"name":"ACCESS_TEAM","text":"jimhillr"' "$work/curl.log" &&
  grep -q '"name":"ACCESS_AUD","text":"aud-123"' "$work/curl.log" &&
  grep -q '"type":"assets","name":"ASSETS"' "$work/curl.log" &&
  grep -q '"type":"inherit","name":"EXISTING_SECRET"' "$work/curl.log" &&
  ok "cloudflare credentials apply syncs ACCESS_TEAM and ACCESS_AUD to jimhillr-pane while keeping existing bindings" || fail "worker sync: $(cat "$work/curl.log")"
grep -q "DELETE.*tokens/eph-1" "$work/curl.log" &&
  ok "ephemeral Cloudflare token is deleted on exit" || fail "ephemeral cleanup: $(cat "$work/curl.log")"
! grep "^curl " "$work/curl.log" | grep -qE "boot-cf|eph-token-val" &&
  ok "Cloudflare tokens reach curl on stdin, never in argv" || fail "token in curl argv"
code=0
base_env CF_API=https://cf CLOUDFLARE_ACCOUNT_ID=acct CLOUDFLARE_INFRA_CREDENTIALS_TOKEN=boot-cf \
  STUB_CF_GROUPS='{"success":true,"result":[{"id":"e1","name":"Account Settings Write","scopes":["com.cloudflare.api.account"]},{"id":"zone-access-write","name":"Access: Apps and Policies Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"w1","name":"Workers Scripts Write"},{"id":"pw1","name":"Pages Write","scopes":["com.cloudflare.api.account"]},{"id":"z1","name":"Zone Read","scopes":["com.cloudflare.api.account.zone"]},{"id":"dw1","name":"DNS Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"zsw1","name":"Zone Settings Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"rw1","name":"Dynamic URL Redirects Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"wrw1","name":"Workers Routes Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"waf1","name":"Zone WAF Write","scopes":["com.cloudflare.api.account.zone"]},{"id":"esw1","name":"Email Sending Write","scopes":["com.cloudflare.api.account"]},{"id":"eraw1","name":"Email Routing Addresses Write","scopes":["com.cloudflare.api.account"]},{"id":"errw1","name":"Email Routing Rules Write","scopes":["com.cloudflare.api.account.zone"]}]}' \
  bash "$script" apply cloudflare credentials "$work/cf" >/dev/null 2>&1 || code=$?
[ "$code" != 0 ] && ok "ephemeral Cloudflare token fails if only zone-scoped Access group exists" || fail "zone-only group accepted"

# auth0 credentials apply ensures the bootstrap client grant carries every
# required Management API scope (unioning with existing scopes) and skips PATCH
# when all required scopes are already present.
: >"$work/tofu.log"
: >"$work/curl.log"
base_env AUTH0_INFRA_CREDENTIALS_DOMAIN=a0.example AUTH0_INFRA_CREDENTIALS_CLIENT_ID=cred-id \
  AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET=cred-secret \
  bash "$script" apply auth0 credentials "$work/cred" >"$work/a0.log" 2>&1 || fail "auth0 credentials apply: $(cat "$work/a0.log")"
grep -q "AUTH0_DOMAIN=a0.example AUTH0_CLIENT_ID=cred-id" "$work/tofu.log" &&
  ok "auth0 credentials apply maps the credentials secrets" || fail "auth0 cred secrets: $(cat "$work/tofu.log")"
grep -q 'PATCH.*api/v2/client-grants/cgr-1' "$work/curl.log" &&
  grep -q '"custom:keep"' "$work/curl.log" &&
  grep -q '"create:resource_servers"' "$work/curl.log" &&
  grep -q '"create:roles"' "$work/curl.log" &&
  grep -q '"create:actions"' "$work/curl.log" &&
  grep -q '"update:actions"' "$work/curl.log" &&
  ok "auth0 credentials apply patches missing scopes while keeping existing ones" || fail "auth0 grant patch: $(cat "$work/curl.log")"
! grep "^curl " "$work/curl.log" | grep -qE "cred-secret|a0-mgmt-token" &&
  ok "Auth0 credentials secret and token reach curl on stdin, never in argv" || fail "auth0 secret in curl argv: $(cat "$work/curl.log")"
grep -q "::add-mask::a0-mgmt-token" "$work/a0.log" &&
  ok "Auth0 management token is masked in logs" || fail "auth0 token not masked"

: >"$work/tofu.log"
: >"$work/curl.log"
full_scopes='["read:clients","update:clients","create:clients","delete:clients","update:client_keys","read:client_grants","create:client_grants","update:client_grants","read:resource_servers","create:resource_servers","update:resource_servers","read:roles","create:roles","update:roles","read:actions","create:actions","update:actions","read:branding","update:branding","read:custom_domains","create:custom_domains","update:custom_domains","read:tenant_settings","update:tenant_settings","read:guardian_factors","update:guardian_factors","read:mfa_policies","update:mfa_policies","read:forms","create:forms","update:forms","read:flows","create:flows","update:flows","read:flows_vault_connections","create:flows_vault_connections","update:flows_vault_connections","read:connections","read:connections_options","update:connections","update:connections_options","read:prompts","update:prompts"]'
base_env AUTH0_INFRA_CREDENTIALS_DOMAIN=a0.example AUTH0_INFRA_CREDENTIALS_CLIENT_ID=cred-id \
  AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET=cred-secret \
  STUB_A0_GRANTS="[{\"id\":\"cgr-1\",\"scope\":$full_scopes}]" \
  bash "$script" apply auth0 credentials "$work/cred" >/dev/null 2>&1 || fail "auth0 credentials apply (already complete)"
! grep -q 'PATCH.*api/v2/client-grants' "$work/curl.log" &&
  grep -q "AUTH0_DOMAIN=a0.example AUTH0_CLIENT_ID=cred-id" "$work/tofu.log" &&
  ok "auth0 credentials apply skips PATCH when all required scopes are already present" || fail "unexpected auth0 grant PATCH: $(cat "$work/curl.log")"

# Nothing is built while a secret is set (SEC-009), and a missing binary
# stops the run before any credential is used.
[ ! -s "$work/cargo.log" ] && ok "tofu.sh runs the built binary, never cargo" || fail "cargo ran: $(cat "$work/cargo.log")"
: >"$work/tofu.log"
: >"$work/curl.log"
for args in "plan auth0 read $work/unbuilt" "apply auth0 apply $work/gen1" "rekey auth0"; do
  code=0
  # shellcheck disable=SC2086
  out=$(base_env INFRA_BIN="$work/none" bash "$script" $args 2>&1) || code=$?
  [ "$code" = 1 ] && grep -q "isn't built" <<<"$out" && [ ! -s "$work/tofu.log" ] && [ ! -s "$work/curl.log" ] &&
    ok "${args%% *} stops when infra isn't built" || fail "unbuilt ${args%% *}: code $code, $out"
done
base_env INFRA_BIN= STUB_UNREAD=true bash "$script" drift auth0 >/dev/null 2>&1 && grep -q "^cargo run" "$work/cargo.log" &&
  ok "drift still builds, until its workflow goes" || fail "drift without a built binary"

# Bad input.
base_env bash "$script" plan "../etc" read "$work/x" >/dev/null 2>&1 && fail "bad stack accepted" || ok "bad stack names are refused"
base_env bash "$script" plan auth0 admin "$work/x" >/dev/null 2>&1 && fail "bad role accepted" || ok "unknown roles are refused"

if [ "$failures" -gt 0 ]; then
  echo "tofu.sh tests: $failures failed"
  exit 1
fi
echo "tofu.sh tests: all passed"
