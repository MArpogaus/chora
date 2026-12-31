# Roadmap

The path from the current state to chora 1.0. Version 1.0 is a daily driver
with a stable, versioned API (D3).

## Rules

- Each milestone is a minor release: 0.6, 0.7 and so on.
- Each milestone has a goal, a scope, an estimate and a **gate**.
- A milestone gets a firm estimate when its scope is fixed. The table holds
  a first guess.
- The gate is a list of checks. A check is a CI job or a step on the
  reference hardware with a log as evidence (D46).
- A milestone is done when every check of its gate holds. The next
  milestone of the core starts only then.
- Each milestone has a gate issue on GitHub with the checks as a task
  list. Each ticked check links to its CI run or log. The release of the
  milestone closes the issue.
- Four tracks run in parallel to the core: the XP showroom, the voice
  pipeline, the XP split and the construct.
- The showroom track has no milestones of its own (see
  [Track: XP showroom](#track-xp-showroom)).
- The voice, split and construct tracks have steps of their own. They
  never block the core.
- Core code stops during Gate 1 and opens again when `v0.9.0` is tagged.
  The XP split and the construct change plugins only until then. The owner
  lifted the stop for November 2026.

## Current state

- The core runs nested and as a login session. It has no long run on real
  hardware.
- The scene has six node kinds, 4x4 transforms, cameras, overlay roots,
  meshes, effects and animations.
- The API covers scene changes, events, grabs, plugin methods, captures,
  input injection, grants, programs, assets and output configuration.
- `choractl` loads views and serves MCP.
- `chora-tiling` and the XP showroom are plugins in this repository.
- The core is a library and a binary. Unit tests run IPC dispatch,
  transactions, focus and grants in process, without a backend. Pixel tests
  render in process on the headless backend. The `vkms` job of CI starts
  chora on the tty backend in a VM.

## Estimates

The estimates count the lines of Rust that a milestone adds or changes.
They also count the hours of agent work and the hours of hands-on work of
the user. The calendar time includes the gate. Agent hours include the
tests and the review rounds.

The basis is this repository: about 26,000 lines of Rust in 54 hours of
calendar time. A rework of existing code costs more than new code. The
table uses about 140 to 200 lines per agent hour for 0.10. The milestones
0.9 and 1.0 have hardware work and use about 80 to 125.

The user uses chora as the daily session from milestone 0.9. The gates
of 0.9 and 1.0 measure that use, so they set the calendar time.

| Milestone | Rust lines | Agent hours | User hours | Calendar |
|-----------|-----------:|------------:|-----------:|---------:|
| 0.9 Daily driver | 2,500 | 20 to 30 | 8 plus daily use | 3 weeks |
| 0.10 Renderer | 7,000 | 40 to 50 | 6 | 3 weeks |
| 1.0 Stable API | 1,500 | 12 to 16 | 4 plus daily use | 5 to 6 weeks |
| **Total** | **11,000** | **72 to 96** | **18** | **11 to 12 weeks** |

The renderer has the largest risk. A fault on real hardware in 0.10 can
add one to two weeks. The row holds the renderer only. The space (D75) and
the virtual outputs (D69) are built and not counted, and neither is the
portal onto a real output (D70), which is open.

## Finished milestones

| Milestone | Goal | Release |
|-----------|------|---------|
| 0.6 Foundation | the project works with gates, and unit tests check the core in process | `v0.6.0`, 2026-10-19 |
| 0.7 Identity, processes and the basics of the read model | a client cannot take another name or give itself capabilities, the core starts no programs, and an agent sees focus and geometry without guessing | `v0.7.0`, 2026-10-30 |
| 0.8 Lean plugins and the agent API | lean plugins on a shared runtime, and the agent API gaps | `v0.8.0-rc.1`, 2026-10-30; the candidates of 0.9 follow it |

The scripts `tests/gate-0.8-1.sh` to `tests/gate-0.8-10.sh` are checks of
the 0.7 gate and keep their own numbers.

Two checks of the 0.8 gate need the user on the reference hardware, with a
log, and are open:

- A Quadlet unit from `dist/` connects through its client directory after a
  restart of chora, without a change to the unit.
- With a user manager, `choractl run foot` starts foot in a transient
  systemd unit of its own, and the `surface.created` event of its window
  carries the activation token.

## 0.9: Daily driver

**Goal:** the user works in chora every day on the reference hardware
(D60).

The release candidates up to `v0.9.0-rc.4` are out. Gate 1 and the tag
`v0.9.0` are open.

**Gate 1:** the user works 10 working days only in chora, in any of the
four looks (D51). The daily session runs the release candidate and takes
only bug fixes. A crash or an emergency reset that the user did
not start resets the count.

**`v0.9.0`:** the tag follows when Gate 1 and every other check of the
gate hold. Core work opens again.

Scope:

- The session starts through uwsm (D50). A flavor is a systemd target.
  uwsm is not in Fedora 44, so the sessions without uwsm
  (`chora-session`) are the fallback.
- The tiling flavor: `chora-tiling` with waybar, fuzzel, `chora-notify`,
  swaybg, swaylock, swayidle and kanshi (D51).
- Input device settings through the API: tap, acceleration, natural
  scroll, key repeat. A view sets them, so the core reads no file (D35).
- Output hotplug, suspend and resume, lid switch, and the VT switch on the
  reference hardware.
- Screen sharing through `xdg-desktop-portal-wlr`, and X11 apps through
  `xwayland-satellite`.
- The install from the release RPM, layered on secureblue (D10, D14).
- The stability bugs #14, #31, #32, #50, #57 and #60.
- From the renderer: the watchdog in its own thread with a heartbeat of
  the main loop (D23, #89).

Gate:

1. The user works 10 working days in a row only in chora on the reference
   hardware. `coredumpctl list chora` shows no entry, and the log shows no
   emergency reset that the user did not start.
2. A shader node with an endless loop runs on llvmpipe in CI. The watchdog
   thread logs the stall within 6 s. The log line names the action, and a
   test checks it.
3. A main loop that blocks for 5 s triggers the watchdog. A test with a
   debug hook checks it.
4. A checklist on the reference hardware passes, with the log of each
   step. An external monitor goes in and out 10 times, and the laptop
   suspends and resumes 10 times. The user closes and opens the lid,
   switches the VT, and locks and unlocks the session. A screen share in a
   browser and an X11 app work.
5. The `vkms` job covers hotplug of a second output.
6. A view sets tap and key repeat, and a test shows that the core applies
   them.
7. CI runs the CI scripts of the earlier gates again. The user runs the
   hardware checks again on the reference hardware, with a log, except the
   daily-use checks (0.9 gate 1).
8. chora installs from the release RPM, layered on secureblue with
   `rpm-ostree`, and starts as a uwsm session with the tiling flavor. The
   log of the reference hardware shows both steps.

## 0.10: Renderer

**Goal:** the core renders only what changed, draws the full 4x4 model,
and drives plugins with the frame clock (D17, D24).

Scope:

- A retained scene: each node keeps its world transform, its bounds and
  its render resources. Integer handles replace string keys inside the
  renderer.
- A scene renderer of chora on GLES 3. It draws each node as a quad with
  its full matrix. Rounded corners, borders and clips come from signed
  distance fields in the same pass.
- A layer renders offscreen only for group opacity, effects or an explicit
  `cache`. A layer keeps its texture until its subtree changes. Textures
  have mipmaps, and their resolution follows the size on screen.
- A redraw state machine per output. Without damage, the output renders
  nothing and the loop sleeps. A fullscreen surface without effects goes
  to direct scanout.
- Frame events with the predicted presentation time for subscribed
  plugins (D28). Animations run on the same clock. They interpolate
  translation, rotation and scale apart, run per property, and support
  springs.
- Transactions on disjoint surfaces do not wait for each other (D22).
- A render thread (#35).
- Shader compile and capture encode run on worker threads, as the image
  decode does.
- Debug counters for rendered frames and texture allocations, readable
  through the API.
- fd passing for images and captures over the IPC socket (D54).
- A measurement of the plugin round trip at 120 Hz decides on a private
  Wayland protocol for plugins (D54).
- The bugs of the render quality: #34, #36, #37, #38, #46, #47, #48, #74,
  #75, #76, #78 and #79.
- The portal onto a real output (D70), and the new-window target by
  activation token (D72). The space (D75) and the virtual outputs (D69) are
  built.

Gate:

1. A static scene with rounded windows, a clipped group and a blurred
   panel renders 0 frames in 10 s of idle time. A counter of the core
   shows it, in CI and on the reference hardware.
2. On the reference hardware at the refresh rate of the internal panel:
   four windows with blur and rounded corners and a 300 ms transition.
   `presentation-time` shows 99 percent of the frames on time over 60 s.
3. A node with rotation and no size renders. A camera with zoom 2 keeps
   text sharp: a pixel test against a reference capture passes.
4. A size animation of a layer over 2 s allocates no new texture after the
   first frame. A counter of the texture pool shows it.
5. A client that delays its commit for 150 ms delays no transaction of
   another client. A unit test checks it.
6. A test client runs the wobbly window and magic lamp code of
   `chora-kit` on frame events. At 60 Hz and at 120 Hz in CI, 99 percent of
   its frames are on time over 30 s.
7. The decision on the plugin protocol is in the decision log, with the
   measurement.
8. CI runs the CI scripts of the earlier gates again. The user runs the
   hardware checks again on the reference hardware, with a log, except the
   daily-use checks (0.9 gate 1).
9. The checks of the space hold. Tests check each one:
   - The emergency reset removes all virtual outputs and puts every window
     on a real output.
   - A client of a client socket cannot create a virtual output or set
     `forward`. Forwarding stops while the session is locked.
   - A window that only a node texture or a virtual output shows keeps its
     frame callbacks, so its pane does not freeze.

## 1.0: Stable API

**Goal:** the API is version 1 and stays compatible until 2.0.

Scope:

- The protocol version 1: a JSON schema of all methods, events and errors
  in the repository, generated from `chora-scene`. A CI job fails on a
  change of the schema without a change of the protocol version.
- The reference documentation comes from the schema. A test checks every
  example of the documentation against it.
- A client socket (D33) moves the keyboard focus only after a press of
  the user. The window manager that owns a surface, and requests through
  `node.requested`, stay exempt (#102).
- A failed grab names the client that holds the binding (#63).
- Packages through COPR with Packit and subpackages per plugin (D49). The
  release keeps its assets.
- The image of `secureblue-images` installs chora from COPR.
- A final review loop over the whole code base until a round finds
  nothing that matters (D47).
- All plugins of the core repository use the protocol version 1.
- The methods and properties of the space (`output.add`, `forward`, the
  output texture source, `animate`) are marked stable or experimental
  before the schema is frozen.

Gate:

1. The user works 30 days with the release candidate as the daily
   session. `coredumpctl list chora` shows no entry.
2. No open issue has the label `severity:high`.
3. The last review round leaves no open finding of high or medium
   severity.
4. The schema job and the documentation test are green.
5. Every plugin of the core repository uses protocol version 1, and a CI
   job checks it.
6. The secureblue image builds with chora from COPR. `rpm-ostree upgrade`
   on the reference hardware updates chora, and the login screen offers the
   session.
7. CI runs the CI scripts of the earlier gates again. The user runs the
   hardware checks again on the reference hardware, with a log, except the
   daily-use checks (0.9 gate 1, 1.0 gate 1).

## Track: XP showroom

The showroom lives in the core repository (D39) and moves to
`chora-desktop/chora-xp` with the split after 1.0 (D36). It shows
the effects of the scene and serves as their test.

- The showroom has no release per milestone. `tests/xp.sh` runs in the CI
  of the core.
- The XP split below changes its structure (D73).

## Track: voice pipeline

The voice pipeline lives in `services/voice/` of the core repository and
moves to `chora-desktop/chora-voice` with the split after 1.0. It started with
milestone 0.6 (D53). The models run as Quadlet units on the reference hardware:
speech to text, a language model and text to speech, served by
[Gufo](https://github.com/gufo-org/gufo).

| Milestone | Goal | Gate | Needs from the core |
|-----------|------|------|---------------------|
| V1 Pipeline | speech in, an answer as speech out, with barge-in | median 1.0 s or less from the end of speech to the first audio, over 20 German utterances | nothing |
| V2 Control | the voice agent drives chora through MCP | "move the terminal to the right" works in 18 of 20 tries | 0.7 (read model, text injection) |
| V3 Views | a morning view and task views | "show my tasks for today" opens a view with the tasks of an MCP source; "open a view for the first task" opens a view with two surfaces | 0.7 |

## Track: XP split

`chora-xp` splits into neutral blocks and the XP gimmick (D73). The track
runs during Gate 1, by subagents, and changes plugins only. It does not
touch `chora-tiling`. `tests/xp.sh` and the battle workflows stay green
after each step. The design is in [Split of chora-xp](xp-split.md).

Done: X1 design, X2 notifications and assistant, X3 desktop and X4 panel.
Of X5, the frame of the windows is a library, and of X6, the
pass-through of `update` requests.

| Step | Goal | Size | Check |
|------|------|------|-------|
| X5 Seam | inside `chora-xp`, the window logic knows no Luna and reads the sizes of the frame from the look (D121) | L | the logic passes its tests with frames that XP never had |
| X6 Kit pass-through | a function of `chora-kit` passes `animate` requests (D58) through for every window manager | S | a request of an effects plugin reaches a window of `chora-tiling` and of `chora-xp` |
| X7 Gimmick | the XP folders, the dialogs of D63 and the paperclip look on top of the blocks | M | `tests/xp.sh` passes; a flavor without the gimmick shows a plain desktop in a capture |

A crate gets its first real user with the first block that moves. No
crate stays unused (D73).

## Track: construct

`chora-construct` is a spatial flavor and overlay: a light, foggy space,
where programs, plugins, window managers, desktops and agent prompts float
as panes (D66, D67). It grows from the loader prototype in
`examples/loader/`.

Done: K1 the space, K2a panes and construct files, the window list and the
give rows of K2b, the voice tools of K3, the use and navigate modes of K4,
K5 direct input in tilted panes, K7 window managers in panes, the cylinder
of K9 and K11 the cube.

| Step | Open | Size | Check |
|------|------|------|-------|
| K2b More panes | GNOME and prompt panes | M | four panes of the four kinds show live within 10 s after the start |
| K3 Live | level of detail, prompt panes with ACP agents | L | 8 live panes at 60 fps for 60 s; "build me a snake game in a new pane" by voice shows the game running |
| K4 Modes | pane resize in width and height by a corner drag; `construct.load` without a name and one key to enter and leave from any flavor | S | a corner drag changes width and height |
| K6 Desktop pane | load the construct from a running tiling, xp or mc session; the session shows live in a pane; a fly-in at 1:1 leaves the construct; needs the portal (D70) | M | a tiling session shows live in a pane; fly in and back |
| K8 Drop to give | drag a window from one WM pane to another; a preview shows the target; the hand-over happens on release | S | one window moves from the xp pane to the tiling pane and back |
| K9 Wall and slider | geometries (D76): a wall is the ring of the cylinder with a flat radius; a slider is a strip of panes the user scrolls along and moves into; each pane is a window, a window manager or a desktop | M | five panes scroll; one pane is removed; the user enters and leaves |
| K10 Foreign desktops | GNOME, KDE or an X11 window manager as a nested session pane with direct input (D74); it uses the keymap of the host until #12 | S | a GNOME session shows in a pane and takes typed text |

What the open steps must hold:

- **Prompt pane.** It has the live result and a strip with the prompt, the
  state of the agent and its last message. The person types in the strip or
  speaks. Each prompt pane has one ACP agent in the sandbox container
  (`agent-sandbox.sh`), with its own project directory under a construct
  folder, no host home and no host network beyond `ai-net`. When the agent
  changes the program, the pane restarts it and keeps its pose, and the run
  before shows until the new one draws its first frame. A permission question
  shows in the strip and takes an answer by voice or click.
- **Level of detail.** Up to 8 live panes run at 60 fps at output scale 1 and
  1.5. A pane that is far away or behind the camera freezes with its last
  frame. Panes in the far fog render at a smaller size. The construct keeps
  its panes under the layer budget of the core.
- **Panorama.** One space on several outputs: each output shows its own view
  direction, side by side as one wide field of view. Today the space is on
  the output in use, and each other one shows the same room from its own place.

Not planned before 1.0: several users or remote panes, VR or head tracking,
and physics.

**Gate 2:** after K8 to K10, the user works some days in the construct
with tiling and xp panes. Only then the space counts as equal to 2D work.
Gate 1 covers the space only as it is at that time.

## After 1.0

- The organization `chora-desktop` (D36). The core repository moves
  there, and `main` accepts pull requests only (D47). The plugins, the
  flavors and the voice pipeline move into one repository beside it
  ([The cut](project-structure.md#the-cut), D95).
- A launcher as a small plugin that window managers share (D51). The
  panel and the notifications come from the XP split. Until then, shared
  code lives in `chora-kit`.
- The construct layouts move to plugins of their own, if the construct has
  grown too large (D67).
- Conformance tests with wlcs.
