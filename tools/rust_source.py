"""Production lines of the Rust sources, shared by tools/size-ratchet and
tools/style-ratchet (docs/style-rust.md).

A Rust file under crates/, plugins/ or services/ is a test file when its name
or a directory of its path is tests, testing, test_*, tests_* or *_tests
(with .rs for the name), or when a `#[cfg(test)] mod name;` of a test or
production file declares it or a module above it: the files of a test module. In any other file the lines of each item
under a `#[cfg(test)]` attribute are test lines: the attribute, the
attributes after it and the item up to its closing line, the first line at
the indentation of the item that starts with `}` (rustfmt layout), or the
item line itself when it ends with `;`. All other lines are production lines.
"""

import re
from pathlib import Path

TOPS = ("crates", "plugins", "services")
TEST_NAME = re.compile(r"(?:tests|testing|test_.*|tests_.*|.*_tests)(?:\.rs)?\Z")
CFG_TEST = re.compile(r"\s*#\[cfg\(test\)\]\s*$")
ATTR = re.compile(r"\s*#\[")
TEST_MOD = re.compile(r"\s*(?:pub(?:\([a-z]+\))? )?mod \w+ \{\s*$")
MOD_DECL = re.compile(r"\s*(?:pub(?:\([a-z]+\))? )?mod (\w+);\s*$")


def is_test_file(path):
    parts = path.split("/")
    return any(TEST_NAME.match(p) for p in parts[1:])


def indent(line):
    return len(line) - len(line.lstrip())


def item_end(lines, start):
    """Index of the last line of the item that starts at line `start`."""
    if lines[start].rstrip().endswith(";"):
        return start
    depth = indent(lines[start])
    for j in range(start + 1, len(lines)):
        if lines[j].strip() and indent(lines[j]) == depth and lines[j].lstrip().startswith("}"):
            return j
    return len(lines) - 1


def test_items(lines):
    """(attribute line, item line, last line) of each `#[cfg(test)]` item."""
    out = []
    i = 0
    while i < len(lines):
        if not CFG_TEST.match(lines[i]):
            i += 1
            continue
        j = i + 1
        while j < len(lines) and ATTR.match(lines[j]):
            j += 1
        if j >= len(lines):
            break
        end = item_end(lines, j)
        out.append((i, j, end))
        i = end + 1
    return out


def test_files(files):
    """The paths of the test files among `files` (path to text)."""
    tests = {p for p in files if is_test_file(p)}
    todo = list(files)
    while todo:
        path = todo.pop()
        lines = files[path].splitlines()
        if path in tests:
            names = [m.group(1) for m in map(MOD_DECL.match, lines) if m]
        else:
            names = [m.group(1) for _, item, _ in test_items(lines) if (m := MOD_DECL.match(lines[item]))]
        for name in names:
            for cand in module_files(path, name):
                if cand in files and cand not in tests:
                    tests.add(cand)
                    todo.append(cand)
                    top = cand.removesuffix(".rs").removesuffix("/mod") + "/"
                    for sub_path in files:
                        if sub_path.startswith(top) and sub_path not in tests:
                            tests.add(sub_path)
                            todo.append(sub_path)
    return tests


def production(path, text, tests=frozenset()):
    """The production lines of a file as (index, line) pairs; `tests` holds
    the paths of the test files (test_files)."""
    if path in tests or is_test_file(path):
        return []
    lines = text.splitlines()
    test = set()
    for first, _, last in test_items(lines):
        test.update(range(first, last + 1))
    return [(i, line) for i, line in enumerate(lines) if i not in test]


def inline_test_mods(path, text, tests=frozenset()):
    """(line number, body lines) of each inline `#[cfg(test)] mod name { }`."""
    if path in tests or is_test_file(path):
        return []
    lines = text.splitlines()
    return [(item + 1, last - item - 1) for _, item, last in test_items(lines) if TEST_MOD.match(lines[item])]


def rust_files(root):
    """Repository-relative paths and texts of the Rust files in scope."""
    for top in TOPS:
        base = root / top
        if not base.is_dir():
            continue
        for f in sorted(base.rglob("*.rs")):
            rel = f.relative_to(root).as_posix()
            if "/target/" not in rel:
                yield rel, f.read_text(errors="replace")


def module_files(path, name):
    """The two places of the file of `mod name;` declared in `path`."""
    p = Path(path)
    here = p.parent if p.name in ("lib.rs", "main.rs", "mod.rs") else p.parent / p.stem
    return [(here / f"{name}.rs").as_posix(), (here / name / "mod.rs").as_posix()]
