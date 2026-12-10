# beat0-blend

Command: `BIN=target/debug python3 demo/playbook.py --beats 7,8,9`

- Red on base 182ea5eaf: `RED blend` lines (3.57-4.00 s, 7.73-7.77, 23.73-23.83, 23.90-24.10; the partial-beat take is 47 s, so the times differ from the 154-175 s of the full take).
- Red check: eeb889f97 `tests/test_playbook.py`, every BLEND_ALLOWED key is a stage `mark:` or a `setting` key. Red before the fix (`geometry.in`, `geometry.out` missing).
- Fix 8eb44c459: `mark: geometry.in` (Lay the faces on a cylinder), `mark: facts.in` (Lay the facts on the free slots, new BLEND_ALLOWED entry 4.0 s), `mark: geometry.out` (The cylinder goes...). No allowance or limit raised.
- Green: `tests/test_playbook.py` 101 OK; same command prints no `RED blend` line.
- Landed 2a402503d on dev (gate 1319 s).
- Open: the full 3-take blend times (154-175 s) were not re-run; the partial-beat run shows no `RED blend` after the fix. Beats 7-9 alone still show unrelated RED act 1/12 and RED pace (partial take).
