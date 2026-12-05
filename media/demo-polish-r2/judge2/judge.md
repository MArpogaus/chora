## r2 judge (round 2, take b4e8a872c)

Read from 729 frames at 4 fps (one 4x4 sheet per 4 s per beat, plus 1 fps beat overviews), with 30 fps strips at every transition (19.0, 45.5, 50.9, 55.3, 58.0, 65.5, 69.8, 76, 77, 78, 80, 114.5, 120.9, 127.2, 140.5, 154.5, 165.5, 168.4, 175.0) and full 1280x720 frames for anything suspicious. Frame files are in `frames/`, strips in `strips/`.

| time (s) | beat | what a first-time viewer sees | what is wrong | severity | frame file |
|---|---|---|---|---|---|
| 2.0 | 1 | The mc "THE MORNING" page with the caption box at bottom left | The caption box covers page text ("Nothing overnight", "To read", "The Humane Interface") | MINOR | frames/t0002.00.png |
| 2.0 | 1 | Page cards read "No weather yet.", "Not recording", "No helper", "Sound unavailable" | Placeholder/empty-state content in the opening shot | COSMETIC | frames/t0002.00.png |
| 6.0–19.3 | 1 | The same static page for 13 s after the caption fades | Dead time. Nothing moves, nothing is said, so "voice first" and "the content shapes the view" are never shown | MAJOR | frames/t0010.00.png |
| 19.30 | 2 | The mc page is replaced by the xp desktop in one frame | Hard cut between looks with no transition (the intent is one take, no cuts). The dialog then asks for "screencast.start of mc" while xp is on screen | MINOR | frames/t0019.25.png, frames/t0019.50.png |
| 21.0–28.5 | 2 | A glass "QUESTION FROM CODER" card: "Coder wants to run Record the screen (screencast.start of mc). Allow?" | Developer jargon in the user-facing prompt. The card waits 7 s and then closes without the viewer seeing Alt+Y pressed | MINOR | frames/t0022.00.png |
| 29.0–36.5 | 2 | Toast "Recording the screen /tmp/claude-0/tour/playbook.gmf4quya/videos/Screencasts/2026-11-23_18-51-00.mp4" | A raw temp path is shown to the user, and the file date (23 Nov) contradicts the page date (Saturday 5 December). The toast also covers the chora window | MINOR | frames/t0030.00.png |
| 28.75–36.75 | 2 | The xp desktop with no change except the toast | About 8 s of dead time | MINOR | frames/t0033.00.png |
| 39.0–45.5 | 3 | The xp desktop, static; the "Fly out" caption fades at about 44.5 before anything happens | About 6 s of dead time, and the caption is gone by the time the action starts | MINOR | frames/t0042.00.png |
| 45.75–46.25 | 3 | The sunset window is dragged, then snaps into a larger, tilted pane and loses its title bar within about 0.3 s | The drag is too fast to follow and the size/shape jump reads as a pop, not a pull out of the face | MINOR | frames/t0046.25.png |
| 46.25–51.3 | 3 | A big opaque tilted picture floats over the flat xp desktop; the bottom of the chora window shows as an empty dark slab under it | Looks like a broken window over the desktop rather than a glass pane in a space. It stays static for 5 s | MINOR | frames/t0048.00.png |
| 51.33–51.6 | 3 | Fly-out to construct: full-screen xp at 51.333, already about 60 % zoomed out at 51.367, and the cube settled by about 51.6 | One-frame jump plus a fly-out of about 0.25 s. The key fly-out moment is a snap, not a flight | MAJOR | frames/t0051.25.png, frames/t0051.50.png |
| 55.5–58.1 | 4 | The camera swings to face the floating sunset pane. The cube is pushed off the left edge, with a sliver of an xp window at the frame edge, and the construct top bar and hint disappear | Off-frame cube and a detached xp sliver at the edge. The caption sits over that sliver | MINOR | frames/t0056.50.png |
| 58.13 / 59.07 | 4 | View snaps back to the cube in one frame, then hard cut to full-screen sunset | Two jumps in one second with no transition | MINOR | frames/t0058.00.png, frames/t0059.25.png |
| 59.1–70.0 | 4 | "Tiling desktop" is one maximized sunset window with a small control pill top-right | There are no tiles. The promise "the screen is a tiling desktop" is not visibly delivered | MAJOR | frames/t0059.50.png |
| 65.70–65.90 | 4 | The construct cube flashes up for 6 frames, then the tiling view returns | Flicker / false transition | MAJOR | frames/t0065.75.png |
| 65.9–70.0 | 4 | "back to construct" is spoken at 65.9 and the caption shows until 68.75, but construct only appears at 70.03 | About 4 s lag after the command, with nothing happening | MINOR | frames/t0068.00.png |
| 70.03–76 | 4/5 | First frame back shows a half-turned xp face sliver in front of the sunset pane. Afterwards the sunset pane is cut by the left screen edge | Transitional pop frame, and a pane clipped at the frame edge for about 6 s | MINOR | frames/t0071.00.png |
| 70–182 | all | The construct top bar reads 18:51 the whole time. The xp tray reads 6:09–6:19 PM and the mc page 18:07 | Inconsistent clocks, and the construct clock appears frozen | MINOR | frames/t0071.00.png, frames/t0086.00.png |
| 76.25–124.5 | 5/6 | The glass "LISTENING" pill (and earlier "QUESTION FOR YOU") sits at top right over the pixel xp desktop, turning dark-styled at 121 | A construct-style glass overlay on the flat xp look. The hint capsule and face label do *not* appear over xp | MINOR | frames/t0076.75.png, frames/t0122.00.png |
| 76.75 | 5 | The caption box covers the lower third of the sunset window in xp | Overlap of caption on content | COSMETIC | frames/t0076.75.png |
| 73–111.6 | 5 | xp faces 1 and 2, Start menu, Control Panel, Notepad and tray tooltips | "its windows move across the cube" is never shown: no window moves from one face to another | MINOR | frames/t0080.00.png |
| 78.13–78.33 | 5 | Cube turns from face 1 to face 2 in about 0.2 s | Too fast to read as a turn | MINOR | frames/t0078.25.png |
| 96.25–101.0 | 5 | A large blank white Notepad window for 5 s, then "A morning with chora" appears in under 1 s | Empty content / dead wait, then text pops in | MINOR | frames/t0098.00.png |
| 102.0–111.5 | 5 | Notepad with one line, static (only a date tooltip and a volume tooltip appear) | About 9.5 s of dead time | MAJOR | frames/t0105.00.png |
| 108–124.5 | 5/6 | The "Volume 40%" tooltip stays on screen and is still there when stepping back into xp at 121 | Stuck tooltip | MINOR | frames/t0122.00.png |
| 121.1–124.5 | 6 | After dark mode, stepping into xp shows the same light Luna desktop and white Notepad | The caption says "dark mode switches every look at once", but only construct turned dark | MAJOR | frames/t0122.00.png |
| 115–121 | 6 | Dark construct with the cube, static; the caption fades at 117.25 | About 6 s of dead time | MINOR | frames/t0119.00.png |
| 127.40 | 7 | The cube turns into a cylinder between two frames | Instant pop, no morph | MINOR | frames/t0127.25.png, frames/t0127.50.png |
| 124.5–134.4 | 7 | Cylinder of xp faces over a near-black floor | No blurred background is visible anywhere. Half of the beat's promise is missing | MAJOR | frames/t0131.00.png |
| 130.25–134.4 | 7 | Caption gone, scene static | Dead time | COSMETIC | frames/t0133.00.png |
| 140.73–141.0 | 8 | The cylinder spins two faces in about 0.25 s to a dark fact pane | Reads as a jump | MINOR | frames/t0140.75.png |
| 134.4–154.6 | 8 | Two fact panes ("Voice uses the same API", "Windows keep state") that are faces of the cylinder ("face 8 of 8", "face 7 of 8") | Panes do not slide over the cylinder; they replace faces. Only 2 facts in 20 s with about 13 s static | MAJOR | frames/t0145.00.png, frames/t0152.00.png |
| 149–154.5 | 8 | The left side face shows a mangled, unreadable heading; the mouse cursor is parked on it | Unreadable text and a stray cursor | COSMETIC | frames/t0152.00.png |
| 154.73 | 9 | Cylinder of panes becomes the xp cube in one frame | Hard cut between geometries | MINOR | frames/t0154.75.png |
| 158.75–165.5 | 9 | "QUESTION FROM ATLAS" card at bottom right touches the cube's corner; "Burn everything down" caption sits over the cube's bottom edge | Overlaps, a 7 s wait, and no visible Yes. The LISTENING pill also disappears at 158.75 and never returns | MINOR | frames/t0160.00.png |
| 158.75–182 | 9 | LISTENING pill gone; beat caption gone from 161.5 to the end | Inconsistent HUD/caption state | COSMETIC | frames/t0170.00.png |
| 169.03→169.07 | 9 | Mid-burn, with about 40 % of the front face still unburnt, the whole cube disappears in one frame | The burn is cut off. No burn-through, no ash drifting or fading. The climax ends in a pop | BLOCK | strips/pair169.png (frames/t0169.00.png) |
| 169.07–175.33 | 9 | Empty black stage for 6 s while the face label still says "XP 1 · face 1 of 4" and the hint capsule stays | Blank screen plus a HUD describing a face that is not there | MAJOR | frames/t0172.00.png |
| 175.37 | 9 | The cube reappears in one frame | Restore pops in with no animation and no caption | MINOR | frames/t0175.25.png, frames/t0175.50.png |
| 175.4–182.4 | 9 | Static cube until the end | 7 s of dead time as the ending | MINOR | frames/t0180.00.png |

**verdict:** BLOCK 1 · MAJOR 9 · MINOR 25 · COSMETIC 5 (40 rows)

**Beat 9 alone.** From 165.7 to 169.0 the burn reads as fire, although it is a cube burning, not separate panes. A ragged orange flame front starts at the edges of every visible face and eats inward. The burnt parts turn charred black with dark flakes, and a few sparks rise above the top edge. An orange glow halo surrounds the cube, but it barely lights the floor or the reflection, so the space itself is not lit. After only about 3.3 s, at 169.067, the cube disappears in one frame while a large unburnt picture is still showing. No ash drifts or fades; the cube is simply gone. Then come 6 s of empty black stage with the face label still on screen, and the restore at 175.37 pops in with no reverse animation. The flame front and glow are delivered, but "down to ashes" and a graceful restore are not. The ending of the burn is the worst moment of the take.

**Construct HUD over xp.** The cube-view HUD (hint capsule and "XP n · face n of 4" label) never appears over the flat xp look. It is visible only in cube and cylinder views, at the bottom edge. Other glass overlays from the shell do sit over xp: the LISTENING / "QUESTION FOR YOU" pill top right, the "QUESTION FROM CODER" card and the recording toasts, and from 121 the pill is dark-styled on the light xp desktop.
