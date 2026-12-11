# demo-take-r1

Base: dev d7b662316b9bf3df203ce9fe1c9a41e5ab24c16e. Command: `BIN=target/debug python3 demo/playbook.py`.
Artifact: https://claude.ai/artifact/2Xb3nUqoLxyHnSDGuYzy1Y (MP4 5.9 MB, 195 s; 14 frame sheets 2 fps, 6x5, each under 320 KB; summary and captions.json spans).

- Run 1: killed by my own `timeout 590` (rc 124), not a RED.
- Run 2: `playbook: 8 PASS, 1 FAIL, 0 PENDING, 22 stage known`; beat 5 stage 6 (Open the Control Panel) RED:
  - I5: 'Control Panel' (xp-item-10) overlaps 'Accessories' (xp-menu-row-0-0)
  - I5: 'Help and Support' (xp-item-11) overlaps 'Graphics' (xp-menu-row-0-1)
  - I5: 'Run...' (xp-item-13) overlaps 'System' (xp-menu-row-0-4)
- Run 3 (rerun, source of the MP4): `playbook: 9 PASS, 0 FAIL, 0 PENDING, 22 stage known`, no RED. The I5 RED did not repeat: a flake in the xp start menu overlap (about 3 to 7 px). Not fixed.

No commit on dev, no product change; media not in git. No `chora --headless` left.
