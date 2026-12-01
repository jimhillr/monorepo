#!/usr/bin/env python3
"""jimhillr-gate for GitLab merge requests (forge decision 0004).

The frozen bootstrap in jim.hill.r/forge-ci (forge/ci/gitlab/bootstrap.yml)
downloads this file and standards/reviewers.toml (decision 0019's matrix)
from one commit of main and runs them. It never runs the copy in the change being checked, so a merge
request can't weaken the gate that checks it.

The gate passes only when:

1. an open merge request into main has CI_COMMIT_SHA as its head,
2. the cells it touches come from reviewers.toml: (domain, project) for
   every file the head version touches (old and new paths, so renames and
   deletions count): the `change` domain always, plus each domain whose paths
   match, plus `docs` when every file is docs, and
3. every cell has someone who holds that domain's role over a scope that
   contains the project, and who approved after that head commit reached the
   merge request with no Unapprove since, or who opened it. A rebase that
   leaves the change itself the same (same patch id) keeps the approval. Machine accounts
   never count.

Anything else, including an API error or a diff too big to list, fails
closed, and "Pipelines must succeed" blocks the merge.

Standard library only, so the job needs nothing but python3.
"""

import json
import os
import re
import sys
import tomllib
import urllib.parse
import urllib.request
from datetime import datetime

HOST = "gitlab"
MAX_NOTE_PAGES = 20


class GateError(Exception):
    pass


# Globs on the whole path, the same rules as forge/gate's `glob`: `*` stays
# inside one folder, `**` crosses folders, and a pattern with no `/` matches
# that file name in any folder.
def glob(pattern, path):
    if "/" not in pattern:
        return _seg(pattern, path.rsplit("/", 1)[-1])
    return _parts(pattern.split("/"), path.split("/"))


def _parts(pat, segs):
    if not pat:
        return not segs
    if pat[0] == "**":
        return any(_parts(pat[1:], segs[i:]) for i in range(len(segs) + 1))
    return bool(segs) and _seg(pat[0], segs[0]) and _parts(pat[1:], segs[1:])


def _seg(p, s):
    rx = "".join("[^/]*" if c == "*" else re.escape(c) for c in p)
    return re.fullmatch(rx, s) is not None


DOCS = ("**/*.md", "**/docs/**")


def project_of(path):
    return path.split("/", 1)[0] if "/" in path else None  # None: a root file


def plane_of(policy, project):
    for name, plane in policy["planes"].items():
        if project is None or project.startswith("."):
            if plane.get("root"):
                return name
        elif project in plane["projects"]:
            return name
    raise GateError(f"{project or 'root'} is in no plane in standards/reviewers.toml")


def cells(policy, paths):
    """Every (domain, project) the change touches. Project None is the root."""
    out = set()
    for path in paths:
        proj = project_of(path)
        plane_of(policy, proj)  # fails closed on an unlisted folder
        out.add(("change", proj))
        for domain, d in policy.get("domains", {}).items():
            if any(glob(p, path) for p in d["paths"]):
                out.add((domain, proj))
    if paths and all(any(glob(p, path) for p in DOCS) for path in paths):
        out |= {("docs", project_of(p)) for p in paths}
    return out


def in_scope(policy, scope, project):
    if scope == "repo":
        return True
    kind, _, name = scope.partition(":")
    if kind == "plane":
        return plane_of(policy, project) == name
    if kind == "project":
        return project == name
    raise GateError(f"unknown scope {scope!r} in standards/reviewers.toml")


def is_machine(policy, login):
    for n in policy.get("never", []):
        if login == n or (n.endswith("*") and login.startswith(n[:-1])):
            return True
    return False


def holders(policy, domain, project, owner, collaborators):
    """Logins on this host that may satisfy one cell."""
    out = set() if owner is None else {owner}
    for g in policy.get("grants", []):
        if g["role"] != f"{domain}-reviewer" or not in_scope(policy, g["scope"], project):
            continue
        for m in g["members"]:
            if m == "collaborators":
                out |= set(collaborators)
            else:
                login = policy.get("people", {}).get(m, {}).get(HOST)
                if login:
                    out.add(login)
    return {x for x in out if not is_machine(policy, x)}


def describe(cell):
    domain, project = cell
    return f"{domain}-reviewer for {project or 'root files'}"


def secs(ts):
    return datetime.fromisoformat(ts.replace("Z", "+00:00")).timestamp()


def touched_paths(version):
    diffs = version.get("diffs") or []
    size = str(version.get("real_size") or len(diffs))
    if size.endswith("+") or int(size) != len(diffs):
        raise GateError(f"the diff lists {len(diffs)} of {size} files, so its paths can't all be checked")
    paths = set()
    for d in diffs:
        paths.add(d["old_path"])
        paths.add(d["new_path"])
    return paths


def last_approval(notes, login):
    """The time of `login`'s latest Approve, or None if an Unapprove followed it."""
    mine = [
        n for n in notes
        if n.get("system") and n["author"]["username"] == login
        and n["body"] in ("approved this merge request", "unapproved this merge request")
    ]
    if not mine:
        return None
    last = max(mine, key=lambda n: secs(n["created_at"]))
    return secs(last["created_at"]) if last["body"] == "approved this merge request" else None


def content_since(versions, sha):
    """When the MR first showed the head's exact change.

    A rebase that only moves the change onto a newer main keeps GitLab's
    patch_id_sha (git patch-id of the whole diff), so an approval of the same
    change still counts and Jim doesn't approve again after every rebase. Walk
    back from the newest version showing `sha` while the patch id stays the
    same; any other change, even one later undone, starts the clock again.
    """
    vs = sorted(versions, key=lambda v: secs(v["created_at"]), reverse=True)
    idx = next((i for i, v in enumerate(vs) if v["head_commit_sha"] == sha), None)
    if idx is None:
        return None
    pid = vs[idx].get("patch_id_sha")
    since = secs(vs[idx]["created_at"])
    for v in vs[idx + 1:]:
        if not pid or v.get("patch_id_sha") != pid:
            break
        since = secs(v["created_at"])
    return since


def decide(policy, sha, mrs, versions, version, notes, owner=None, collaborators=()):
    """Returns the pass message, or raises GateError. Pure, for the tests."""
    open_mrs = [m for m in mrs if m["state"] == "opened" and m["target_branch"] == "main" and m["sha"] == sha]
    if not open_mrs:
        raise GateError(f"no open merge request into main has {sha} as its head")
    mr = open_mrs[0]
    iid = mr["iid"]
    head_at = content_since(versions, sha)
    if head_at is None:
        raise GateError(f"!{iid} never showed {sha} as its head")
    approved = {n["author"]["username"] for n in notes if n.get("system")} 
    approved = {who for who in approved if (at := last_approval(notes, who)) is not None and at > head_at}
    author = (mr.get("author") or {}).get("username")
    if author:
        approved.add(author)  # a human who opened it counts; machines are filtered by holders()
    touched = cells(policy, touched_paths(version))
    missing, by = [], {}
    for cell in sorted(touched, key=lambda c: (c[0], c[1] or "")):
        ok = holders(policy, *cell, owner, collaborators) & approved
        if ok:
            by.setdefault(", ".join(sorted(ok)), []).append(describe(cell))
        else:
            missing.append(describe(cell))
    if missing:
        raise GateError(
            f"!{iid} still needs an approval after its head commit {sha} for: {'; '.join(missing)}. "
            "Tap Approve, then Run or Retry this job"
        )
    return f"!{iid} approved after its head commit: " + "; ".join(f"{who} ({', '.join(c)})" for who, c in by.items())


def main():
    reviewers_path = sys.argv[1] if len(sys.argv) > 1 else "standards/reviewers.toml"
    token = os.environ.get("GATE_READ_TOKEN")
    if not token:
        raise GateError("GATE_READ_TOKEN is not set")
    api = f"{os.environ['CI_API_V4_URL']}/projects/{os.environ['CI_PROJECT_ID']}"
    sha = os.environ["CI_COMMIT_SHA"]

    def get(path):
        req = urllib.request.Request(f"{api}/{path}", headers={"PRIVATE-TOKEN": token})
        try:
            with urllib.request.urlopen(req, timeout=20) as r:
                return json.load(r)
        except Exception as e:  # noqa: BLE001, any failure fails closed
            raise GateError(f"could not read {path.split('?')[0]}: {e}") from e

    with open(reviewers_path, "rb") as f:
        reviewers = tomllib.load(f)
    mrs = get(f"repository/commits/{sha}/merge_requests")
    open_mrs = [m for m in mrs if m["state"] == "opened" and m["target_branch"] == "main" and m["sha"] == sha]
    if not open_mrs:
        raise GateError(f"no open merge request into main has {sha} as its head")
    iid = open_mrs[0]["iid"]
    versions = get(f"merge_requests/{iid}/versions")
    mine = [v for v in versions if v["head_commit_sha"] == sha]
    if not mine:
        raise GateError(f"!{iid} never showed {sha} as its head")
    newest = max(mine, key=lambda v: secs(v["created_at"]))
    version = get(f"merge_requests/{iid}/versions/{newest['id']}")
    notes = []
    for page in range(1, MAX_NOTE_PAGES + 1):
        batch = get(f"merge_requests/{iid}/notes?per_page=100&page={page}&sort=asc&order_by=created_at")
        notes.extend(batch)
        if len(batch) < 100:
            break
    else:
        raise GateError(f"!{iid} has more than {MAX_NOTE_PAGES * 100} notes")
    owner = os.environ.get("CI_PROJECT_ROOT_NAMESPACE")  # a user namespace is its owner's login
    members = get("members/all?per_page=100")
    collaborators = [m["username"] for m in members if m.get("access_level", 0) >= 30 and m.get("state") == "active"]
    print("jimhillr-gate: " + decide(reviewers, sha, mrs, versions, version, notes, owner, collaborators))


if __name__ == "__main__":
    try:
        main()
    except GateError as e:
        print(f"jimhillr-gate: {e}, failing closed")
        sys.exit(1)
    except Exception as e:  # noqa: BLE001
        print(f"jimhillr-gate: unexpected {type(e).__name__}: {e}, failing closed")
        sys.exit(1)
