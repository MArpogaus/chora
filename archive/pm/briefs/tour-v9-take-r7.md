# tour-v9 take r7 (F7, RC 1b, 11): a v9 take on the t171 head (tour-rows r9 in), media as an Artifact

Model: haiku, effort high (a recording and test run with existing tools; no code change)
Red on head: none (recording run; it measures F7 regressions, it fixes none)
Lane: cloud, claude/tour-v9-take-r7 at 56ee05d5 (t171 head, green 70 PASS: t170 tour-rows r9 (xp no longer empties the transcript, rtr7-1) and flake-busy r2, t171 co-click r1). Cost at most 1 %; stop at 200 k context. No product code, no tool change, no intended.toml row.
Why: take r6 (6c283081) broke tiling at t9 (rtr7-1) and kept m9 and m5b (rtr7-2); r9 fixed t9 and says m9 has the same cause and m5b was not reproduced (reports/tour-rows.md "## r9"). This take checks all five chapters on the head. Media pushes to a branch are refused by hooks: do not commit media anywhere, publish them instead (step 5).
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace`; `command -v foot ffmpeg waybar swaybg dbus-daemon` and `python3 -c 'import PIL'`. A failure or a missing tool: send_message the PM "tour-v9-take-r7 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read on claude/session-log: reports/tour-v9-take.md "## r6" (the form), reports/tour-rows.md "## r9".
1) `python3 demo/tour/run.py --check` (all chapters): paste the summary; a red act: name it with its row, do not fix (construct 12 red = co-44 gap check HEADLESS-1, known).
2) Full take (demo/tour/README.md "## Run"), all five chapters in one process; joined MP4 at most 19 MB.
3) v8 baseline 733967aa replay as in r6; tests/tour-diff.py --intended demo/tour/intended.toml: counts per chapter r6 vs r7 and verdict; every regression act with its check line; is t9 still one? m9? m5b?
4) If m9 or m5b is still a regression: `--json` of that act; crop each blob box (40 px margin, x4) of take and v8 still into a PNG; one line per blob on what differs.
5) Media: contact sheet (demo/tour/sheet.sh) as jpg under 500 KB. Publish one private Artifact page "chora tour v9 r7" (load the artifact-design skill first; a plain page): the MP4 as an Artifact asset (the page declares the assets capability; load artifact-capabilities), the sheet and any crops as assets, and the counts table. Send its URL. If an upload is refused, say why and go on.
Done when: --check summary, the MP4, counts r6 vs r7, t9/m9/m5b verdicts (with crops if regressions), the Artifact URL.
Report: reports/tour-v9-take.md "## r7" on claude/session-log (text only, with the Artifact URL); send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN at most 5 lines with the counts, t9, m9, m5b and the URL.
Before ending: `pgrep -fa 'chora --headless'` empty. Never end a turn to wait; poll any long command in the same turn.
Rules: push claude/session-log only (fetch and merge on reject, no force); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash (a WIP commit instead).
