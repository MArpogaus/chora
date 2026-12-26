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
  transactions, focus and grants in process, without a backend. The tty
  backend has no tests. One pixel test renders in process on the headless
  backend. Pixel tests in a headless sway check the behavior.

## Estimates

The estimates count the lines of Rust that a milestone adds or changes.
They also count the hours of agent work and the hours of hands-on work of
the user. The calendar time includes the gate. Agent hours include the
tests and the review rounds.

The basis is this repository: about 26,000 lines of Rust in 54 hours of
calendar time. A rework of existing code costs more than new code. The
table uses about 140 to 200 lines per agent hour for 0.6, 0.7 and
0.10. The milestones 0.9 and 1.0 have hardware work and use about 80 to
125.

The user uses chora as the daily session from milestone 0.9. The gates
of 0.9 and 1.0 measure that use, so they set the calendar time.

| Milestone | Rust lines | Agent hours | User hours | Calendar |
|-----------|-----------:|------------:|-----------:|---------:|
| 0.6 Foundation | 2,500 | 14 to 18 | 3 | 1 week |
| 0.7 Identity, processes and read model basics | 3,000 | 16 to 20 | 3 | 1 to 2 weeks |
| 0.8 Lean plugins and the agent API | open | open | open | open |
| 0.9 Daily driver | 2,500 | 20 to 30 | 8 plus daily use | 3 weeks |
| 0.10 Renderer (plus the space, see below) | 7,000 | 40 to 50 | 6 | 3 weeks |
| 1.0 Stable API | 1,500 | 12 to 16 | 4 plus daily use | 5 to 6 weeks |
| **Total without 0.8** | **16,500** | **102 to 134** | **24** | **13 to 15 weeks** |

The renderer has the largest risk. A fault on real hardware in 0.10 can
add one to two weeks. The row holds the renderer only. The space is
not in the table. The owner decided to build it now (D75), in the seven
steps of the 0.10 section, about 3,000 lines. The portal, output
textures and virtual outputs follow later and are not counted.

## 0.6: Foundation

Released as `v0.6.0` on 2026-10-19 without the gate checks 1, 2 and 5.
These checks moved to the gate of 0.7. Check 1 then moved to the time
after 1.0, with the organization (D36).

The organization and the protected `main` moved to after 1.0 (D36, D47).

**Goal:** the project works with gates in the GitHub organization
`chora-desktop`. Unit tests check the core in process.

Scope:

- The organization `chora-desktop` with the core repository (D36). The
  split of the plugins into repositories of their own is postponed past
  0.6; the plugins build with the core.
- `camera.release` on the admin socket: the administrator takes the
  camera of an output from its owner, live or gone.
- One socket directory per client: `$XDG_RUNTIME_DIR/chora/clients/NAME/`
  with `ipc.sock` and a Wayland socket `wayland.sock` (D33, D40). The
  socket fixes the name of its clients. `choractl clients up` applies a
  `clients.yaml`. The emergency reset removes the client sockets. An
  example Quadlet unit in `dist/` shows an agent container that mounts
  its client directory.
- The `ipc.sock` of a client socket narrows the scene: its connections see
  and change only their own nodes and windows. They set no camera, use
  no `screen:*` parent, and use `focus_node` only after a press.
- The capability `input.grab-any` allows grabs without Ctrl, Alt or Super
  (D45).
- `surface.created` carries the pid and the activation token.
- An unknown event name in `events.subscribe` is an error.
- The git flow of D47 in every repository: a protected `main`, releases
  from a merge commit and an annotated tag.
- The release workflow starts from a tag and needs a green CI run of the
  same commit.
- A pinned Rust toolchain in `rust-toolchain.toml`, a job for the minimum
  Rust version, and container images pinned by digest.
- The core as a library and a binary (D48). IPC dispatch, the transaction
  queue, focus and grants run in unit tests with a fake clock.
- A headless test backend that renders with GLES on the software driver
  of Mesa in process, for pixel tests in Rust. GLES checks the same render
  path as the screen.
- A smoke test in a VM with `vkms` in CI (D11). chora starts on the tty
  backend and shows a foot window. A capture shows its pixels.
- The reference documentation stays with the code of the core; the
  website repository follows with the split (D36).

Gate:

1. The organization `chora-desktop` and the core repository exist, and
   `main` accepts pull requests only.
2. A test release `v0.6.0-rc.1` comes from a tag on a merge commit. A
   tag on a commit with red CI starts no release.
3. `cargo test` runs at least 40 unit tests of the core crate for IPC,
   transactions, focus and grants, without a compositor.
4. One pixel test runs in process on the headless backend.
5. The `vkms` job is green in 10 runs in a row.
6. `tests/nested.sh`, `tests/agent.sh` and `tests/xp.sh` are green in CI.
7. `rust-toolchain.toml` pins the toolchain, and the job for the minimum
   Rust version is green.
8. Every container image in the workflows has a digest.

## 0.7: Identity, processes and the basics of the read model

The release candidate `v0.7.0-rc.3` is tagged. No check of the 0.7 gate is
open.

**Goal:** a client cannot take another name or give itself capabilities,
the core starts no programs, and an agent can see focus and geometry
without guessing. An agent can ask the window manager for changes, and it
can label what it shows.

Scope:

- The client socket also fixes the capabilities of its clients: the
  socket decides which methods a connection may use (D33).
- A versioned `hello` with the protocol version and the features of both
  sides (D29). Until then `hello` answers with the version of the build,
  and the client library warns on a mismatch.
- Stable error codes: one code for each kind of failure. The error data
  already names the failed command.
- The core starts no program except its startup command (D42).
- Focus in queries: the surface and the node that have the keyboard.
- Queries return the screen rectangle of a node on each output.
- `choractl wait SELECTOR` returns when a node matches, or fails after a
  timeout.
- `input.inject` keeps a button down across requests with `hold`, so that
  a drag can span several requests. A dry run checks a batch without
  applying it.
- `chora-tiling` exports methods for tags, focus and moves. `chora-xp`
  exports methods for the start menu, minimize, restore and Restart.
- JSON filters next to the selector strings (D32). They can match focus
  and visibility.
- `events.subscribe` starts with a snapshot of the state, and every event
  has a sequence number `seq`.
- `input.inject` takes a node and a point inside it.
- A client that does not own a node can request a change: focus, move,
  resize or close. The core sends the request to the owner as the event
  `node.requested`, and the owner decides (D31). `chora-tiling` handles
  the requests.
- Plugin methods carry a description and a JSON schema. `choractl mcp`
  makes one tool from each method (D34).
- `choractl mcp` uses rmcp, answers requests in parallel and supports
  cancellation.
- Text injection commits a text into the text input of the focused
  surface, also characters that the current keymap does not have.
- A visible indicator while a client injects input, and a binding of the
  safety layer that revokes the capabilities of all clients (D23).
- The text node on cosmic-text (D18).
- Small fixes from the battle test: compact JSON from `choractl run`,
  a clear error from `clients create` for a taken name,
  `chora-probe --exit-on-close`, and `tests/ipc-bench.sh` on the headless
  session.

Gate:

1. Moved to the time after 1.0: the organization and the protected
   `main` (D36).
2. A test release `v0.7.0-rc.1` comes from a tag on a merge commit. A
   tag on a commit with red CI starts no release (from 0.6).
3. The `vkms` job is green in 10 runs in a row (from 0.6).
4. A Podman container that mounts only `clients/agent/` queries the scene
   and draws a node. Its `grants.set` and its `hello` with another name
   fail. A CI job checks this.
5. Moved to the gate of 0.8: the Quadlet unit after a restart of chora.
6. A client with `input.grab-any` grabs F13 and a letter key. A client
   without it gets the error code for a missing capability.
7. The core has no code that forks a process except the startup command.
8. Without a user manager, `choractl run foot` starts foot directly, and
   the `surface.created` event of its window carries the activation token.
   The case with a user manager moved to the gate of 0.8.
9. Each error code of the API has a test that provokes it.
10. The battle workflows in `tests/battle/` pass with `choractl wait`, the
    focus and the rectangles of queries and the plugin methods, without
    pixel clicks.

The scripts `tests/gate-0.8-N.sh` below are checks of the 0.7 gate. They
check the delivered scope. The scripts keep their own numbers, which
differ from the numbered 0.7 checks:

- `tests/gate-0.8-1.sh`: An MCP client in CI calls the tools to focus the
  second terminal and to request a move to the right. `chora-tiling`
  performs both, and a capture shows them.
- `tests/gate-0.8-2.sh`: Under a camera with pan and zoom, a click on a node
  through the MCP tools hits that node in 20 of 20 tries.
- `tests/gate-0.8-3.sh`: `wait_events` returns while another tool call runs,
  and a cancelled call ends within 100 ms.
- `tests/gate-0.8-4.sh`: Injected text `Grüße äöüß` appears unchanged in
  foot on a US layout. A CI job checks this.
- `tests/gate-0.8-5.sh`: A subscription that starts during a transaction
  misses no event and sees no event twice: a test with 1,000 transactions
  checks the sequence numbers.
- `tests/gate-0.8-6.sh`: The tool list of `choractl mcp` matches the
  exported methods of the plugins after each `methods.export`.
- `tests/gate-0.8-7.sh`: A capture shows the indicator while a client
  injects input.
- `tests/gate-0.8-8.sh`: A test shows that the revoke binding removes the
  capabilities of all clients.
- `tests/gate-0.8-9.sh`: A text node shows `Grüße 你好 🙂` with fallback fonts,
  and a pixel test against a reference capture passes.
- `tests/gate-0.8-10.sh`: A user client puts a text node under
  `screen:NAME`, a capture through an MCP client shows it, and a create
  under `screen:*` of the confined MCP client is refused.

## 0.8: Lean plugins and the agent API

**Goal:** lean plugins on a shared runtime, and the agent API gaps.

Scope:

- `chora-xp` draws no programs into the scene (D63). The Explorer, the
  folder windows, file Properties and the Delete confirmation leave the
  plugin. The git tag `archive/xp-scene-programs` keeps this code.
- `chora-xp` keeps the dialogs of the XP shell, pixel-perfect (D63): Log
  Off, Turn Off, Display Properties, Taskbar and Start Menu Properties,
  Date and Time Properties and the Control Panel. The buttons of Log
  Off and Turn Off run the commands of the settings.
- A shared plugin runtime in `chora-kit`: the reconnect loop, the startup
  with `output.list`, `events.subscribe` and `methods.export`, grabs, the
  export and dispatch of methods, and the `--output` filter. Claims and
  the resume from `meta` go into the runtime only where both plugins use
  them in the same way.
- The settings interface of D62 for both plugins: `settings.get` and
  `settings.set` through the runtime, with a schema in `methods.export`,
  and the YAML file of the plugin.
- `chora-tiling` is the lean reference window manager on the runtime.
  Its default style for new windows is a setting (#99).
- `chora-xp` moves onto the runtime and the settings. The settings file
  replaces most of its command-line flags;
  [Configuration](configuration.md#the-xp-flavor) lists the others. Its
  dialogs change the settings with `settings.set`.
- The start menu and double clicks of `chora-xp` start installed
  programs. My Documents, My Computer, folder icons and the Recycle Bin
  open the file manager of the settings, by default Thunar.
- `chora-xp` keeps the XP look: frames, taskbar, start menu, the XP
  notification balloons, wallpaper, sounds and the cube (D39).
- The action `update` of `node.requested` changes opacity, effects and
  `meta` of a node through its owner (D58). The window manager keeps the
  change across layouts (#97).
- The answer of `scene.apply` carries `warnings` (D59): a surface attached
  under a group with `input: pass` (#98), and a layer whose subtree needs more
  pixels than the budget of every output (#100).
- `docs/api.md` tells agents to remove their own old nodes after a
  restart (D61).
- Bugs of `choractl mcp`: #53, #54 and #56.
- The hardware checks 5 and 8 of the 0.7 gate.

The work removes the XP programs first, then extracts the runtime and
the settings from `chora-tiling`, and then ports `chora-xp` to both.

Gate:

1. No plugin crate (`chora-tiling`, `chora-xp`) has a reconnect loop or
   calls `methods.export`, `output.list` or `events.subscribe`. CI checks
   this with a grep over `plugins/`. The battle workflows in
   `tests/battle/` and `tests/xp.sh` pass.
2. The program modules of `chora-xp` are gone: `explorer.rs`,
   `explorer/view.rs`, `folder.rs`, `wm/explorers.rs`, `properties.rs`
   and `confirm.rs`. The tag `archive/xp-scene-programs` exists.
3. The start menu of `chora-xp` starts the file manager of its settings,
   and the `surface.created` event of its window carries the activation
   token. The check runs in CI in the e2e container, without a user
   manager. The container installs Thunar from Fedora 44 as the file
   manager.
4. `choractl` sets a setting of `chora-xp`, for example the wallpaper,
   with `settings.set` (D62). A capture shows the change at once. After a
   restart of the plugin, the YAML file holds the value. A wrong value
   gets an error. A CI job checks this.
5. A client sets the opacity of a tiling window to 0.5 with the action
   `update` of `node.requested` (D58). After a relayout, a query or a
   capture in CI shows the opacity 0.5.
6. `settings.set` changes the default style of `chora-tiling`, and a new
   window gets this style (#99). A CI job checks this.
7. `scene.apply` answers with a warning code for a surface attached under
   a group with `input: pass` (D59). It also answers with a warning code
   for a layer whose subtree (the layer and every layer under it) needs
   more pixels than the budget of every output (#100). Unit tests check
   both.
8. #53, #54 and #56 each have a test (D48).
9. A Quadlet unit from `dist/` connects through its client directory
   after a restart of chora, without a change to the unit. The user runs
   this check on the reference hardware, with a log.
10. With a user manager, `choractl run foot` starts foot in a transient
    systemd unit of its own, and the `surface.created` event of its window
    carries the activation token. The user runs this check on the
    reference hardware, with a log.
11. CI runs the CI scripts of the earlier gates again. The user runs the
    hardware checks again on the reference hardware, with a log.

## 0.9: Daily driver

**Goal:** the user works in chora every day on the reference hardware
(D60).

The milestone has three stages: `v0.9.0-rc.3`, Gate 1 and the tag
`v0.9.0`.

**rc.3:** the fixes of review round 4 are in, and no finding of high or
medium severity is open. The tag `v0.9.0-rc.3` comes from a merge commit
with green CI.

**Gate 1:** the user works 10 working days only in chora, in any of the
four looks (D51). The daily session runs the release candidate and takes
only bug fixes. A crash or an emergency reset that the user did
not start resets the count; the fix goes into rc.4. The rc.4 fixes include
the pointer rule for new windows (D72).

**`v0.9.0`:** the tag follows when Gate 1 and every other check of the
gate hold. Core work opens again.

Scope:

- The session starts through uwsm (D50). A flavor is a systemd target.
  uwsm is not in Fedora 44, so the sessions without uwsm
  (`chora-session`) are the fallback.
- The tiling flavor: `chora-tiling` with waybar, fuzzel, mako, swaybg,
  swaylock, swayidle and kanshi (D51).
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
- The space (D75), in seven steps, each with tests on the headless
  backend and the 2D guard: 0, render counters and tests of the 2D path;
  1, glam inside `Transform` and rotations that turn in `animate` (#83,
  #78); 2, planes outside a context with exact hits and content sizes
  (#48); 3, the `perspective` context with sorting and splitting of
  planes and the ray hit; 4, popups and drags in a context; 5, the cost
  of planes (damage per layer, texture steps by projected size, the order
  cache, `tests/3d-bench.sh`) and the `scale` uniform (#79); 6, 2D sampling (#76). The portal (D70), output
  textures and virtual outputs (D69) follow later.
  The new-window target by activation token (D72).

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
after each step.

| Step | Goal | Size | Check |
|------|------|------|-------|
| X1 Design | a short design document and the skeleton of the first two crates; the asset folder of a block (D73) | S | the document is in `docs/`; the skeleton builds |
| X2 Notify and assistant | `chora-draw`, the library that the blocks share, and notifications and the assistant (paperclip look stays with the gimmick) as plugins of their own | S | `tests/xp.sh` passes with both as separate units |
| X3 Desktop | wallpaper, icons and context menu as a plugin | M | a capture shows the wallpaper from the neutral folder |
| X4 Panel | taskbar, start menu, clock and tray as a plugin | L | the start menu starts a program; the task list shows its window |
| X5 Stack | the plain stacking window manager, with a neutral frame | L | windows move, resize and switch with Alt+Tab |
| X6 Kit pass-through | a function of `chora-kit` passes `update` and `animate` requests (D58) through for every window manager | S | a request of an effects plugin reaches a window of `chora-tiling` and of `chora-stack` |
| X7 Gimmick | the XP folders, the dialogs of D63 and the paperclip look on top of the blocks | M | `tests/xp.sh` passes; a flavor without the gimmick shows a plain desktop in a capture |

A crate gets its first real user with the first block that moves. No
crate stays unused (D73).

## Track: construct

`chora-construct` is a spatial flavor and overlay: a light, foggy space,
where programs, plugins, window managers, desktops and agent prompts float
as panes (D66, D67). It grows from the loader prototype in
`examples/loader/`. The requirements are in
`plans/construct-requirements.md`. Steps up to K4 are plugin only and run
beside Gate 1. Steps from K5 need the 3D steps 0 to 6 of the 0.10
section (D75). They give a plane with a 3D camera, a ray hit to a
tilted pane, a popup in a tilted pane and 8 panes with live content. The
portal, output textures and virtual outputs (K6, K7, K11) follow later
(D69, D70).

| Step | Goal | Size | Needs | Check |
|------|------|------|-------|-------|
| K1 Space | walk on a leash in the light, foggy space, fly in and out of program panes (done) | done | none | a terminal pane takes typed text after a fly-in, pixel-sharp at 1:1 |
| K2a Panes | program and plugin panes, constructs as files, overlay (done) | done | none | a program pane and a plugin pane show live within 10 s after the start |
| K2b More panes | GNOME and prompt panes | M | none | four panes of the four kinds show live within 10 s after the start |
| K3 Live | LOD, voice tools, prompt panes with ACP agents | L | none | 8 live panes at 60 fps for 60 s; "build me a snake game in a new pane" by voice shows the game running |
| K4 Modes | use and navigate mode with one toggle key; pane resize in width and height; panes obey `update` and `animate` requests; `construct.load` without a name and one key to enter and leave from any flavor | M | none | in use mode a click on a pane does not move the view; a corner drag changes width and height |
| K5 Direct input | pointer and keyboard in tilted panes without a fly-in | S | 3D steps 2 and 3 (hit test, ray hit); step 4 (popups) | a click on a tilted terminal pane focuses it and types, in 20 of 20 tries |
| K6 Desktop pane | load the construct from a running tiling, xp or mc session; the session shows live in a pane; a fly-in at 1:1 leaves the construct | M | 3D step 5 (live panes), portal plan | a tiling session shows live in a pane; fly in and back |
| K7 WM panes | the construct starts a window manager on a virtual output and shows it as a pane; several panes with different window managers; the parent fallback: when a window manager ends, its windows go back to the one that gave them (D55) | M | K6, virtual outputs plan | xp and tiling run in two panes; a window opened in the xp pane lands in xp; a killed child returns its windows |
| K8 Drop to give | drag a window from one WM pane to another; a preview shows the target; the hand-over happens on release | S | K7 | one window moves from the xp pane to the tiling pane and back |
| K9 Cylinder, wall and slider | geometries (D76): panes on the inner side of a ring, scrolled by the user; a wall is the same ring with a flat radius; a slider is a strip of panes the user scrolls along and moves into; each pane is a window, a window manager or a desktop | M | K7 | five panes scroll; one pane is removed; the user enters and leaves |
| K10 Foreign desktops | GNOME, KDE or an X11 window manager as a nested session pane with direct input (D74) | S | K5 | a GNOME session shows in a pane and takes typed text |
| K11 Cube | a group layout: the cube is `chora-xp` on four virtual outputs, one per face, with the construct as its horizon | M | K7, X7, virtual outputs plan | the cube shows four live desktops; a window moves between faces |

**Gate 2:** after K7 to K11, the user works some days in the construct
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
