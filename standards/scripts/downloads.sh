#!/usr/bin/env bash
# Downloadable builds of the games, published each week by
# .github/workflows/nightly-downloads.yml to the R2 bucket served at
# https://artifacts.jimhillr.com (standards decision 0047), with a GitHub
# Release as an optional mirror. A project opts in by setting RELEASE_TAG in
# its mise.toml [env] (see "Game builds" in standards/docs/mise.md).
#
#   downloads.sh list
#       JSON array of the projects that publish downloads, each
#       {"project", "slug", "tag", "deploy_url"}. Also `mise run //:downloads`.
#
#   downloads.sh publish TAG DIR [PROJECT]
#       Upload every file in DIR to R2_BUCKET as TAG/<file>, then
#       TAG/manifest.json ({project, tag, commit, updated_at, files, builds};
#       see merge_manifest). DIR may hold only some platforms: the files of
#       the others stay listed with the commit and date they were built. File
#       names stay the same every week, so this link always serves the
#       newest build, whichever forge is up and whether or not the
#       repository is public:
#         https://artifacts.jimhillr.com/TAG/<file>
#       Needs R2_BUCKET, CLOUDFLARE_API_TOKEN (Workers R2 Storage Write),
#       CLOUDFLARE_ACCOUNT_ID, GITHUB_SHA and wrangler (or npx).
#       Then, unless DOWNLOADS_GITHUB_MIRROR=0 or GH_TOKEN is unset, mirror
#       the files to the prerelease TAG on GITHUB_REPOSITORY, best effort:
#       a failed mirror warns and never fails the publish. The mirror needs
#       gh, GH_TOKEN (contents: write) and git history (the tag skips
#       commits that change workflows, which the workflow token may not tag).
#
#   downloads.sh tag-target SHA
#       The commit the mirror's tag goes on for SHA (see tag_target).
set -euo pipefail

die() { echo "downloads: $*" >&2; exit 1; }

# Where the bucket is served (infra/src/stacks/zones.rs, `artifacts`).
ARTIFACTS_URL=${ARTIFACTS_URL:-https://artifacts.jimhillr.com}
# When R2 deletes a file (BUCKET_RETENTION_DAYS in infra/src/stacks/zones.rs).
RETENTION_DAYS=30

root=$(git rev-parse --show-toplevel)

list() {
  cd "$root"
  PROJECTS=$(bash standards/scripts/affected.sh --all) python3 - <<'EOF'
import json, os, tomllib
out = []
for p in json.loads(os.environ["PROJECTS"]):
    with open(os.path.join(p, "mise.toml"), "rb") as f:
        env = tomllib.load(f).get("env", {})
    tag = env.get("RELEASE_TAG")
    if tag:
        out.append({
            "project": p,
            "slug": p.replace("/", "-"),
            "tag": tag,
            "deploy_url": env.get("DEPLOY_URL", ""),
        })
print(json.dumps(out))
EOF
}

# The newest commit at or before $1 (within 200) that doesn't change
# .github/workflows; $1 itself when none is found. Needs the history fetched.
tag_target() {
  local c
  for c in $(git rev-list --max-count=200 "$1" 2>/dev/null); do
    if ! git diff-tree --no-commit-id --name-only -r --root "$c" | grep -q '^\.github/workflows/'; then
      echo "$c"
      return
    fi
  done
  echo "$1"
}

publish() {
  local tag=${1:?usage: downloads.sh publish TAG DIR [PROJECT]}
  local dir=${2:?usage: downloads.sh publish TAG DIR [PROJECT]}
  local project=${3:-$tag}
  : "${GITHUB_SHA:?GITHUB_SHA is not set}"
  : "${R2_BUCKET:?R2_BUCKET is not set}"
  : "${CLOUDFLARE_API_TOKEN:?CLOUDFLARE_API_TOKEN is not set}"
  : "${CLOUDFLARE_ACCOUNT_ID:?CLOUDFLARE_ACCOUNT_ID is not set}"
  local files=()
  local f
  for f in "$dir"/*; do
    [ -f "$f" ] && files+=("$f")
  done
  [ "${#files[@]}" -gt 0 ] || die "no files in $dir to publish"

  manifest=$(mktemp)
  trap 'rm -f "$manifest"' EXIT
  publish_r2 "$tag" "$project" "$manifest" "${files[@]}"

  if [ "${DOWNLOADS_GITHUB_MIRROR:-1}" = 0 ] || [ -z "${GH_TOKEN:-}" ]; then
    echo "downloads: no GitHub Release mirror for $tag"
  elif ! mirror_github "$tag" "$project" "$manifest" "${files[@]}"; then
    echo "::warning::could not mirror $tag to a GitHub Release; the R2 downloads are published"
  fi

  {
    echo "### Published $project downloads"
    echo
    for f in "${files[@]}"; do
      echo "- $ARTIFACTS_URL/$tag/$(basename "$f")"
    done
  } >>"${GITHUB_STEP_SUMMARY:-/dev/null}"
  echo "downloads: published ${#files[@]} file(s) to $ARTIFACTS_URL/$tag"
}

# The manifest on R2 now, or {} when TAG has none yet. Any other failure stops
# the publish: taking it for "none yet" would drop the other platform's file.
read_manifest() {
  local key=$1 old log
  shift
  old=$(mktemp)
  if log=$("$@" r2 object get "$key" --file "$old" --remote 2>&1); then
    jq -ce 'objects' "$old" || die "$key is not a JSON object"
  elif grep -q 'The specified key does not exist' <<<"$log"; then
    echo '{}'
  else
    die "could not read $key: $log"
  fi
  rm -f "$old"
}

# The manifest on stdin with FILE... added as built now from GITHUB_SHA.
# `builds` gives each file its own commit and date, so a file this run didn't
# build keeps the ones it had, until R2 has deleted it. The top `commit` and
# `updated_at` are the oldest build's: a platform that stops publishing turns
# the freshness check red though the others go on.
merge_manifest() {
  local project=$1 tag=$2
  shift 2
  jq --arg project "$project" --arg tag "$tag" --arg commit "$GITHUB_SHA" \
    --argjson days "$RETENTION_DAYS" '
      (now | todate) as $now
      | ((.builds // {})
          | with_entries(select(now - (.value.updated_at | fromdate) < $days * 86400)))
        + ([$ARGS.positional[] | {(.): {commit: $commit, updated_at: $now}}] | add)
      | . as $builds
      | (to_entries | min_by(.value.updated_at).value) as $oldest
      | {project: $project, tag: $tag, commit: $oldest.commit,
         updated_at: $oldest.updated_at, files: ($builds | keys), builds: $builds}
    ' --args "$@"
}

# Upload the files and their manifest to R2_BUCKET/TAG, and leave the manifest
# in the file MANIFEST. The edge caches each for 5 minutes (the manifest for
# 1), so a new build shows within minutes though the names never change. The
# manifest goes last: it says the build is whole.
publish_r2() {
  local tag=$1 project=$2 manifest=$3
  shift 3
  local wrangler=(npx --yes wrangler@4)
  if command -v wrangler >/dev/null 2>&1; then
    wrangler=(wrangler)
  fi
  # infra makes the bucket and its 30-day retention (`Target::Bucket` in
  # infra/src/stacks/zones.rs), so this only reads and writes objects: the
  # deploy token needs Workers R2 Storage Write, not the right to list buckets.
  local old f
  old=$(read_manifest "$R2_BUCKET/$tag/manifest.json" "${wrangler[@]}")
  for f in "$@"; do
    "${wrangler[@]}" r2 object put "$R2_BUCKET/$tag/$(basename "$f")" --file "$f" \
      --cache-control "public, max-age=300" --remote
  done
  merge_manifest "$project" "$tag" "${@##*/}" <<<"$old" >"$manifest"
  "${wrangler[@]}" r2 object put "$R2_BUCKET/$tag/manifest.json" --file "$manifest" \
    --content-type "application/json" --cache-control "public, max-age=60" --remote
  echo "downloads: uploaded $# file(s) and manifest.json to R2 bucket $R2_BUCKET/$tag"
}

# Create or update the prerelease TAG so it points at GITHUB_SHA and holds the
# files, replacing assets of the same name. Its notes link the R2 copies and
# name the commit of each, from the file MANIFEST.
mirror_github() {
  local tag=$1 project=$2 manifest=$3
  shift 3
  [ -n "${GITHUB_REPOSITORY:-}" ] || { echo "downloads: GITHUB_REPOSITORY is not set" >&2; return 1; }
  local notes="Nightly playtest builds of \`$project\`. Not signed for public release; see $project/README.md, \"Playtesting\". This release mirrors $ARTIFACTS_URL/$tag."
  notes+=$'\n\n'
  notes+=$(jq -r --arg url "$ARTIFACTS_URL/$tag" '.builds | to_entries[]
    | "- [\(.key)](\($url)/\(.key)) from commit \(.value.commit) (\(.value.updated_at[:10]))"' "$manifest") || return 1
  notes+=$'\n'
  if [ -n "${DEPLOY_URL:-}" ]; then
    notes+="- Play in the browser: $DEPLOY_URL"$'\n'
  fi

  # GitHub refuses (403) to let the workflow token create or move a tag onto
  # a commit that changes .github/workflows, so tag the newest commit at or
  # before GITHUB_SHA that doesn't. The notes name the commit actually built.
  local target
  target=$(tag_target "$GITHUB_SHA")
  [ "$target" = "$GITHUB_SHA" ] ||
    echo "downloads: $GITHUB_SHA changes workflows, so the tag goes on $target"

  if gh release view "$tag" --repo "$GITHUB_REPOSITORY" >/dev/null 2>&1; then
    # Move the tag (best effort), then replace the assets.
    gh api -X PATCH "repos/$GITHUB_REPOSITORY/git/refs/tags/$tag" \
      -f sha="$target" -F force=true >/dev/null ||
      echo "::warning::could not move tag $tag to $target; uploading the new builds anyway"
    gh release edit "$tag" --repo "$GITHUB_REPOSITORY" \
      --title "$project (nightly)" --notes "$notes" --prerelease --latest=false &&
      gh release upload "$tag" --repo "$GITHUB_REPOSITORY" --clobber "$@"
  else
    gh release create "$tag" --repo "$GITHUB_REPOSITORY" --target "$target" \
      --title "$project (nightly)" --notes "$notes" --prerelease --latest=false "$@"
  fi
}

case "${1:-}" in
  list) list ;;
  tag-target) tag_target "${2:?usage: downloads.sh tag-target SHA}" ;;
  publish) shift; publish "$@" ;;
  *) die "usage: downloads.sh list | publish TAG DIR [PROJECT]" ;;
esac
