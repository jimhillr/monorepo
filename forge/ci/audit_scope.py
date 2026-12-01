#!/usr/bin/env python3
"""Scope the repo audit to the projects an MR changes (Jim, 2026-11-29).

Jim: "Why are errors in starcraft and forge blocking changes in cookbook. We
really should only be running CI against projects that have changes."

`mise run //:audit` checks the whole repo. This reads its log and fails only
on `error[...]` lines that belong to the MR:

- an error naming a path in a project the MR changes counts;
- every error counts when the MR changes the guards themselves (root files,
  dot folders, standards/ or chores/), because then the whole repo is in
  scope;
- an error that names no project (a repo-wide rule) counts only then too.

Errors in other projects are printed as "not from this MR" and stay with
their owners. If the audit failed but no error line can be read, it fails
closed.

Usage: audit_scope.py <audit exit code> <audit log> <changed files list>
"""

import re
import sys

GUARDS = ("standards", "chores")
ERROR = re.compile(r"^error\[([A-Z]+-\d+)\]\s+(.*)$")


def project_of(path):
    return path.split("/", 1)[0] if "/" in path else None


def touches_guards(changed):
    for f in changed:
        top = project_of(f)
        if top is None or top.startswith(".") or top in GUARDS:
            return True
    return False


def error_project(rest):
    """The project an error line is about, or None for a repo-wide error."""
    token = rest.split()[0].rstrip(":,") if rest.split() else ""
    return project_of(token) if "/" in token else None


def decide(rc, log_lines, changed):
    """Returns (exit code, lines to print)."""
    if rc == 0:
        return 0, ["audit-scope: audit passed"]
    errors = [(m.group(1), m.group(2)) for m in map(ERROR.match, log_lines) if m]
    if not errors:
        return 1, ["audit-scope: the audit failed without any error[...] line, failing closed"]
    projects = {p for p in map(project_of, changed) if p}
    every = touches_guards(changed)
    mine, others = [], []
    for code, rest in errors:
        proj = error_project(rest)
        (mine if every or (proj is not None and proj in projects) else others).append(f"error[{code}] {rest}")
    out = [f"audit-scope: changed projects: {', '.join(sorted(projects)) or 'none'}"
           + ("; guards changed, so every error counts" if every else "")]
    if others:
        out.append(f"audit-scope: {len(others)} error(s) not from this MR (their projects' owners fix them):")
        out += ["  " + e for e in others]
    if mine:
        out.append(f"audit-scope: {len(mine)} error(s) in this MR's scope:")
        out += ["  " + e for e in mine]
        return 1, out
    out.append("audit-scope: no errors in this MR's scope")
    return 0, out


def main():
    rc = int(sys.argv[1])
    with open(sys.argv[2], encoding="utf-8", errors="replace") as f:
        log = [l.rstrip("\n") for l in f]
    with open(sys.argv[3], encoding="utf-8") as f:
        changed = [l.strip() for l in f if l.strip()]
    code, lines = decide(rc, log, changed)
    print("\n".join(lines))
    sys.exit(code)


if __name__ == "__main__":
    main()
