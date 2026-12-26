# tour-v9 take r6 (F7, RC 1b, 11): a v9 take on the t168 head (tour-rows r8 in), media as an Artifact

Model: haiku, effort high (a recording and test run with existing tools; no code change)
Red on head: none (recording run; it measures F7 regressions, it fixes none)
Lane: cloud, claude/tour-v9-take-r6 at 6c283081 (t168 head, green 70 PASS: t167 + tour-rows r8, the t9 wait for the helper exchange). Cost at most 1 %; stop at 200 k context. No product code, no tool change, no intended.toml row.
Why: take r5 (96a54a72, before r8) left 2 regressions: t9 (rtr7-1, fixed by r8?) and m9 (rtr7-2: not traceable, the raw files of a take were never kept). Media pushes to a branch are refused by hooks (no-session-files, check-added-large-files): do not commit media anywhere, publish them instead (step 5).
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, `cargo build --workspace`; `command -v foot ffmpeg waybar swaybg dbus-daemon` and `python3 -c 'import PIL'`. A failure or a missing tool: send_message the PM "tour-v9-take-r6 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read on claude/session-log: reports/tour-v9-take.md "## r5" (the form), reports/tour-rows.md "## r8" and the m9 paragraph of "## r7".
1) `python3 demo/tour/run.py --check` (all chapters): paste the summary; a red act: name it with its row, do not fix.
2) Full take (demo/tour/README.md "## Run"), all five chapters; joined MP4 at most 19 MB.
3) tests/tour-diff.py r5 vs r6: counts per chapter and verdict; every regression act with its check line; is t9 still one? is m9?
4) m9 trace: keep the m9 still of this take and of the v8 replay and the m9 entry of the tour-diff json; crop each blob box (x, y, w, h from the json, 40 px margin, scaled x4) into a PNG; say in one line per blob what differs (text, colour, position).
5) Media: contact sheet (demo/tour/sheet.sh) as jpg under 500 KB. Publish one private Artifact page "chora tour v9 r6" (load the artifact-design skill first; a plain page): the MP4 uploaded as an Artifact asset (the page declares the assets capability; load artifact-capabilities), the sheet and the m9 crops as assets, and the counts table. Send its URL. If an upload is refused, say why and go on.
Done when: --check summary, the MP4, counts r5 vs r6, the m9 trace, the Artifact URL.
Report: reports/tour-v9-take.md "## r6" on claude/session-log (text only, with the Artifact URL); send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN at most 5 lines with the counts, t9 and m9 and the URL.
Before ending: `pgrep -fa 'chora --headless'` empty. Never end a turn to wait; poll any long command in the same turn.
Rules: push claude/session-log only (fetch and merge on reject, no force); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash (a WIP commit instead).
