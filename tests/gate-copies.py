#!/usr/bin/env python3
"""The gates that source gate-lib.sh and carry a copy of one of its helpers.

A copy misses each later fix of the library: 32 gates had the `until_ok` that
gave up on a busy host long after the library waited for a time (sh-99).

A helper that does more than the library's, such as a wait before the key,
is no copy, nor is a click that goes on when it fails. A copy counts under any
name, but `until_ok` only under its own. Prints a line `FILE: HELPER` for each.

Usage: tests/gate-copies.py [REPO]
"""
import pathlib
import re
import sys

COPIES = {
    "until_ok": r"\{\n(?:    local .*\n)*    (?:for _ in \$\(seq .*\)|while :); do\n        eval \"\$1\" && return 0\n(?:        .*\n)*    done\n(?:    return 1\n)?\}",
    "key": r"""\{ (?:inject|echo) "\[\{\\"shortcut\\": \{\\"keys\\": \\"\$1\\"\}\}\]"(?: \| (?:ctl )?inject.*)?; \}""",
    "click_xy": r"""\{\s*(?:inject|echo) "\[\{\\"pointer_move\\": \{\\"position\\": \[\$1, \$2\]\}\}, \{\\"click\\": \{(?:\\"button\\": 272)?\}\}\]"(?: \| (?:ctl )?inject(?: -)?(?: >/dev/null)?(?: \|\|\s*fail [^;}]*))?;?\s*\}""",
    "inject": r"""\{ echo "\$1" \| ctl inject(?: -)? >/dev/null(?: \|\| fail .*)?; \}""",
}
SOURCES = re.compile(r"^\s*(?:\.|source) .*gate-lib\.sh", re.MULTILINE)


def copies(text):
    """The helpers of the library that the gate `text` has a copy of."""
    if not SOURCES.search(text):
        return []
    own = {"until_ok": "until_ok"}
    return [name for name, body in COPIES.items() if re.search(rf"^{own.get(name, '[a-z_]+')}\(\) {body}$", text, re.MULTILINE)]


def main():
    repo = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    for gate in sorted((repo / "tests").rglob("*.sh")):
        if gate.name not in ("gate-lib.sh", "gate-lib-selftest.sh"):
            for name in copies(gate.read_text()):
                print(f"{gate.relative_to(repo)}: {name}")


if __name__ == "__main__":
    main()
