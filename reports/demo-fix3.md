# demo-fix3

## demo-fix3-shell

Head 8113756e5 on claude/demo-fix3-shell (pushed). Gate: `tests/merge-gate.sh` NOT run (context limit); cells run: unit tests of chora-assistant, -construct, -kit, -notify green, `tests/test_playbook.py` green, `demo/playbook.py --check` all nine beats once on this head (below), the new cell `tests/configs/costumes.yaml` PASS.

Rows
- do-4 (MAJOR) closed for the card and the toast, in a cell: the HUD wears the look of the face the camera stands in (construct.view {face: MANAGER}, also told again on assistant.ready; Switcher.set_face), chora-notify wears the folder the HUD names (assistant.look, `--look NAME=DIR`, folders in plugins/chora-notify/looks, xp stays Luna). Red first: 19ae061d3, f7591aafb, cb4b447c9, 01d513c35, 62c7c67a7, 641094cae, 7bb666c12; fixes 1ee9f7948, 48109c5c5, 0db60fb05, b52d08e81, 8a6a824d0, 8113756e5. Pixel check: the question card reads (255,255,255) and the toast (255,255,225) inside their boxes in the xp face; before the fix the card read (208,209,214), glass. Frames: media/demo-fix3-shell/do4-xp-question.png, do4-xp-toast.png. Gate step: tests/gate-playbook.sh runs the cell after the nine beats.
- dj2-18 closed for beat 9 (518a923d0, red 796abe5c9): the card is spoken, says ashes. Beat 2 stays open: the stand-in helper's request is physical by the security rule, so the card says a spoken yes does not count; the story says "says yes": story wording (demo-fix3-story).
- dj1-11, dj1-13, dj1-14, dj1-18: fixes were already on the base (cdb238f1d, 52e705977; 59b77d843; 11f0e6850, 15f768008; 433b7b905, the judged take 5cae9f34e predates them); not re-judged here, no frames of mine.

Open, with cause (the full take on this head: beats 1-4, 6, 9 PASS; 5, 7, 8 FAIL)
- Beat 7 and 8 RED (new): `capture cylinder/panes has a hard edge at x 962 row 0.20`: the glass chat of the helper is open at the right in the cylinder (transcript of beat 2). The earlier run on the base had no chat there. Cause not isolated: the HUD now changes folder with the face (xp, back to construct), and the chat that beat 2's question opened stays open across the switch. Suggest: close the chat when the folder changes, or revert the face switch (0db60fb05) while keeping the notify looks.
- Beat 5 RED "the tooltip says None, expected 'Volume 40%'" is on the base too (first run, before the face switch worked); the paperclip now stands over the tray clock in a face (work area of the physical output has no taskbar, xp HUD margin 8): needs a taskbar-high margin in a face (xp lane).
- Toast of xp is Tahoma 11 px as in XP; the I6 guide wants 14: marked known in the cell.
