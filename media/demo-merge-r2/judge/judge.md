# Judge 183: frame judge of media/demo-merge-r2/playbook.mp4 (152 s, 1280x720, 30 fps)

Method: 4 fps contact sheets (sheets/s01-s38), 30 fps strips at big changes and beat edges (sheets/strip_*),
a per-frame grey diff (raw.gray) for jumps and static stretches, and full-size crops. Frames: frames/.
Beat times come from captions.json. Known reds: beat 4 border fade is PARTLY CONFIRMED (gaps and inactive borders
jump, the active border fades in about 0.3 s); beat 9 helper not answered is CONFIRMED; the 100.5 s jump is CONFIRMED.

| time (s) | beat | what a first-time viewer sees | what is wrong | severity | frame file |
|---|---|---|---|---|---|
| 6.0-19.3 | 1 | mc morning page; the cursor drifts | 13 s with no change: no reaction to "Good morning" or "Record a chora screencast." | MAJOR | frames/t0010.00.jpg |
| 0-19 | 1 | mc page: clock 01:44, "No weather yet", "Sound unavailable", "No helper", "Not recording" | a "good morning" at 01:44 and a page of empty or failure states | MINOR | frames/t0005.00.jpg |
| 0-19 | 1 | caption box at bottom left | covers "Nothing overnight / To read" | COSMETIC | frames/t0005.00.jpg |
| 21-28.7 | 2 | XP; card "Coder wants to run Record the screen (screencast.start of mc). Allow?" | 7.5 s wait on one card; it shows an API name and "of mc" while XP is on screen | MINOR | frames/t0023.00.jpg |
| 28.7-31 | 2 | toast "Screencast saved /tmp/claude-0/tour/playbook.tcbhf32e/videos/..." with 2026-11-23_18-51-00 | a temp dev path, and a file date that contradicts "Sunday 6 December" | MAJOR | frames/t0030.00.jpg |
| 29.5; 41-150 | 2-9 | XP clock 1:46 then 1:51 AM; construct clock 18:51 | the XP clock skips 5 min at once; the construct clock stays at 18:51 for 109 s while mc and XP show 01:44-01:59 | MINOR | frames/t0021.00.jpg, frames/t0030.00.jpg, frames/t0118.00.jpg |
| 19-44 | 2-3 | Recycle Bin label at the right edge | label cut off to "ecycle Bin" | COSMETIC | frames/t0023.00.jpg |
| 35.57-37.07 | 3 | sunset window pulled out of XP | jerky pops, not a smooth pull: XP frame lost in 1 frame (35.60), size jumps up (36.27) and down (36.47), position jumps (37.07) | MAJOR | frames/t0035.57.jpg, frames/t0035.60.jpg, frames/t0036.27.jpg, frames/t0036.47.jpg, frames/t0037.03.jpg, frames/t0037.07.jpg |
| 38 | 3 | pulled-out pane over XP | pane is opaque, not glass; its edges are aliased | COSMETIC | frames/t0038.00.jpg |
| 40.17-40.20 | 3 | zoom-out to the cube | a 1-frame pop from flat to tilted at the start; the same pop at 69.97, 97.3 and 112.17 | MINOR | frames/t0040.17.jpg, frames/t0040.20.jpg |
| 44.33-44.37 | 4 | cube overview, then a lone centred sunset pane | hard cut; a dark XP window fragment (blue max button, red X) stuck at x 0-36; the top bar disappears | MAJOR | frames/t0044.33.jpg, frames/t0044.37.jpg, frames/t0045.00.jpg |
| 45.93-45.97 | 4 | back to the cube | hard cut; the pane has vanished | MAJOR | frames/t0045.93.jpg, frames/t0045.97.jpg |
| 46.5 | 4 | voice caption "open a tiling desktop" | overlaps the bottom of the cube; LISTENING pill jumps from top right to bottom right | COSMETIC | frames/t0046.50.jpg |
| 49.83, 53.23 | 4 | windows tiling in | each tile-in lasts 3-4 frames (0.1 s): translucent overlaps, stretched content and black holes read as a glitch, not motion | MAJOR | frames/t0049.83.jpg, frames/t0049.85.jpg, frames/t0053.23.jpg |
| 48-62 | 4 | tiling desktop | plain black wallpaper; does not read as a rice showcase | MINOR | frames/t0048.00.jpg |
| 53-57 | 4 | editor shows wobbly.rs (Rust source), NORMAL mode, cursor 100:1 | no config file and no visible edit or save, so "live config edit" cannot be read | MAJOR | frames/t0055.00.jpg |
| 56.55 | 4 | one frame | corrupted frame: scan-line garbage in the sunset tile, editor top lines missing, stray purple block, chora header missing | MINOR | frames/t0056.55_glitch.jpg |
| 56.57-56.9 | 4 | gaps and border colours change | gaps and inactive borders (to white) jump in 1 frame; only the active border fades (purple, gradient, orange) in 0.3 s. Red partly confirmed | MINOR | frames/t0056.58.jpg, frames/t0057.50.jpg |
| 55-62 | 4 | editor tile | text cut off at the right ("grabbed at a p", "-> Self") | COSMETIC | frames/t0057.50.jpg |
| 59.7-63.0 | 4 | "back to construct" | the scene changes 3 s after the caption; the change is a messy triple exposure with a floating dark sunset rectangle | MINOR | frames/t0059.70.jpg, frames/t0062.65.jpg |
| 69.17-69.50 | 5 | step into face 1 | ends with a small snap; face 1 is on screen for under 1 s | MINOR | frames/t0069.17.jpg, frames/t0069.20.jpg, frames/t0069.50.jpg |
| 73.4-78 | 5 | XP face 2 with the load window | 4.5 s with no change but a slow cursor | MINOR | frames/t0075.00.jpg |
| 81.5 | 5 | XP Start menu | "Foot" and "Foot Client" entries, a 1-2-3-4 switcher and paperclip in the taskbar, and the construct LISTENING pill over XP undercut "pixel-perfect" | MINOR | frames/t0081.50.jpg |
| 90-97.2 | 5 | XP after Notepad typing | 7 s with no change but a small "Volume 40%" tooltip | MINOR | frames/t0094.00.jpg, frames/t0095.00.jpg |
| 97.4-100.3 | 6 | cube | 3 s with no change; no visible trigger for the dark switch | MINOR | frames/t0100.50.jpg |
| 100.50-100.57 | 6 | dark mode starts | CONFIRMED jump: HUD pills snap to dark in 1 frame and the background jumps from light to grey, then fades | MINOR | frames/t0100.50.jpg, frames/t0100.53.jpg, frames/t0100.57.jpg |
| 103.5 | 6 | crossfade to tiling | tiling was dark before too: no visible change | MINOR | frames/t0103.50.jpg |
| 106.5-109 | 6 | mc goes dark | right column shows a dev prompt ("done · Please record a screencast ... call the method screencast.start of the client construct ...") and still says "Not recording / Start" after the recording | MINOR | frames/t0107.50.jpg |
| 109.7 | 6 | XP keeps Luna (correct) | Notepad is grey in flight, then pops white | COSMETIC | frames/t0112.50.jpg |
| 115-116.5 | 7 | cube morphs to a cylinder | PASS: smooth true curve, blurred background | - | frames/t0118.00.jpg |
| 112-134 | 7-8 | cylinder over blurred Bliss | bright Bliss background although dark mode is on | COSMETIC | frames/t0118.00.jpg |
| 116.3-120.5 | 7-8 | cylinder | 4 s with no change | MINOR | frames/t0119.00.jpg |
| 120-134 | 8 | fact panes | the "panes" are dark faces of the ring rotating into view, not panes sliding over the cylinder | MINOR | frames/t0125.00.jpg, frames/t0128.00.jpg |
| 120-134 | 8 | text on curved faces | wobbly baselines, aliasing; side faces cut off and unreadable | COSMETIC | frames/t0128.00.jpg, frames/t0133.00.jpg |
| 112-152 | 7-9 | cursor at the bottom right (1197,712) | a stray cursor stays for 40 s | COSMETIC | frames/t0118.00.jpg |
| 136.75 | 9 | card "QUESTION FROM ATLAS: Atlas wants to burn every pane to ashes" | the card appears before the caption "Burn everything down" (137.07) | COSMETIC | frames/t0136.75.jpg |
| 137.2-141.2 | 9 | the card waits | 4 s with no change | MINOR | frames/t0139.00.jpg |
| 140.5-151 | 9 | burn runs; card stays on screen | CONFIRMED: the helper's question is never answered; the burn starts anyway and the card stays through the burn, the closing caption and the fade | MAJOR | frames/t0141.50.jpg, frames/t0143.50.jpg, frames/t0149.00.jpg |
| 144.67-144.70 | 9 | cube burning | the cube, about 70 % burnt, vanishes in 1 frame: no full burn, no ashes settling | MAJOR | frames/t0144.67.jpg, frames/t0144.70.jpg |
| 2-9 | 2, 9 | helper name | "Coder" in beat 2, "Atlas" in beat 9: one helper, two names | COSMETIC | frames/t0023.00.jpg, frames/t0136.75.jpg |
| 134.7-135.5; 144.7-152 | 9 | cylinder back to the cube; black, closing caption, fade | PASS | - | frames/t0146.00.jpg, frames/t0150.00.jpg, frames/t0151.90.jpg |

Verdict: FIX. 0 BLOCK, 9 MAJOR, 19 MINOR, 11 COSMETIC.
