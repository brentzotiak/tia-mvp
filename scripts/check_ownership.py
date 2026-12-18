#!/usr/bin/env python3
"""Enforce the lane map in docs/ownership.json on every PR.

Subcommands
  lane   --labels "a,b"                    print the lane the PR labels declare
  check  --lane X --files-from - [--nul]   fail if a changed file is outside lane X
  shared --reviews FILE --head SHA --body TEXT
                                           allow the `shared` label only with a
                                           reason line and the TPM's approval
  tree   [--root DIR]                      fail unless every tracked file is in
                                           exactly one lane

Matching rules
  * `*` and `?` stop at `/`; only `**` crosses directories. So a pattern without
    a `/` (e.g. `*.md`) matches root files only, and `docs/**` matches everything
    under docs/ at any depth.
  * A pattern beginning with `!` subtracts from the lane (order matters: patterns
    are read left to right).
  * Every tracked file must match exactly one lane: no gaps, no overlaps.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_CONFIG = ROOT / "docs" / "ownership.json"

# A PR declares exactly one lane with one of these labels.
LANE_LABELS = {
    "author:cursor": "cursor",
    "author:spark": "spark",
    "shared": "shared",
}
SHARED_REASON_PREFIX = "shared reason:"


class OwnershipError(Exception):
    pass


# --------------------------------------------------------------------------- #
# glob matching
# --------------------------------------------------------------------------- #

def glob_to_regex(pattern: str) -> re.Pattern[str]:
    """Translate a lane glob to a regex with `**` crossing `/` and `*`, `?` not."""
    out = ["^"]
    i, n = 0, len(pattern)
    while i < n:
        c = pattern[i]
        if c == "*":
            if pattern.startswith("**/", i):
                out.append("(?:.*/)?")
                i += 3
            elif pattern.startswith("**", i):
                out.append(".*")
                i += 2
            else:
                out.append("[^/]*")
                i += 1
        elif c == "?":
            out.append("[^/]")
            i += 1
        elif c == "[":
            j = pattern.find("]", i + 1)
            if j == -1:
                out.append(re.escape(c))
                i += 1
            else:
                body = pattern[i + 1 : j]
                if body.startswith("!"):
                    body = "^" + body[1:]
                out.append("[" + body + "]")
                i = j + 1
        else:
            out.append(re.escape(c))
            i += 1
    out.append("$")
    return re.compile("".join(out))


class LaneMap:
    def __init__(self, lanes: dict[str, dict], shared_approvers: list[str]):
        self.lanes = lanes
        self.shared_approvers = [a.lower() for a in shared_approvers]
        self._compiled = {
            name: [(p.startswith("!"), glob_to_regex(p[1:] if p.startswith("!") else p), p)
                   for p in spec["paths"]]
            for name, spec in lanes.items()
        }

    @classmethod
    def load(cls, path: Path) -> "LaneMap":
        data = json.loads(Path(path).read_text())
        return cls(data["lanes"], data.get("shared_approvers", []))

    def in_lane(self, lane: str, path: str) -> bool:
        matched = False
        for negated, rx, _ in self._compiled[lane]:
            if rx.match(path):
                matched = not negated
        return matched

    def lanes_for(self, path: str) -> list[str]:
        return [name for name in self.lanes if self.in_lane(name, path)]


# --------------------------------------------------------------------------- #
# labels
# --------------------------------------------------------------------------- #

def lane_from_labels(labels: str) -> str:
    """Return the one lane a PR's labels declare; raise on zero or more than one."""
    names = [part.strip() for part in (labels or "").split(",") if part.strip()]
    declared = [(name, LANE_LABELS[name]) for name in names if name in LANE_LABELS]
    if not declared:
        raise OwnershipError(
            "This PR has no lane label. Add exactly one of: "
            + ", ".join(LANE_LABELS)
            + f". (Labels seen: {', '.join(names) or 'none'})"
        )
    if len(declared) > 1:
        raise OwnershipError(
            "This PR carries more than one lane label ("
            + ", ".join(name for name, _ in declared)
            + "). It must carry exactly one of: "
            + ", ".join(LANE_LABELS)
            + "."
        )
    return declared[0][1]


# --------------------------------------------------------------------------- #
# changed files
# --------------------------------------------------------------------------- #

def check_files(lane_map: LaneMap, lane: str, files: list[str]) -> int:
    if lane == "shared":
        print("lane=shared: no path check applied (approval and reason checked separately).")
        return 0
    if lane not in lane_map.lanes:
        raise OwnershipError(
            f"unknown lane {lane!r}; expected one of {', '.join(lane_map.lanes)} or 'shared'"
        )
    if not files:
        print("OK: no changed files.")
        return 0

    bad: list[tuple[str, str]] = []
    for f in files:
        if lane_map.in_lane(lane, f):
            continue
        owners = [n for n in lane_map.lanes_for(f) if n != lane]
        bad.append((f, ", ".join(owners) if owners else "unclaimed"))

    if bad:
        print(f"FAIL: {len(bad)} file(s) outside the `{lane}` lane:", file=sys.stderr)
        for f, owner in bad:
            print(f"  {f}  (belongs to: {owner})", file=sys.stderr)
        print(
            "Either move the change to the owning lane, or ask the TPM for the "
            "`shared` label and the reason line the TPM then approves.",
            file=sys.stderr,
        )
        return 1
    print(f"OK: every changed file belongs to the `{lane}` lane ({len(files)} file(s)).")
    return 0


# --------------------------------------------------------------------------- #
# shared label
# --------------------------------------------------------------------------- #

def check_shared(lane_map: LaneMap, body: str, reviews: list[dict], head_sha: str) -> int:
    """The `shared` label skips the path check, so it needs a reason and the TPM's yes."""
    lines = (body or "").splitlines()
    reasons = [ln.split(":", 1)[1].strip() for ln in lines
               if ln.strip().lower().startswith(SHARED_REASON_PREFIX)]
    if not reasons or not any(reasons):
        raise OwnershipError(
            "A `shared` PR must say why: add a line starting `Shared reason: ...` to the PR body."
        )

    approvers = set(lane_map.shared_approvers)
    if not approvers:
        raise OwnershipError("docs/ownership.json lists no shared_approvers; nobody can grant `shared`.")

    last: dict[str, dict] = {}
    for review in reviews:
        login = (review.get("user") or {}).get("login", "").lower()
        if login:
            last[login] = review
    for login, review in last.items():
        if login not in approvers:
            continue
        if review.get("state") == "APPROVED" and review.get("commit_id") == head_sha:
            print(f"shared: reason given, approved by {login} at this commit.")
            return 0
    raise OwnershipError(
        "A `shared` PR needs an approving review on the current head commit from one of: "
        + ", ".join(sorted(approvers))
        + ". The `shared` label is the TPM's decision, not the author's."
    )


# --------------------------------------------------------------------------- #
# whole-tree check
# --------------------------------------------------------------------------- #

def tracked_files(root: Path) -> list[str]:
    out = subprocess.run(
        ["git", "-C", str(root), "ls-files", "-z"],
        check=True, capture_output=True,
    )
    return [p for p in out.stdout.decode().split("\0") if p]


def verify_tree(lane_map: LaneMap, files: list[str]) -> int:
    overlaps: list[tuple[str, list[str]]] = []
    unclaimed: list[str] = []
    counts = {name: 0 for name in lane_map.lanes}
    for f in files:
        hits = lane_map.lanes_for(f)
        if len(hits) > 1:
            overlaps.append((f, hits))
        elif not hits:
            unclaimed.append(f)
        else:
            counts[hits[0]] += 1

    if overlaps or unclaimed:
        if overlaps:
            print(f"FAIL: {len(overlaps)} file(s) match more than one lane:", file=sys.stderr)
            for f, hits in overlaps:
                print(f"  {f}  ({', '.join(hits)})", file=sys.stderr)
        if unclaimed:
            print(f"FAIL: {len(unclaimed)} file(s) belong to no lane:", file=sys.stderr)
            for f in unclaimed:
                print(f"  {f}", file=sys.stderr)
        return 1
    print(
        f"OK: all {len(files)} tracked files match exactly one lane "
        f"({', '.join(f'{k}={v}' for k, v in counts.items())})."
    )
    return 0


# --------------------------------------------------------------------------- #
# CLI
# --------------------------------------------------------------------------- #

def _read_files(source: str, nul: bool, root: Path) -> list[str]:
    if source == "-":
        data = sys.stdin.buffer.read().decode()
    else:
        data = Path(source).read_text()
    parts = data.split("\0") if nul else data.splitlines()
    return [p.strip() for p in parts if p.strip()]


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--config", default=str(DEFAULT_CONFIG), help="path to ownership.json")
    sub = p.add_subparsers(dest="cmd", required=True)

    lane = sub.add_parser("lane", help="print the lane a PR's labels declare")
    lane.add_argument("--labels", default="")

    check = sub.add_parser("check", help="check changed files against a lane")
    check.add_argument("--lane", required=True)
    check.add_argument("--files-from", default="-", help="where the file list is ('-' for stdin)")
    check.add_argument("--nul", action="store_true", help="input is NUL-separated")
    check.add_argument("files", nargs="*", help="changed files (optional, positional)")

    shared = sub.add_parser("shared", help="validate the `shared` label's conditions")
    shared.add_argument("--body", default="")
    shared.add_argument("--body-file", default=None, help="read the PR body from this file instead")
    shared.add_argument("--reviews", required=True, help="JSON file of the PR reviews (GitHub API)")
    shared.add_argument("--head", required=True, help="head commit SHA of the PR")

    tree = sub.add_parser("tree", help="check every tracked file matches exactly one lane")
    tree.add_argument("--root", default=str(ROOT))
    return p


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        if args.cmd == "lane":
            print(lane_from_labels(args.labels))
            return 0
        lane_map = LaneMap.load(Path(args.config))
        if args.cmd == "check":
            files = list(args.files)
            if not files:
                files = _read_files(args.files_from, args.nul, ROOT)
            return check_files(lane_map, args.lane, files)
        if args.cmd == "shared":
            reviews = json.loads(Path(args.reviews).read_text())
            body = args.body
            if args.body_file is not None:
                body = Path(args.body_file).read_text()
            return check_shared(lane_map, body, reviews, args.head)
        if args.cmd == "tree":
            return verify_tree(lane_map, tracked_files(Path(args.root)))
    except OwnershipError as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
