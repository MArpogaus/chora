# demo-burn: every pane of the space burns in beat 9 (rc 11, F7; dj3a-1, dj3b-4 MAJOR, dm-3 back; dj2-16, dj1-19; ~0.5 %)

Model: sonnet, effort high
Red on head: dj3a-1 red on d7b662316 (take r1 183-190.5 s, f5490-f5715: only the xp cube burns; the mc pane and the tiling pane stay whole to the fade; caption "every pane burns down to ashes"). The playbook check `{panes: {burning: all}}` (demo/playbook.yaml:527) passes anyway, so it checks state, not pixels.
Base: 076f9684a35b7129ffcbae63812a091d141f5edf (dev)
Command: the red check you add (step 1), then the full take `BIN=target/debug python3 demo/playbook.py` (never `--beats N` alone for later beats); red = the new check red or any RED line.
Steps:
1. Red first, own commit: make the beat 9 check see the pixels: each pane box of the space (mc, tiling, browser, xp cube) must differ from its before-burn capture inside its own box (not the whole frame), and the ashes must stay (dj2-16). Red on the base.
2. Fix in plugins/chora-effects/src/burn.rs (and the call at demo/playbook.yaml:524 if `all: true` does not reach the panes off the cube). Ashes settle and stay to the fade.
3. dj1-19 if it is the same cause; else leave it and say so.
Read: reports/demo-judge.md "## r3a" row dj3a-1 and "## r3b" row dj3b-4; findings/demo.md rows dm-3, dj2-16, dj1-19; plugins/chora-effects/src/burn.rs; demo/playbook.yaml lines 480-540; media/demo-judge-r3b/ frame of dj3b-4.
Done when: the new check red on the base and green after, the full take 9 PASS, landed on dev, the rows closed in findings/demo.md with the take frame, reports/<lane>.md on claude/session-log, message to the PM.
Context: stop at 150 k.
