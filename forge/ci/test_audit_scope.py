"""Tests for forge/ci/audit_scope.py. Run: python3 -m unittest discover -s forge/ci"""

import unittest

from audit_scope import decide

LOG = [
    "issues: 2 error(s)",
    "error[ISS-002] starcraft/issues/x.md: must start with front matter",
    "error[ISS-002] cookbook/docs/issues/y.md: 'priority' must be priority or backlog",
    "error[STD-004] [monorepo].config_roots in mise.toml does not match the project list",
    "audit: 3 error(s)",
]


class Scope(unittest.TestCase):
    def test_other_projects_errors_do_not_block(self):
        code, out = decide(1, LOG, ["forge/ci/gate.py"])
        self.assertEqual(code, 0, out)

    def test_own_project_error_blocks(self):
        code, out = decide(1, LOG, ["cookbook/src/a.rs"])
        self.assertEqual(code, 1)
        self.assertTrue(any("cookbook/docs/issues/y.md" in l for l in out))
        self.assertFalse(any(l.startswith("  error") and "starcraft" in l for l in out[out.index(next(l for l in out if "in this MR's scope" in l)):]))

    def test_guard_change_counts_everything(self):
        for f in ["mise.toml", "standards/scripts/audit.sh", "chores/src/main.rs", ".github/x.yml"]:
            self.assertEqual(decide(1, LOG, [f])[0], 1, f)

    def test_repo_wide_error_only_with_guards(self):
        log = ["error[STD-004] [monorepo].config_roots in mise.toml does not match"]
        self.assertEqual(decide(1, log, ["cookbook/a.rs"])[0], 0)
        self.assertEqual(decide(1, log, ["mise.toml"])[0], 1)

    def test_unreadable_failure_fails_closed(self):
        self.assertEqual(decide(1, ["panic: something"], ["cookbook/a.rs"])[0], 1)

    def test_pass_passes(self):
        self.assertEqual(decide(0, [], ["cookbook/a.rs"])[0], 0)


if __name__ == "__main__":
    unittest.main()
