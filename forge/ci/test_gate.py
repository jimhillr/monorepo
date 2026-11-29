"""Tests for forge/ci/gate.py. Run: python3 -m unittest discover -s forge/ci"""

import copy
import pathlib
import tomllib
import unittest

import gate

ROOT = pathlib.Path(__file__).parent.parent.parent
POLICY = tomllib.loads((ROOT / "standards" / "reviewers.toml").read_text())
SHA = "abc123"
AT = "2026-11-28T11:00:00Z"


def mr(author="project_1_bot_x"):
    return [{"iid": 7, "state": "opened", "target_branch": "main", "sha": SHA, "author": {"username": author}}]


def versions():
    return [{"id": 1, "head_commit_sha": SHA, "created_at": "2026-11-28T10:00:00.000Z"}]


def version(*paths):
    return {"real_size": str(len(paths)), "diffs": [{"old_path": p, "new_path": p} for p in paths]}


def note(who, body="approved", at=AT):
    return {"system": True, "author": {"username": who}, "body": body + " this merge request", "created_at": at}


def run(paths, notes, author="project_1_bot_x", owner=None, collaborators=("pat",), policy=POLICY):
    return gate.decide(policy, SHA, mr(author), versions(), version(*paths), notes, owner, collaborators)


class Globs(unittest.TestCase):
    def test_same_rules_as_the_gate_worker(self):
        self.assertTrue(gate.glob("infra/**", "infra/a/b.tf"))
        self.assertFalse(gate.glob("infra/**", "infrastructure/x"))
        self.assertTrue(gate.glob("**/threat.toml", "threat.toml"))
        self.assertTrue(gate.glob("**/threat.toml", "cookbook/docs/threat.toml"))
        self.assertTrue(gate.glob("AGENTS.md", "cookbook/AGENTS.md"))
        self.assertTrue(gate.glob(".gitleaks*", ".gitleaks.toml"))
        self.assertFalse(gate.glob("forge/*", "forge/ci/gate.py"))


class Policy(unittest.TestCase):
    def test_every_top_level_folder_is_in_one_plane(self):
        folders = [p.name for p in ROOT.iterdir() if p.is_dir() and not p.name.startswith(".")]
        for f in folders:
            planes = [n for n, pl in POLICY["planes"].items() if f in pl["projects"]]
            self.assertEqual(len(planes), 1, f"{f} is in {planes}")

    def test_jim_holds_every_cell(self):
        for domain in ["change", "docs", *POLICY["domains"]]:
            for project in [None, "forge", "auth_sdk", "cookbook"]:
                self.assertIn("jim.hill.r", gate.holders(POLICY, domain, project, None, []), (domain, project))

    def test_machines_never_hold_a_role(self):
        self.assertEqual(gate.holders(POLICY, "change", "cookbook", "project_1_bot_x", ["jimhillr-agt"]), {"jim.hill.r"})


class Cells(unittest.TestCase):
    def test_product_code(self):
        self.assertEqual(gate.cells(POLICY, {"cookbook/src/a.rs"}), {("change", "cookbook")})

    def test_ci_change_is_a_dev_plane_change(self):
        self.assertEqual(gate.cells(POLICY, {"forge/ci/gitlab/checks.yml"}), {("change", "forge")})

    def test_domains_by_path(self):
        c = gate.cells(POLICY, {"cookbook/docs/cost.toml", "cookbook/docs/requirements.md", "infra/src/x.rs"})
        self.assertIn(("cost", "cookbook"), c)
        self.assertIn(("requirements", "cookbook"), c)
        self.assertIn(("credential", "infra"), c)

    def test_docs_only(self):
        self.assertIn(("docs", "cookbook"), gate.cells(POLICY, {"cookbook/docs/plans/x.md"}))
        self.assertNotIn(("docs", "cookbook"), gate.cells(POLICY, {"cookbook/docs/plans/x.md", "cookbook/a.rs"}))

    def test_policy_change_needs_minting(self):
        self.assertIn(("minting", "standards"), gate.cells(POLICY, {"standards/reviewers.toml"}))

    def test_unknown_folder_fails_closed(self):
        with self.assertRaises(gate.GateError):
            gate.cells(POLICY, {"newthing/a.rs"})


class Decide(unittest.TestCase):
    def test_jim_approval_covers_every_cell(self):
        msg = run(["forge/ci/gate.py", "cookbook/docs/cost.toml", "standards/reviewers.toml"], [note("jim.hill.r")])
        self.assertIn("jim.hill.r", msg)

    def test_approval_before_head_fails(self):
        with self.assertRaises(gate.GateError):
            run(["cookbook/a.rs"], [note("jim.hill.r", at="2026-11-28T09:00:00Z")])

    def test_unapprove_cancels(self):
        with self.assertRaises(gate.GateError):
            run(["cookbook/a.rs"], [note("jim.hill.r"), note("jim.hill.r", "unapproved", "2026-11-28T12:00:00Z")])

    def test_collaborator_approves_product_change(self):
        self.assertIn("pat", run(["cookbook/a.rs"], [note("pat")]))

    def test_collaborator_cannot_approve_a_ci_change(self):
        with self.assertRaises(gate.GateError) as e:
            run(["cookbook/a.rs", "forge/ci/gitlab/checks.yml"], [note("pat")])
        self.assertIn("change-reviewer for forge", str(e.exception))
        self.assertNotIn("for cookbook", str(e.exception))

    def test_collaborator_cannot_approve_product_cost(self):
        with self.assertRaises(gate.GateError) as e:
            run(["cookbook/docs/cost.toml"], [note("pat")])
        self.assertIn("cost-reviewer for cookbook", str(e.exception))

    def test_project_scoped_grant(self):
        p = copy.deepcopy(POLICY)
        p["people"]["sam"] = {"gitlab": "sam"}
        p["grants"].append({"role": "change-reviewer", "members": ["sam"], "scope": "project:forge"})
        self.assertIn("sam", run(["forge/ci/gate.py"], [note("sam")], policy=p))
        with self.assertRaises(gate.GateError):
            run(["deploy/a.rs"], [note("sam")], policy=p)

    def test_owner_holds_every_role_even_if_the_file_forgets(self):
        p = copy.deepcopy(POLICY)
        p["grants"] = []
        self.assertIn("jim.hill.r", run(["infra/a.tf"], [note("jim.hill.r")], owner="jim.hill.r", policy=p))

    def test_human_author_counts(self):
        self.assertIn("jim.hill.r", run(["forge/ci/gate.py"], [], author="jim.hill.r"))

    def test_machine_approval_or_authorship_never_counts(self):
        with self.assertRaises(gate.GateError):
            run(["cookbook/a.rs"], [note("project_1_bot_x"), note("jimhillr-agt")],
                collaborators=("project_1_bot_x", "jimhillr-agt"))

    def test_a_rename_out_of_a_protected_path_still_counts(self):
        v = {"real_size": "1", "diffs": [{"old_path": "forge/ci/gate.py", "new_path": "cookbook/gate.py"}]}
        with self.assertRaises(gate.GateError):
            gate.decide(POLICY, SHA, mr(), versions(), v, [note("pat")], None, ["pat"])

    def test_a_truncated_diff_fails_closed(self):
        v = {"real_size": "1000+", "diffs": [{"old_path": "a", "new_path": "a"}]}
        with self.assertRaises(gate.GateError):
            gate.decide(POLICY, SHA, mr(), versions(), v, [note("jim.hill.r")])

    def test_rebase_with_the_same_change_keeps_the_approval(self):
        vs = [
            {"id": 1, "head_commit_sha": "old", "patch_id_sha": "p1", "created_at": "2026-11-28T10:00:00Z"},
            {"id": 2, "head_commit_sha": SHA, "patch_id_sha": "p1", "created_at": "2026-11-28T12:00:00Z"},
        ]
        msg = gate.decide(POLICY, SHA, mr(), vs, version("cookbook/a.rs"), [note("jim.hill.r")])
        self.assertIn("jim.hill.r", msg)

    def test_a_different_change_needs_a_new_approval(self):
        vs = [
            {"id": 1, "head_commit_sha": "old", "patch_id_sha": "p1", "created_at": "2026-11-28T10:00:00Z"},
            {"id": 2, "head_commit_sha": SHA, "patch_id_sha": "p2", "created_at": "2026-11-28T12:00:00Z"},
        ]
        with self.assertRaises(gate.GateError):
            gate.decide(POLICY, SHA, mr(), vs, version("cookbook/a.rs"), [note("jim.hill.r")])

    def test_a_change_undone_still_restarts_the_clock(self):
        vs = [
            {"id": 1, "head_commit_sha": "a", "patch_id_sha": "p1", "created_at": "2026-11-28T10:00:00Z"},
            {"id": 2, "head_commit_sha": "b", "patch_id_sha": "p2", "created_at": "2026-11-28T10:30:00Z"},
            {"id": 3, "head_commit_sha": SHA, "patch_id_sha": "p1", "created_at": "2026-11-28T12:00:00Z"},
        ]
        with self.assertRaises(gate.GateError):
            gate.decide(POLICY, SHA, mr(), vs, version("cookbook/a.rs"), [note("jim.hill.r")])

    def test_no_open_mr_fails(self):
        with self.assertRaises(gate.GateError):
            gate.decide(POLICY, SHA, [], versions(), version("a"), [])


if __name__ == "__main__":
    unittest.main()
