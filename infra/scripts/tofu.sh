#!/usr/bin/env bash
# Plan and apply one infra stack with OpenTofu, for the workflows (decisions
# 0007, 0009 and 0010). The workflows stay thin; the steps are here so they
# can be tested.
#
#   tofu.sh ready   STACK ROLE         exit 3, naming what is missing, if the
#                                      secrets for STACK and ROLE aren't set
#   tofu.sh plan    STACK ROLE OUT     plan into OUT/: plan.tfplan (encrypted),
#                                      plan.txt, report.json, plan.sha256
#   tofu.sh apply   STACK ROLE DIR     apply exactly DIR/plan.tfplan after
#                                      checking DIR/plan.sha256
#   tofu.sh drift   STACK              refresh-only plan; exit 2 on drift,
#                                      not on settings the read credential
#                                      can't see (plan_rules/src/hidden.rs)
#   tofu.sh rekey   STACK              re-encrypt STACK's state with the
#                                      current passphrase, after a rotation
#
# ROLE picks the vendor credentials: `read` (PR plans, plans on main and
# drift), `apply` (the infra environment) or `credentials` (the
# infra-credentials environment, decision 0010). They come from the
# environment under their GitHub secret names and are mapped to the names the
# provider reads; nothing is written to disk.
#
# It builds nothing: a dependency's build script or proc macro would run with
# the secrets in its environment (SEC-009). Run `cargo build` first, in a step
# with no secrets; INFRA_BIN names the binary when it isn't target/debug/infra.
# Only `drift` still builds, until its workflow goes
# (operate/issues/jobs-infra-drift.md).
#
# Always needs TOFU_STATE_ORIGIN, TF_HTTP_PASSWORD (the read password for PR
# plans and drift, the write password otherwise) and TOFU_STATE_PASSPHRASE.
# A PR plan (TOFU_LOCK=false) reads state without locking.
#
# The passphrase has generations (infra/issues/iac-rotate-state-passphrase.md).
# TOFU_STATE_KEY_GEN (default 1) is the current one; from 2 on, the state is
# encrypted under that generation's key name and TOFU_STATE_PASSPHRASE_OLD,
# the previous passphrase, is the fallback, so state written before a
# rotation still reads until `rekey` re-encrypts it.
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
die() { echo "tofu.sh: $*" >&2; exit 1; }
CF_API=${CF_API:-https://api.cloudflare.com/client/v4}
GH_API=${GH_API:-https://api.github.com}
AUTH0_SCHEME=${AUTH0_SCHEME:-https}
infra_bin=${INFRA_BIN:-$here/target/debug/infra}
AUTH0_CREDENTIALS_SCOPES='["read:clients","update:clients","create:clients","delete:clients","update:client_keys","read:client_grants","create:client_grants","update:client_grants","read:resource_servers","create:resource_servers","update:resource_servers","read:roles","create:roles","update:roles","read:actions","create:actions","update:actions","read:branding","update:branding","read:custom_domains","create:custom_domains","update:custom_domains","read:tenant_settings","update:tenant_settings","read:guardian_factors","update:guardian_factors","read:mfa_policies","update:mfa_policies","read:forms","create:forms","update:forms","read:flows","create:flows","update:flows","read:flows_vault_connections","create:flows_vault_connections","update:flows_vault_connections","read:connections","read:connections_options","update:connections","update:connections_options","read:prompts","update:prompts"]'
cf_ephemeral_token_id=""
cf_cleanup() {
  if [ -n "$cf_ephemeral_token_id" ] && [ -n "${CLOUDFLARE_INFRA_CREDENTIALS_TOKEN:-}" ] && [ -n "${CLOUDFLARE_ACCOUNT_ID:-}" ]; then
    curl -sS -X DELETE -K - "$CF_API/accounts/$CLOUDFLARE_ACCOUNT_ID/tokens/$cf_ephemeral_token_id" >/dev/null 2>&1 \
      <<<"header = \"Authorization: Bearer $CLOUDFLARE_INFRA_CREDENTIALS_TOKEN\"" || true
  fi
}
trap cf_cleanup EXIT

mode=${1:-}
stack=${2:-}
[ -n "$mode" ] && [ -n "$stack" ] || die "usage: tofu.sh ready|plan|apply|drift|rekey STACK [ROLE] [DIR]"
[[ "$stack" =~ ^[a-z0-9_-]+$ ]] || die "bad stack name '$stack'"
[ -d "$here/out/$stack" ] || die "no stack $stack in infra/out/"

role_upper() {
  case "$1" in
    read) echo READ ;;
    apply) echo APPLY ;;
    credentials) echo CREDENTIALS ;;
    *) die "unknown role '$1' (read, apply or credentials)" ;;
  esac
}

# The GitHub secret names STACK needs for ROLE, one per line.
needed() {
  local r
  r=$(role_upper "$2")
  echo TOFU_STATE_ORIGIN
  echo TF_HTTP_PASSWORD
  echo TOFU_STATE_PASSPHRASE
  case "$1" in
    auth0)
      echo "AUTH0_INFRA_${r}_DOMAIN"
      echo "AUTH0_INFRA_${r}_CLIENT_ID"
      echo "AUTH0_INFRA_${r}_CLIENT_SECRET"
      ;;
    cloudflare)
      echo "CLOUDFLARE_INFRA_${r}_TOKEN"
      echo CLOUDFLARE_ACCOUNT_ID
      ;;
    github)
      # Every github change is a credential change (decision 0010), so it
      # has no everyday apply level. The tokens are minted per run from the
      # infra GitHub Apps by actions/create-github-app-token.
      [ "$r" != APPLY ] || die "the github stack applies only in infra-credentials (decision 0010)"
      echo "GH_INFRA_${r}_TOKEN"
      ;;
    *) die "no credentials known for stack $1; add them to infra/scripts/tofu.sh" ;;
  esac
}

ready() {
  local missing="" name
  for name in $(needed "$1" "$2"); do
    [ -n "${!name:-}" ] || missing="$missing $name"
  done
  if [ -n "$missing" ]; then
    echo "tofu.sh: $1 ($2) is not set up yet; missing:$missing"
    return 3
  fi
}

# Mint a short-lived (15 min) Cloudflare account-owned token using the
# bootstrap CLOUDFLARE_INFRA_CREDENTIALS_TOKEN (Account API Tokens: Write) so
# `apply credentials (cloudflare)` can manage Access and sync Worker vars
# without any manual edits to the bootstrap token; deleted in the EXIT trap.
cf_mint_ephemeral_token() {
  local groups acct ids="[]" zids="[]" name id expires body out val
  groups=$(curl -sS --fail -K - "$CF_API/accounts/$CLOUDFLARE_ACCOUNT_ID/tokens/permission_groups?per_page=1000" \
    <<<"header = \"Authorization: Bearer $CLOUDFLARE_INFRA_CREDENTIALS_TOKEN\"") ||
    die "cloudflare: failed to list token permission groups"
  for name in "Account Settings Write" "Access: Apps and Policies Write" "Workers Scripts Write" "Pages Write" "Email Sending Write" "Email Routing Addresses Write" "Workers R2 Storage Write"; do
    # Filter to account scope: Cloudflare returns duplicate names for zone and
    # account scopes (e.g. "Access: Apps and Policies Write"), and attaching a
    # zone-scoped group to an account policy causes 403 auth.forbidden (1010).
    id=$(jq -r --arg n "$name" \
      '[.result[] | select(.name == $n and ((.scopes // []) | (length == 0) or (index("com.cloudflare.api.account") != null)))][0].id // empty' \
      <<<"$groups")
    [ -n "$id" ] || die "cloudflare: missing permission group '$name'"
    ids=$(jq -c --arg id "$id" '. + [{id: $id}]' <<<"$ids")
  done
  # The account groups above and these zone groups are jimhillr-infra-apply's
  # (infra/docs/secrets.toml; a test in src/scopes.rs keeps them equal: on
  # 2026-12-22 this list lacked Email Routing and the apply got a 403). The
  # zone groups go on every zone in
  # the account, so a credential-level apply of the cloudflare stack can
  # also change its DNS records, zone settings, redirect rules, Workers
  # routes and rate limiting rules.
  for name in "Zone Read" "DNS Write" "Zone Settings Write" "Dynamic URL Redirects Write" "Workers Routes Write" "Zone WAF Write" "Email Routing Rules Write"; do
    id=$(jq -r --arg n "$name" \
      '[.result[] | select(.name == $n and ((.scopes // []) | index("com.cloudflare.api.account.zone") != null))][0].id // empty' \
      <<<"$groups")
    [ -n "$id" ] || die "cloudflare: missing zone permission group '$name'"
    zids=$(jq -c --arg id "$id" '. + [{id: $id}]' <<<"$zids")
  done
  acct="com.cloudflare.api.account.$CLOUDFLARE_ACCOUNT_ID"
  expires=$(date -u -d "+15 minutes" +%Y-%m-%dT%H:%M:%SZ)
  body=$(jq -cn --arg n "jimhillr-infra-apply-ephemeral" --arg acct "$acct" --argjson ids "$ids" --argjson zids "$zids" --arg e "$expires" \
    '{name: $n, policies: [{effect: "allow", resources: {($acct): "*"}, permission_groups: $ids},
      {effect: "allow", resources: {($acct): {"com.cloudflare.api.account.zone.*": "*"}}, permission_groups: $zids}], expires_on: $e}')
  out=$(curl -sS --fail -X POST -H "Content-Type: application/json" -K - --data-binary "$body" \
    "$CF_API/accounts/$CLOUDFLARE_ACCOUNT_ID/tokens" \
    <<<"header = \"Authorization: Bearer $CLOUDFLARE_INFRA_CREDENTIALS_TOKEN\"") ||
    die "cloudflare: failed to mint ephemeral apply token"
  jq -e '.success == true' >/dev/null <<<"$out" || die "cloudflare: ephemeral token error"
  cf_ephemeral_token_id=$(jq -r '.result.id // empty' <<<"$out")
  val=$(jq -r '.result.value // empty' <<<"$out")
  [ -n "$val" ] || die "cloudflare: empty ephemeral token value"
  echo "::add-mask::$val"
  export CLOUDFLARE_API_TOKEN=$val
}

# Sync non-secret Access outputs (pane_access_team, pane_access_aud) straight
# to the jimhillr-pane Worker's plain_text bindings (preserved across Wrangler
# deploys by keep_vars = true) so there is zero manual copy-paste.
cf_sync_pane_access_vars() {
  local outputs team aud current bindings payload resp
  outputs=$(cd "$here/out/cloudflare" && tofu output -json) || return 0
  team=$(jq -r 'if .pane_access_team.sensitive == true then "" else (.pane_access_team.value // "") end' <<<"$outputs")
  aud=$(jq -r 'if .pane_access_aud.sensitive == true then "" else (.pane_access_aud.value // "") end' <<<"$outputs")
  [ -n "$team" ] && [ -n "$aud" ] || return 0
  current=$(curl -sS --fail -K - "$CF_API/accounts/$CLOUDFLARE_ACCOUNT_ID/workers/scripts/jimhillr-pane/settings" \
    <<<"header = \"Authorization: Bearer $CLOUDFLARE_API_TOKEN\"") ||
    die "cloudflare: failed to read jimhillr-pane Worker settings"
  bindings=$(jq -c --arg team "$team" --arg aud "$aud" '
    [(.result.bindings // [])[]
      | select(.name != "ACCESS_TEAM" and .name != "ACCESS_AUD")
      | if .type == "secret_text" then {type: "inherit", name: .name} else . end]
    + [{type: "plain_text", name: "ACCESS_TEAM", text: $team},
       {type: "plain_text", name: "ACCESS_AUD", text: $aud}]
  ' <<<"$current")
  payload=$(jq -cn --argjson b "$bindings" '{bindings: $b}')
  resp=$(curl -sS --fail -X PATCH -K - -F "settings=$payload;type=application/json" \
    "$CF_API/accounts/$CLOUDFLARE_ACCOUNT_ID/workers/scripts/jimhillr-pane/settings" \
    <<<"header = \"Authorization: Bearer $CLOUDFLARE_API_TOKEN\"") ||
    die "cloudflare: failed to update jimhillr-pane Worker Access vars"
  jq -e '.success == true' >/dev/null <<<"$resp" || die "cloudflare: updating jimhillr-pane Access vars failed"
  echo "Synced \`ACCESS_TEAM\` and \`ACCESS_AUD\` to Worker \`jimhillr-pane\`." | summary
}

# Ensure the bootstrap Auth0 infra-credentials M2M app's Management API grant
# carries every scope listed in standards/docs/runbooks/infra-credentials-environment.md
# (preserving any existing scopes) so `apply credentials (auth0)` picks up newly
# added resource types (resource servers, roles, actions) without manual dashboard
# edits. OpenTofu then requests a fresh Management API token with those scopes.
auth0_ensure_credentials_grant() {
  local d=$AUTH0_INFRA_CREDENTIALS_DOMAIN aud="https://$AUTH0_INFRA_CREDENTIALS_DOMAIN/api/v2/"
  local out token cid_q aud_q grants grant_id current missing merged body
  out=$(A0_SECRET=$AUTH0_INFRA_CREDENTIALS_CLIENT_SECRET jq -cn \
    --arg id "$AUTH0_INFRA_CREDENTIALS_CLIENT_ID" \
    --arg aud "$aud" \
    '{grant_type: "client_credentials", client_id: $id, client_secret: env.A0_SECRET, audience: $aud}' |
    curl -sS --fail -X POST -H "Content-Type: application/json" --data-binary @- \
      "$AUTH0_SCHEME://$d/oauth/token") ||
    die "auth0: failed to mint management token for credentials grant sync"
  token=$(jq -r '.access_token // empty' <<<"$out")
  [ -n "$token" ] || die "auth0: empty management token for credentials grant sync"
  echo "::add-mask::$token"
  cid_q=$(jq -rn --arg c "$AUTH0_INFRA_CREDENTIALS_CLIENT_ID" '$c | @uri')
  aud_q=$(jq -rn --arg a "$aud" '$a | @uri')
  grants=$(curl -sS --fail -K - \
    "$AUTH0_SCHEME://$d/api/v2/client-grants?client_id=$cid_q&audience=$aud_q" \
    <<<"header = \"Authorization: Bearer $token\"") ||
    die "auth0: failed to list client grants for infra-credentials"
  grant_id=$(jq -r '.[0].id // empty' <<<"$grants")
  [ -n "$grant_id" ] || die "auth0: no Management API client grant found for infra-credentials"
  current=$(jq -c '.[0].scope // []' <<<"$grants")
  missing=$(jq -cn --argjson have "$current" --argjson req "$AUTH0_CREDENTIALS_SCOPES" \
    '$req - $have | length')
  if [ "$missing" -gt 0 ]; then
    merged=$(jq -cn --argjson have "$current" --argjson req "$AUTH0_CREDENTIALS_SCOPES" \
      '$have + ($req - $have)')
    body=$(jq -cn --argjson s "$merged" '{scope: $s}')
    curl -sS --fail -X PATCH -H "Content-Type: application/json" -K - --data-binary "$body" \
      "$AUTH0_SCHEME://$d/api/v2/client-grants/$grant_id" \
      <<<"header = \"Authorization: Bearer $token\"" >/dev/null ||
      die "auth0: failed to update infra-credentials client grant scopes"
  fi
}

# The Management API read scope each Auth0 resource type needs. A scope
# declared for infra-read in infra/docs/secrets.toml reaches it only when
# Infra Mint runs after the PR lands, so a PR plan leaves out the resources
# its read credential can't read yet instead of failing with a 403 (Jim,
# 2026-12-15: "NEVER ask for manual tasks if it can be done with IaC";
# infra/issues/mint-scope-deadlock.md). The apply on main plans them all.
auth0_read_scope() {
  case "$1" in
    auth0_client) echo read:clients ;;
    auth0_resource_server | auth0_resource_server_scope) echo read:resource_servers ;;
    auth0_role | auth0_role_permission) echo read:roles ;;
    auth0_action | auth0_trigger_action) echo read:actions ;;
    auth0_branding | auth0_branding_theme) echo read:branding ;;
    auth0_custom_domain | auth0_custom_domain_default) echo read:custom_domains ;;
    auth0_tenant) echo read:tenant_settings ;;
    auth0_guardian) echo read:guardian_factors ;;
    auth0_form) echo read:forms ;;
    auth0_flow) echo read:flows ;;
    auth0_flow_vault_connection) echo read:flows_vault_connections ;;
    auth0_connection) echo read:connections ;;
    auth0_prompt) echo read:prompts ;;
  esac
}

# `-exclude=` arguments for the auth0 resources the read credential can't
# read yet, one per line. Says nothing when the granted scopes can't be read.
auth0_unreadable_excludes() {
  local d=$AUTH0_INFRA_READ_DOMAIN out granted type name need
  out=$(A0_SECRET=$AUTH0_INFRA_READ_CLIENT_SECRET jq -cn \
    --arg id "$AUTH0_INFRA_READ_CLIENT_ID" \
    --arg aud "https://$d/api/v2/" \
    '{grant_type: "client_credentials", client_id: $id, client_secret: env.A0_SECRET, audience: $aud}' |
    curl -sS --fail -X POST -H "Content-Type: application/json" --data-binary @- \
      "$AUTH0_SCHEME://$d/oauth/token" 2>/dev/null) || return 0
  granted=$(jq -r '.scope // empty' <<<"$out" 2>/dev/null) || return 0
  [ -n "$granted" ] || return 0
  # Data sources too: the passkeys import finds the connection with one.
  while read -r prefix type name; do
    need=$(auth0_read_scope "$type")
    [ -n "$need" ] || continue
    [[ " $granted " == *" $need "* ]] || echo "-exclude=${prefix#-}$type.$name"
  done < <(jq -r '(.resource // {} | to_entries[] | .key as $t | .value | keys[] | "- \($t) \(.)"),
    (.data // {} | to_entries[] | .key as $t | .value | keys[] | "data. \($t) \(.)")' \
    "$here/out/auth0/main.tf.json")
}

# Map the role's secrets to the provider's own variable names.
credentials() {
  local r
  r=$(role_upper "$2")
  case "$1" in
    auth0)
      local d="AUTH0_INFRA_${r}_DOMAIN" i="AUTH0_INFRA_${r}_CLIENT_ID" s="AUTH0_INFRA_${r}_CLIENT_SECRET"
      if [ "$r" = CREDENTIALS ]; then
        auth0_ensure_credentials_grant
      fi
      export AUTH0_DOMAIN=${!d} AUTH0_CLIENT_ID=${!i} AUTH0_CLIENT_SECRET=${!s}
      ;;
    cloudflare)
      if [ "$r" = CREDENTIALS ]; then
        cf_mint_ephemeral_token
      else
        local t="CLOUDFLARE_INFRA_${r}_TOKEN"
        export CLOUDFLARE_API_TOKEN=${!t}
      fi
      export TF_VAR_cloudflare_account_id=$CLOUDFLARE_ACCOUNT_ID
      ;;
    github)
      local t="GH_INFRA_${r}_TOKEN"
      export GITHUB_TOKEN=${!t}
      ;;
  esac
  passphrase
}

# The state passphrase, and from generation 2 the encryption block with the
# previous one as the fallback (OpenTofu merges TF_ENCRYPTION over the
# committed generation 1 block).
passphrase() {
  local gen=${TOFU_STATE_KEY_GEN:-1}
  [[ "$gen" =~ ^[1-9][0-9]{0,5}$ ]] || die "TOFU_STATE_KEY_GEN must be a whole number from 1, got '$gen'"
  export TF_VAR_tofu_state_passphrase=$TOFU_STATE_PASSPHRASE
  unset TF_ENCRYPTION TF_VAR_tofu_state_passphrase_old
  if [ "$gen" -gt 1 ]; then
    TF_ENCRYPTION=$(infra encryption "$gen")
    export TF_ENCRYPTION
    export TF_VAR_tofu_state_passphrase_old=${TOFU_STATE_PASSPHRASE_OLD:-}
  fi
  export TF_IN_AUTOMATION=1 TF_INPUT=0
}

infra() {
  if [ "$mode" = drift ] && [ -z "${INFRA_BIN:-}" ]; then
    (cd "$here" && cargo run --quiet -- "$@")
  else
    "$infra_bin" "$@"
  fi
}

# Stop before any credential is used when the binary wasn't built.
built() {
  [ -x "$infra_bin" ] || die "$infra_bin isn't built; run \`cargo build\` in infra/ first, in a step with no secrets"
}

init() {
  local args
  mapfile -t args < <(infra backend-config "$1" "$TOFU_STATE_ORIGIN")
  (cd "$here/out/$1" && tofu init -input=false -lockfile=readonly -no-color "${args[@]}" >/dev/null)
}

summary() { cat >>"${GITHUB_STEP_SUMMARY:-/dev/null}"; }

# Whether a ruleset the github stack manages was edited after the last apply:
# 0 yes (prints its name), 1 no, 2 can't tell (prints why). The read
# credential can't see a bypass list, so the plan alone can't show a door
# someone added by hand; GitHub does say when each ruleset last changed, and
# the state Worker when the last apply ended. Can't tell counts as a change.
github_rulesets_edited() {
  local applied since list names name at edited=""
  list=$(curl -sS --fail --max-time 30 -K- "$GH_API/repos/$GITHUB_REPOSITORY/rulesets?per_page=100" \
    <<<"header = \"Authorization: Bearer $GITHUB_TOKEN\"") || { echo "GitHub didn't list the rulesets"; return 2; }
  names=$(jq -r '.resource.github_repository_ruleset[].name' "$here/out/github/main.tf.json") && [ -n "$names" ] ||
    { echo "the stack names no ruleset"; return 2; }
  while IFS= read -r name; do
    at=$(jq -r --arg n "$name" '[.[] | select(.name == $n) | .updated_at][0] // empty' <<<"$list") &&
      [ -n "$at" ] && at=$(date -u -d "$at" +%s) || { echo "GitHub gave no edit time for \`$name\`"; return 2; }
    edited+="$at $name"$'\n'
  done <<<"$names"
  applied=$(curl -sS --fail --max-time 30 -o /dev/null -D - -K- "$TOFU_STATE_ORIGIN/states/github" \
    <<<"user = \"tofu:$TF_HTTP_PASSWORD\"" | tr -d '\r' | sed -n 's/^x-state-written-at: *//Ip') &&
    [ -n "$applied" ] && since=$(date -u -d "$applied" +%s) || { echo "the state Worker gave no time for the last apply"; return 2; }
  while read -r at name; do
    if [ -n "$at" ] && [ "$at" -gt "$since" ]; then
      echo "$name"
      return 0
    fi
  done <<<"$edited"
  return 1
}

plan() {
  local out=$3 lock=${TOFU_LOCK:-true} code=0
  mkdir -p "$out"
  out=$(cd "$out" && pwd)
  init "$1"
  local skip=()
  if [ "$1" = auth0 ] && [ "$2" = read ]; then
    mapfile -t skip < <(auth0_unreadable_excludes)
  fi
  (cd "$here/out/$1" && tofu plan -no-color -lock="$lock" -detailed-exitcode "${skip[@]}" -out="$out/plan.tfplan") \
    >"$out/plan.log" 2>&1 || code=$?
  if [ "${#skip[@]}" -gt 0 ]; then
    {
      echo "### Not planned: $1"
      echo
      echo "The read credential doesn't hold these resources' read scopes yet. Infra Mint grants the scopes declared in \`infra/docs/secrets.toml\` after this lands, and the apply on main plans every resource."
      echo
      printf -- '- `%s`\n' "${skip[@]#-exclude=}"
      echo
    } | summary
  fi
  if [ "$code" -eq 1 ]; then
    cat "$out/plan.log" >&2
    die "plan failed for $1"
  fi
  (cd "$here/out/$1" && tofu show -no-color "$out/plan.tfplan") >"$out/plan.txt"
  (cd "$here/out/$1" && tofu show -json "$out/plan.tfplan") >"$out/plan.json"
  local guard=0
  infra guard "$out/plan.json" --report "$out/report.json" >"$out/guard.txt" 2>&1 || guard=$?
  # The JSON plan is only for the guards; it isn't kept or uploaded.
  rm -f "$out/plan.json"
  (cd "$out" && sha256sum plan.tfplan >plan.sha256)
  local changes=no credential=no delete=no
  [ "$code" -eq 2 ] && changes=yes
  jq -e '.credential_change == true' "$out/report.json" >/dev/null 2>&1 && credential=yes
  jq -e '.delete == true' "$out/report.json" >/dev/null 2>&1 && delete=yes
  # A plan that only sets again what its credential can't read, exactly as the
  # last apply set it, changes nothing (plan_rules/src/hidden.rs), unless someone edited
  # a ruleset since.
  local unread="" edited=1 why=""
  if jq -e '.only_unread == true' "$out/report.json" >/dev/null 2>&1; then
    if [ "$1" = github ]; then
      edited=0
      why=$(github_rulesets_edited) || edited=$?
    fi
    case "$edited" in
      0) unread="Ruleset \`$why\` was edited after the last apply, outside this code. Its bypass list may have changed; an apply sets it back." ;;
      1)
        changes=no credential=no
        unread="Nothing to apply: the updates in this plan are settings the vendor doesn't show the read credential, and the last apply already set them so."
        ;;
      *) unread="These updates are settings GitHub doesn't show the read credential. They count as a change because it can't be told whether a ruleset was edited since the last apply: $why." ;;
    esac
    echo "$unread" >>"$out/guard.txt"
  fi
  echo "changes=$changes" >"$out/result"
  echo "credential_change=$credential" >>"$out/result"
  echo "delete=$delete" >>"$out/result"
  echo "stack=$1" >>"$out/result"
  {
    echo "### Plan: $1"
    echo
    [ -z "$unread" ] || printf '%s\n\n' "$unread"
    [ "$credential" = yes ] && echo "**Credential change**: applies only after Jim approves it in \`infra-credentials\` (decision 0010)." && echo
    if [ "$delete" = yes ]; then
      echo "**Deletes** (infra decision 0003): the PR's Attention section must say what each takes down and for how long; any downtime needs Jim's approval."
      echo
      jq -r '.deletes[] | "- \(.verb) `\(.address)`"' "$out/report.json"
      echo
    fi
    echo "| | |"
    echo "| --- | --- |"
    echo "| Changes | $changes |"
    echo "| Credential change | $credential |"
    echo "| Deletes | $delete |"
    echo "| Guards | $([ "$guard" -eq 0 ] && echo pass || echo FAIL) |"
    echo "| Plan SHA-256 | \`$(cut -d' ' -f1 "$out/plan.sha256")\` |"
    echo
    echo '<details><summary>Plan</summary>'
    echo
    echo '```'
    cat "$out/plan.txt"
    echo '```'
    echo
    echo '</details>'
    echo
    echo '```'
    cat "$out/guard.txt"
    echo '```'
  } | summary
  cat "$out/plan.txt"
  cat "$out/guard.txt"
  [ "$guard" -eq 0 ] || die "the plan guards failed for $1"
}

apply() {
  local dir
  dir=$(cd "$3" && pwd)
  (cd "$dir" && sha256sum --check --quiet plan.sha256) || die "plan.tfplan doesn't match plan.sha256; not applying"
  init "$1"
  # Exactly the saved plan: OpenTofu refuses it if state changed since.
  (cd "$here/out/$1" && tofu apply -no-color -input=false "$dir/plan.tfplan")
  if [ "$1" = cloudflare ] && [ "$2" = credentials ]; then
    cf_sync_pane_access_vars
  fi
  echo "### Applied: $1 (plan \`$(cut -d' ' -f1 "$dir/plan.sha256")\`)" | summary
}

drift() {
  init "$1"
  local code=0 dir edited=1 why="" note="none"
  dir=$(mktemp -d)
  (cd "$here/out/$1" && tofu plan -no-color -refresh-only -lock=false -detailed-exitcode -out="$dir/drift.tfplan") || code=$?
  case "$code" in
    0) ;;
    2)
      # The JSON plan holds values, so it goes as soon as it is read.
      (cd "$here/out/$1" && tofu show -json "$dir/drift.tfplan") >"$dir/drift.json"
      infra drift "$dir/drift.json" --report "$dir/report.json"
      rm -f "$dir/drift.json"
      if jq -e '.only_unread == true' "$dir/report.json" >/dev/null 2>&1; then
        code=0
        note="none; the differences in the log are settings the vendor doesn't show the read credential, or ones it writes itself"
      fi
      ;;
  esac
  rm -rf "$dir"
  case "$code" in
    0) ;;
    2) drifted "$1" "the live settings differ from state; see the log"; return 2 ;;
    *) die "drift plan failed for $1" ;;
  esac
  # A refresh can't show a bypass someone added to a ruleset by hand.
  if [ "$1" = github ]; then
    edited=0
    why=$(github_rulesets_edited) || edited=$?
  fi
  case "$edited" in
    0) drifted "$1" "ruleset \`$why\` was edited after the last apply, outside this code"; return 2 ;;
    1) drifted "$1" "$note" ;;
    *) drifted "$1" "can't tell whether a ruleset was edited since the last apply: $why"; return 2 ;;
  esac
}

# Say a stack's drift result in the log and the job summary.
drifted() {
  echo "### Drift: $1: $2"
  echo "### Drift: $1: $2" | summary
}

# Re-encrypt a stack's state under the current generation's key. The key
# names in the state's `meta` are plain text, so a stack already on the
# current key, or with no state yet, is left alone: each push is a new
# version in D1, and the Worker keeps only the last 10.
rekey() {
  local key raw
  key="key_provider.pbkdf2.$(jq -r '.state.method' <<<"${TF_ENCRYPTION:-$(infra encryption 1)}" | sed 's/^method\.aes_gcm\.//')"
  raw=$(curl -sS --fail --max-time 30 -K- "$TOFU_STATE_ORIGIN/states/$1" <<<"user = \"tofu:$TF_HTTP_PASSWORD\"") ||
    die "can't read the $1 state"
  if [ -z "$raw" ]; then
    echo "### Rekey: $1: no state yet" | summary
    return 0
  fi
  if jq -e --arg key "$key" '.meta | has($key)' <<<"$raw" >/dev/null; then
    echo "### Rekey: $1: already on $key" | summary
    return 0
  fi
  init "$1"
  # The decrypted state goes through the pipe only, never to a file.
  (cd "$here/out/$1" && tofu state pull | tofu state push -no-color -) >/dev/null ||
    die "rekey failed for $1"
  echo "### Rekey: $1: re-encrypted with $key" | summary
}

# The state secrets alone: rekey touches no vendor.
state_ready() {
  local missing="" name
  for name in TOFU_STATE_ORIGIN TF_HTTP_PASSWORD TOFU_STATE_PASSPHRASE; do
    [ -n "${!name:-}" ] || missing="$missing $name"
  done
  [ -z "$missing" ] || { echo "tofu.sh: rekey $1 is not set up yet; missing:$missing" >&2; return 3; }
}

case "$mode" in
  ready) ready "$stack" "${3:?role}" ;;
  plan) ready "$stack" "${3:?role}" >&2 || exit 3; built; credentials "$stack" "$3"; plan "$stack" "$3" "${4:?out dir}" ;;
  apply) ready "$stack" "${3:?role}" >&2 || exit 3; built; credentials "$stack" "$3"; apply "$stack" "$3" "${4:?plan dir}" ;;
  drift) ready "$stack" read >&2 || exit 3; credentials "$stack" read; drift "$stack" ;;
  rekey) state_ready "$stack" || exit 3; built; passphrase; rekey "$stack" ;;
  *) die "unknown mode '$mode'" ;;
esac
