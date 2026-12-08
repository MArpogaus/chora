## land-r1

Stopped at the context limit (PM order). Head of claude/land-r1: 14b6219a9 (base dc6834319). Not landed; land-r2 continues from this head.

What exists on the lane (each feature with its red-first commit before it, owner identity, pre-commit green):
- `tests/merge-gate.sh --tier fast`: red-first, identity, ratchets, gate-lib, ci-check, build, test, clippy, 2d-guard, package-deps, package-lists.
- `--areas REF` plus `tests/areas.toml` and `tests/areas.py`: longest prefix rule wins, `full = true` for the core (crates/chora, kit, scene, draw, Cargo.*, flavors/shared, gate libs), `cells_for = true` for other tests/ and tools/ paths, a path no rule names maps to the full gate (the selftest holds that no tracked file is unmapped). Harness paths (merge-gate.sh, areas.*, land.sh, trunk-watch.sh) map to gate-lib and pre-commit. `--list` with either option prints the plan; MERGE_GATE_AREAS_FILES feeds paths for the selftest.
- `--keep-going` (new, for trunk-watch): a red step does not stop the run, ends with `red steps: A B`, a red build still stops it.
- Tool check at gate start: pinned fuzzel in CHORA_TOOLS_BIN (default $HOME/.local/bin) >= 1.11 goes first on PATH; none new enough: one line, exit 1 before any step (no silent SKIP) unless `--allow-skip STEP`.
- `tools/land.sh` (`--dry-run`, `--push-only`, LAND_GATE/LAND_REMOTE/LAND_TRUNK): merge trunk with the owner identity, fast tier plus areas, fast-forward push, trunk moved: merge and fast tier only, at most 3 retries, never forced.
- `tools/trunk-watch.sh` (+ `--report`): full gate with --keep-going on the newest unrun trunk head, detached, log and verdict per head, new/still red cells, flakes (green alone), landings since the last green head. No push, no revert.
- Selftests (all green, named in the gate-lib step): merge-gate-tier-selftest, land-selftest, trunk-watch-selftest, merge-gate-selftest (fuzzel cases), cells-all.txt updated. CONTRIBUTING.md has a landing paragraph.

What is missing or open:
- `tools/land.sh --dry-run` on this lane: first run was red on the sleep ratchet (my selftest had sleep lines, fixed in c7181e0ff). The second run (after the area-rule fix 14b6219a9) was green through red-first, identity, ratchets, gate-lib, ci-check, build, test, clippy, 2d-guard, package-deps, package-lists (fast tier about 12 min on this box, gate-lib 230 s) and was still running pre-commit and docs when stopped; no verdict yet.
- Not done: the real landing, and the full gate once on the head. land-r2 runs `tools/land.sh --dry-run`, then lands.
- No new red cells; no cell moved to known-red; trunk dc6834319 was the base (t184 may have landed since, land.sh merges it).
