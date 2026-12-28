#!/usr/bin/env python3
"""Name what a change can reach: the crates to test and the gates to run before a push.

    reach.py [BASE]      in a worktree of chora; BASE: default origin/dev

A crate is reached by a file in its folder. A gate is reached by itself, or when it names the folder of a changed asset
or script. For a change in Rust only the crates are named: choose its gates by what it does.
"""

import pathlib
import re
import subprocess
import sys


def main():
    base = sys.argv[1] if len(sys.argv) > 1 else "origin/dev"
    run = lambda *a: subprocess.run(a, capture_output=True, text=True, check=True).stdout.split()
    root = pathlib.Path(run("git", "rev-parse", "--show-toplevel")[0])
    files = [pathlib.Path(f) for f in run("git", "-C", str(root), "diff", "--name-only", base)]
    crates, words, gates = set(), set(), set()
    for file in files:
        for parent in file.parents:
            manifest = root / parent / "Cargo.toml"
            if parent != pathlib.Path(".") and manifest.is_file():
                crates.add(re.search(r'^name = "(.+)"', manifest.read_text(), re.M)[1])
                break
        if file.match("tests/*.sh"):
            gates.add(file.name)
        elif file.parts[0] in ("plugins", "flavors", "services") and len(file.parts) > 2:
            if file.suffix != ".rs":
                look = "looks" in file.parts
                words.add("/".join(file.parent.parts[-2:]) if look else file.name if len(file.parts) == 3 else file.parent.name)
    for gate in (root / "tests").glob("gate-*.sh"):
        text = gate.read_text()
        if any(re.search(rf"[/ ]{re.escape(w)}\b", text) for w in words):
            gates.add(gate.name)
    print("cargo test --all-features", *(f"-p {c}" for c in sorted(crates)))
    print(len(gates), "gates:", *sorted(gates), sep="\n  ")


main()
