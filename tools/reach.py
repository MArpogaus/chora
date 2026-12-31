#!/usr/bin/env python3
"""Name what a change can reach: the crates to test and the gates to run before a push.

    reach.py [BASE]      in a worktree of chora; BASE: default origin/dev

A crate is reached by a file in its folder, or when it depends on a reached crate. A gate is reached by itself, when it sources a changed *-lib.sh, or when it names the folder of a changed asset
or script. For a change in Rust
the crates and the gates that read only text (under a second together) are named: choose the others by what it does.
"""

import json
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
            if file.name.endswith("-lib.sh"):
                words.add(file.name)
        elif file.parts[0] in ("plugins", "flavors", "services") and len(file.parts) > 2:
            if file.suffix != ".rs":
                look = "looks" in file.parts
                words.add("/".join(file.parent.parts[-2:]) if look else file.name if len(file.parts) == 3 else file.parent.name)
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--offline", "--no-deps", "--format-version=1", f"--manifest-path={root}/Cargo.toml"],
        capture_output=True, text=True, check=True).stdout)
    needs = {p["name"]: {d["name"] for d in p["dependencies"] if d["kind"] != "dev"} for p in meta["packages"]}
    changed = sorted(crates)
    while more := {c for c, deps in needs.items() if deps & crates} - crates:
        crates |= more
    for gate in (root / "tests").glob("gate-*.sh"):
        text = gate.read_text()
        if any(re.search(rf"[/ ]{re.escape(w)}\b", text) for w in words):
            gates.add(gate.name)
    drawn = {str(f) for f in files}
    if any(f.endswith("/actions.rs") or re.match(r"(flavors|plugins)/.+\.yaml$", f) for f in drawn):
        gates.add("the four tours (a film shows every action): demo/tour/run.py --check LOOK")
    if crates:
        gates |= {"gate-0.8-plugin-runtime.sh", "gate-package-deps.sh", "gate-package-lists.sh"}
    if any(f.startswith("plugins/chora-assistant/src/") for f in drawn):
        gates |= {"gate-hud.sh", "gate-chat.sh", "gate-chat-keys.sh", "gate-construct-hud.sh"}
    if "chora-voice" in changed:
        gates |= {g.name for g in (root / "tests").glob("gate-*.sh") if "chora-voice" in g.read_text()}
    if any(f.startswith(("crates/chora/src/output", "plugins/chora-xp/src/wm/", "plugins/chora-tiling/src/")) for f in drawn):
        gates.add("screens come and go: tests/hotplug.py LOOK, in Fedora")
    print("changed crates:", *changed)
    print("cargo test --all-features", *(f"-p {c}" for c in sorted(crates)))
    print(len(gates), "gates:", *sorted(gates), sep="\n  ")


main()
