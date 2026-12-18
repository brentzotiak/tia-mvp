#!/usr/bin/env python3
"""Fail a PR that edits a file outside its lane.

Usage: python scripts/check_ownership.py <lane> <changed-files...>
  lane: cursor | spark | shared

Lanes live in docs/ownership.json so the rule and the doc cannot drift.
"""
from __future__ import annotations

import json
import sys
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LANES = json.loads((ROOT / "docs" / "ownership.json").read_text())["lanes"]


def in_lane(path: str, patterns: list[str]) -> bool:
    return any(fnmatch(path, p) for p in patterns)


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print("usage: check_ownership.py <lane> <changed-files...>", file=sys.stderr)
        return 2
    lane, files = argv[1], argv[2:]
    if lane == "shared":
        print("lane=shared: the TPM approved a cross-lane change; no path check applied.")
        return 0
    if lane not in LANES:
        print(f"unknown lane {lane!r}; expected one of {', '.join(LANES)} or 'shared'", file=sys.stderr)
        return 2

    own = LANES[lane]["paths"]
    others = {name: spec["paths"] for name, spec in LANES.items() if name != lane}

    bad: list[tuple[str, str]] = []
    for f in files:
        if in_lane(f, own):
            continue
        for other, patterns in others.items():
            if in_lane(f, patterns):
                bad.append((f, other))
                break
        else:
            bad.append((f, "unclaimed"))

    if bad:
        print(f"FAIL: {len(bad)} file(s) outside the `{lane}` lane:", file=sys.stderr)
        for f, other in bad:
            print(f"  {f}  (belongs to: {other})", file=sys.stderr)
        print(
            "Either move the change to the owning lane, or ask the TPM for a `shared` label and say why in one sentence.",
            file=sys.stderr,
        )
        return 1

    print(f"OK: every changed file belongs to the `{lane}` lane.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
