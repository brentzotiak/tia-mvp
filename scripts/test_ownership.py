#!/usr/bin/env python3
"""Tests for the lane gate: the matcher, the label rule, `shared`, and the live tree.

Run: python3 scripts/test_ownership.py [--checker PATH --config PATH]
Uses only the standard library (unittest).
"""
from __future__ import annotations

import argparse
import importlib.util
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def load_checker(path: Path):
    spec = importlib.util.spec_from_file_location("check_ownership", path)
    mod = importlib.util.module_from_spec(spec)
    assert spec and spec.loader
    spec.loader.exec_module(mod)
    return mod


HERE = Path(__file__).resolve().parent
CHECKER_PATH = HERE / "check_ownership.py"
CONFIG_PATH = HERE.parent / "docs" / "ownership.json"

chk = None  # loaded in _configure()
MAP = None  # loaded in _configure()


def _configure(argv):
    """Read --checker/--config/--root; load the checker and the lane map from them."""
    global CHECKER_PATH, CONFIG_PATH, ROOT, chk, MAP
    p = argparse.ArgumentParser()
    p.add_argument("--checker", default=str(CHECKER_PATH))
    p.add_argument("--config", default=str(CONFIG_PATH))
    p.add_argument("--root", default=str(ROOT), help="repository whose tracked files are checked")
    args, rest = p.parse_known_args(argv)
    CHECKER_PATH = Path(args.checker)
    CONFIG_PATH = Path(args.config)
    ROOT = Path(args.root)
    chk = load_checker(CHECKER_PATH)
    MAP = chk.LaneMap.load(CONFIG_PATH)
    return rest


class MatcherTests(unittest.TestCase):
    def test_star_does_not_cross_a_slash(self):
        rx = chk.glob_to_regex("*.md")
        self.assertTrue(rx.match("README.md"))
        self.assertFalse(rx.match("backend/README.md"))
        self.assertFalse(rx.match("skills/x/SKILL.md"))

    def test_double_star_crosses_directories(self):
        rx = chk.glob_to_regex("backend/**")
        self.assertTrue(rx.match("backend/kip-wasm/gospel/tia.md"))
        self.assertTrue(rx.match("backend/README.md"))
        self.assertFalse(rx.match("frontend/src/App.tsx"))

    def test_globstar_slash_matches_zero_dirs_too(self):
        rx = chk.glob_to_regex("**/*.rs")
        self.assertTrue(rx.match("lib.rs"))
        self.assertTrue(rx.match("a/b/lib.rs"))

    def test_root_patterns_pick_root_files_only(self):
        self.assertTrue(MAP.in_lane("spark", "README.md"))
        self.assertFalse(MAP.in_lane("spark", "backend/README.md"))
        self.assertTrue(MAP.in_lane("spark", "DEPLOYMENT_GUIDE.txt"))
        self.assertTrue(MAP.in_lane("spark", ".gitignore"))
        self.assertTrue(MAP.in_lane("spark", ".claude/settings.local.json"))
        self.assertFalse(MAP.in_lane("spark", "tools/wsl-test-kip.sh"))

    def test_negation_subtracts(self):
        self.assertTrue(MAP.in_lane("spark", "scripts/check_ownership.py"))
        self.assertFalse(MAP.in_lane("spark", "scripts/deploy-local.sh"))
        self.assertTrue(MAP.in_lane("cursor", "scripts/deploy-local.sh"))

    def test_deploy_scripts_belong_to_cursor(self):
        for f in [
            "deploy.sh",
            "deploy-flask-bridge.sh",
            "deploy-nginx.conf",
            "deploy-nginx-api-only.conf",
            "fix-ssl-and-kip.sh",
            "cleanup-droplet.sh",
            "scripts/deploy-local.sh",
            "scripts/deploy-mainnet.sh",
        ]:
            self.assertTrue(MAP.in_lane("cursor", f), f)
            self.assertFalse(MAP.in_lane("spark", f), f)

    def test_compiled_canister_inputs_belong_to_cursor_only(self):
        for f in [
            "backend/kip-wasm/gospel/tia.md",
            "backend/kip-wasm/gospel/zo.md",
            "skills/zo-behavior-web/SKILL.md",
            "skills/README.md",
            "tools/wsl-frontend-build.sh",
        ]:
            self.assertEqual(MAP.lanes_for(f), ["cursor"], f)


class LabelTests(unittest.TestCase):
    def test_single_labels(self):
        self.assertEqual(chk.lane_from_labels("author:cursor"), "cursor")
        self.assertEqual(chk.lane_from_labels("author:spark"), "spark")
        self.assertEqual(chk.lane_from_labels("shared"), "shared")
        self.assertEqual(chk.lane_from_labels("bug, author:spark"), "spark")

    def test_substrings_do_not_count(self):
        for labels in ["not-shared", "shared-ish", "author:cursor-old", "my-author:spark"]:
            with self.assertRaises(chk.OwnershipError, msg=labels):
                chk.lane_from_labels(labels)

    def test_missing_label_fails(self):
        with self.assertRaises(chk.OwnershipError):
            chk.lane_from_labels("")
        with self.assertRaises(chk.OwnershipError):
            chk.lane_from_labels("bug, qa")

    def test_labels_json_is_exact_not_comma_split(self):
        self.assertEqual(chk.lane_from_label_list(["bug", "author:spark"]), "spark")
        # a single label whose name contains a comma is one name, not two lanes
        with self.assertRaises(chk.OwnershipError):
            chk.lane_from_label_list(["x,author:spark"])
        with self.assertRaises(chk.OwnershipError):
            chk.lane_from_label_list([" author:cursor"])

    def test_two_lane_labels_fail(self):
        for labels in ["author:cursor,author:spark", "shared,author:cursor", "author:spark,shared"]:
            with self.assertRaises(chk.OwnershipError, msg=labels):
                chk.lane_from_labels(labels)


class SharedTests(unittest.TestCase):
    def setUp(self):
        self.head = "abc123"
        self.body = "Fixes things.\n\nShared reason: touches docs and backend together.\n"
        self.approved = [{"user": {"login": "brentzotiak"}, "state": "APPROVED", "commit_id": self.head}]

    def test_shared_with_reason_and_approval_passes(self):
        self.assertEqual(chk.check_shared(MAP, self.body, self.approved, self.head), 0)

    def test_shared_without_reason_fails(self):
        with self.assertRaises(chk.OwnershipError):
            chk.check_shared(MAP, "Fixes things.", self.approved, self.head)
        with self.assertRaises(chk.OwnershipError):
            chk.check_shared(MAP, "Shared reason:\n", self.approved, self.head)

    def test_a_comment_after_approval_does_not_erase_it(self):
        reviews = self.approved + [{"user": {"login": "brentzotiak"}, "state": "COMMENTED",
                                    "commit_id": self.head}]
        self.assertEqual(chk.check_shared(MAP, self.body, reviews, self.head), 0)

    def test_shared_without_approval_fails(self):
        with self.assertRaises(chk.OwnershipError):
            chk.check_shared(MAP, self.body, [], self.head)
        # an approval from anyone but a shared_approver does not count
        other = [{"user": {"login": "someone"}, "state": "APPROVED", "commit_id": self.head}]
        with self.assertRaises(chk.OwnershipError):
            chk.check_shared(MAP, self.body, other, self.head)
        # a stale approval on an older commit does not count
        stale = [{"user": {"login": "brentzotiak"}, "state": "APPROVED", "commit_id": "old"}]
        with self.assertRaises(chk.OwnershipError):
            chk.check_shared(MAP, self.body, stale, self.head)
        # a request for changes after an approval does not count
        changed = self.approved + [{"user": {"login": "brentzotiak"}, "state": "CHANGES_REQUESTED",
                                    "commit_id": self.head}]
        with self.assertRaises(chk.OwnershipError):
            chk.check_shared(MAP, self.body, changed, self.head)


class GateFileTests(unittest.TestCase):
    def test_gate_files_need_the_shared_lane(self):
        import io, contextlib
        for lane, want in (("spark", 1), ("cursor", 1), ("shared", 0)):
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                rc = chk.check_gate(MAP, lane, ["docs/ownership.json", "README.md"])
            self.assertEqual(rc, want, msg=lane)
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(chk.check_gate(MAP, "spark", ["README.md"]), 0)
            # a new workflow file is a gate change too
            self.assertEqual(chk.check_gate(MAP, "spark", [".github/workflows/other.yml"]), 1)
            self.assertEqual(chk.check_gate(MAP, "cursor", [".github/workflows/other.yml"]), 1)
            self.assertEqual(chk.check_gate(MAP, "shared", [".github/workflows/other.yml"]), 0)

    def test_nul_paths_are_not_stripped(self):
        import tempfile
        with tempfile.NamedTemporaryFile("wb", suffix=".nul", delete=False) as f:
            f.write(b" tools/backdoor.sh\0README.md \0")
            path = f.name
        try:
            got = chk._read_files(path, True, ROOT)
        finally:
            Path(path).unlink()
        self.assertEqual(got, [" tools/backdoor.sh", "README.md "])


class CheckTests(unittest.TestCase):
    def test_no_files_is_ok(self):
        self.assertEqual(chk.check_files(MAP, "cursor", []), 0)

    def test_file_outside_lane_fails(self):
        self.assertEqual(chk.check_files(MAP, "cursor", ["frontend/src/App.tsx"]), 0)
        self.assertEqual(chk.check_files(MAP, "cursor", ["docs/OWNERSHIP.md"]), 1)
        self.assertEqual(chk.check_files(MAP, "spark", ["frontend/src/App.tsx"]), 1)
        self.assertEqual(chk.check_files(MAP, "spark", ["Makefile"]), 1)

    def test_shared_skips_path_check(self):
        self.assertEqual(chk.check_files(MAP, "shared", ["docs/OWNERSHIP.md", "frontend/src/App.tsx"]), 0)


class TreeTests(unittest.TestCase):
    def test_every_tracked_file_is_in_exactly_one_lane(self):
        files = chk.tracked_files(ROOT)
        self.assertGreater(len(files), 0)
        bad = {f: MAP.lanes_for(f) for f in files if len(MAP.lanes_for(f)) != 1}
        self.assertEqual(bad, {}, f"files not in exactly one lane: {bad}")


if __name__ == "__main__":
    unittest.main(argv=[sys.argv[0]] + _configure(None))
else:
    _configure([])  # imported (e.g. by pytest): use the repo's own defaults
