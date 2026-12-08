#!/usr/bin/env python3
"""Area cells of tests/merge-gate.sh: the gate steps a change has to run.

Reads tests/areas.toml (see the header there). Prints `full` when the change
maps to the full gate, else the comma list of the united steps (empty for a
change that picks none). Exit 2 on a usage or git error.

Usage: tests/areas.py --base REF      the paths changed from the merge base of
                                      REF and HEAD to HEAD (git diff)
       tests/areas.py --steps         every step the table names, one per line
       tests/areas.py --unmapped      read paths on stdin, print those that no
                                      rule names
       tests/areas.py --rules         read paths on stdin, print `PATH: RULE...`
                                      for each (the rules of its longest
                                      matching prefix: the most specific wins)
       MERGE_GATE_AREAS_FILES=FILE    paths of FILE instead of the git diff
                                      (the self-test uses it; a cells_for rule
                                      then picks nothing, it needs git)
"""

import os
import subprocess
import sys
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def load():
    with open(os.path.join(ROOT, "tests", "areas.toml"), "rb") as handle:
        return tomllib.load(handle)["area"]


def matching(areas, path):
    """The rules whose longest matching prefix of the path is the longest of all."""
    best = {}
    for area in areas:
        lengths = [len(p) for p in area["paths"] if path.startswith(p)]
        if lengths:
            best[area["name"]] = max(lengths)
    longest = max(best.values(), default=0)
    return [a for a in areas if best.get(a["name"]) == longest and longest]


def git(*args):
    done = subprocess.run(
        ["git", "-C", ROOT, *args], capture_output=True, text=True, check=False
    )
    if done.returncode != 0:
        sys.exit(f"areas: git {' '.join(args)}: {done.stderr.strip()}")
    return done.stdout


def changed_paths(base):
    listed = os.environ.get("MERGE_GATE_AREAS_FILES")
    if listed:
        with open(listed, encoding="utf-8") as handle:
            return [line.strip() for line in handle if line.strip()]
    merge_base = git("merge-base", base, "HEAD").strip()
    return git("diff", "--name-only", merge_base, "HEAD").split()


def cells_for(base):
    if os.environ.get("MERGE_GATE_AREAS_FILES"):
        return []
    out = subprocess.run(
        [
            os.path.join(ROOT, "tests", "cells-for.sh"),
            "--base",
            base,
            "--head",
            "HEAD",
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if out.returncode != 0:
        sys.exit(f"areas: cells-for.sh failed: {out.stderr.strip()}")
    return [s for s in out.stdout.strip().split(",") if s]


def plan(base):
    areas = load()
    steps = []
    wants_cells = False
    for path in changed_paths(base):
        rules = matching(areas, path)
        if not rules:
            print(f"areas: no rule names {path}: full gate", file=sys.stderr)
            return "full"
        for rule in rules:
            if rule.get("full"):
                print(f"areas: {path} is in {rule['name']}: full gate", file=sys.stderr)
                return "full"
            wants_cells = wants_cells or rule.get("cells_for", False)
            steps += rule.get("steps", [])
    if wants_cells:
        steps += cells_for(base)
    seen = []
    for step in steps:
        if step not in seen:
            seen.append(step)
    return ",".join(seen)


def main(argv):
    if argv[:1] == ["--steps"]:
        names = {s for a in load() for s in a.get("steps", [])}
        print("\n".join(sorted(names)))
    elif argv[:1] == ["--unmapped"]:
        areas = load()
        for line in sys.stdin:
            path = line.strip()
            if path and not matching(areas, path):
                print(path)
    elif argv[:1] == ["--rules"]:
        areas = load()
        for line in sys.stdin:
            path = line.strip()
            if path:
                names = " ".join(a["name"] for a in matching(areas, path))
                print(f"{path}: {names or 'none'}")
    elif len(argv) == 2 and argv[0] == "--base":
        print(plan(argv[1]))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
