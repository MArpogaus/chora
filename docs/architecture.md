# Architecture

!!! note "Current state"
    This page describes the implementation. The [Roadmap](roadmap.md) lists
    the planned changes, and the [Decisions](decisions.md) give the reasons.

## Overview

```mermaid
flowchart TB
    subgraph core["chora (Rust, Smithay)"]
        protocols["Wayland protocols"]
        backends["Backends: DRM/KMS and libinput, winit for development, headless for tests"]
        scene["Scene: group, surface, rect, image, shader, text"]
        render["Renderer: GLES and GLSL shaders"]
        input["Input router"]
        ipc["IPC socket: JSON-RPC"]
        safety["Safety layer"]
    end
    clients["Wayland clients: apps, Quickshell, waybar, browsers"] <--> protocols
    plugins["Plugins: WM, layouts, keybindings"] <--> ipc
    choractl["choractl: CLI and MCP bridge"] <--> ipc
    services["Services in containers"] <--> ipc
    agents["Agents: MCP clients"] <--> choractl
    services -.-> clients
    plugins -.-> clients
```

The core has one language: **commands** and **events** (see [API](api.md)).
Plugins, `choractl`, services and agents all use it. Nothing outside the core
changes the scene in another way.

Plugins are separate processes (D28). A plugin can also be a Wayland client,
for example to draw window decorations as its own surfaces.

The plugin runtime in `chora-kit` (`runtime.rs`) does what every plugin
repeats. It connects with `resume`, subscribes to the events and exports
the methods of the plugin, before the plugin builds its scene, or after
it with `connect` and `announce`. It grabs
the bindings, answers the method calls and drops the events of outputs
that `--output` leaves to other window managers. It answers
`settings.get`, `settings.set` and `settings.reload` of a plugin with
settings (D62): it checks a change, the plugin applies it, and then the
runtime saves the YAML file of the plugin. When the core closes
the connection, for example at the emergency reset, it connects again
after 500 ms. It gives up when only failures follow for 30 s. The plugin keeps
its claim and its restart from `meta`, because each plugin rebuilds
different things. `chora-tiling` runs on the runtime with `serve`.
`chora-xp` runs its own loop with a timeout for the clock and the frames
of its effects, and hands each event to `dispatch`. It announces itself
after its scene: the removal of the root group of a restart detaches its
windows, and these events would make new windows of them.

## Components

### Core

The compositor binary `chora`. Its tasks, and nothing more:

- Wayland protocol handling and the client lifecycle, through Smithay.
- Backends: DRM/KMS and libinput on real hardware, through libseat. A winit
  window for development inside another compositor. chora uses winit when
  `WAYLAND_DISPLAY` or `DISPLAY` is set, and the hardware otherwise. On
  hardware it draws the cursor of the xcursor theme in `XCURSOR_THEME`.
  `chora --headless 1280x800` runs on virtual outputs for tests and agents:
  the software renderer of Mesa draws each output into a texture at up to 60 Hz,
  with damage, and input comes only from `input.inject`. It needs no host
  display, GPU or seat.
- The scene. The core renders it for each output.
- Rest. A round of an output looks for damage and draws a frame when there is
  some. Each wake of the event loop that is not the clock of the frames gives
  every output rounds, and after three in a row without damage an output
  rests. An animation that changes something and a frame that failed keep the
  rounds going. The loop wakes once a second in any case, so a change that no
  wake told shows a second late at most. `CHORA_SLEEP=0` in the environment
  of the core gives every output a round for each frame, as before.
- Input routing (see below).
- The IPC socket.
- The safety layer (see below).
- The startup command: `chora -- <command>` runs one command with
  `WAYLAND_DISPLAY` and `CHORA_SOCKET` set. The command does not get the
  variables that reach a host compositor, for example `WAYLAND_SOCKET` and
  `SWAYSOCK`. Without a command, the core shows a black screen. When the
  command fails while no window is open and no client said hello since
  the core started, the core logs an error and exits with a failure. So a
  window manager that cannot start leaves no black screen. A window
  manager that said hello and then crashes leaves the core running.

A reset of the GPU takes the GL context of the core. On a TTY the context
tells it, and the next frame makes a new renderer and draws the scene again
from the buffers of the clients. A program whose own context went with the
reset has to draw again itself.

The core places popups, subsurfaces and layer surfaces itself, because the
protocols define their position. Smithay's `PopupManager` and `LayerMap` do
this work. Layer surfaces, for example panels and launchers, sit in the
coordinates of their output, outside its camera, so a panel stays in place
when a plugin pans the scene. The background and bottom layers are below the
scene, the top and overlay layers above it. A popup shows above the scene
also when its panel is below, so the calendar of a panel that a full-screen
window may cover stays in sight. A panel reserves an exclusive
zone, and an IPC client reserves space with `output.reserve`; the rest of
the output is its **work area**. A layer surface that names no output shows
where the person works: after a key on the output with the keyboard, after
a click on the output under the pointer. Only toplevels wait for
a plugin: the core creates a detached surface node and sends
`surface.created`. A plugin decides where the surface appears, or if it
appears at all.

Taskbars see the toplevels through `ext-foreign-toplevel-list` and
`wlr-foreign-toplevel-management`. A handle of the second protocol reports
the title, the application id and the outputs that show the surface. Its
states are `activated` for the surface that plugins focused, and `maximized`
and `fullscreen` from the last configure. The core never reports
`minimized`. The requests of a taskbar, `close` included, go to plugins as
`surface.requested`.

Screenshot tools and screen sharing capture outputs through
`wlr-screencopy`, for example grim, OBS and `xdg-desktop-portal-wlr` (D37).
A frame offers an shm buffer in XRGB8888. The core renders the output into
it as on screen, without the cursor. Frames of both protocols wait for the
next tick, one refresh later: each tick renders each output or toplevel
once for all its frames, and a client has at most four frames waiting, so
that no client can make the core render more than once per refresh and
source. Newer tools use
`ext-image-copy-capture`, which also captures a toplevel of
`ext-foreign-toplevel-list`; the toplevel shows as `screen.capture` shows
its node. Frames of both protocols fail while the session is locked. The renderer writes into shm buffers in `shm.rs`, which
is the one place with `unsafe` code besides the GL calls in `gl.rs`.

### Scene

The scene is a tree of nodes with stable ids. [API](api.md#nodes) lists the
node properties. The order of the children sets the stacking order; the
children of `root` stay sorted by their `order` (background, normal, held,
overlay; lock belongs to the core, D89), and inside one order the clients
order them. The crate
`chora-scene` holds the scene model (see
[Project structure](project-structure.md)).

### Ownership

Each client names itself when it connects. The owner of a node is a client
name, not a connection, so several `choractl` calls share their nodes.

- Only the owner changes or removes a node.
- A detached surface has no owner. The client that attaches it becomes its
  owner.
- A child under a group does not change the group. The child keeps its own
  owner.
- The removal of a group removes its descendants. Surfaces among them become
  detached.
- When the last connection of a name closes, the core removes the nodes of
  that name. Its surfaces become detached. A client that connects with
  `keep_nodes`, for example `choractl`, keeps its nodes. A client that
  connects with `resume` keeps them for a grace time. A restart within
  the grace time gets them back (see [API](api.md#ipc-methods)).

### Cameras

All outputs show one logical scene. Each output has a **camera**: a
transform from scene coordinates to the logical coordinates of the output.
The output scale then gives the pixels.

- The default camera follows the output layout of `wlr-output-management`.
  An output at position (x, y) shows the scene area from (x, y) with the
  logical size of the output. Scene and layout coordinates then agree.
- The `camera` command replaces the default, for example to pan or zoom. A
  camera is a 2D translation of at most 10^7 and a scale from 1/64 to 64.
  It ignores the z axis, so a uniform scale such as `{"scale": 1.5}` works.
  A camera needs an output that is plugged in or was, so no client
  claims an output before it appears. The first client that sets the
  camera of an output owns it. When the owner
  disconnects, the output gets its default camera back, unless the owner
  keeps its nodes with `keep_nodes`, or with `resume` until the end of its
  grace time. The reset restores all default cameras.
- Two outputs side by side get two adjacent default cameras. A window across
  two outputs then needs no special case.

### Output configuration

The core implements `wlr-output-management` (D27), so kanshi and wlr-randr
configure the outputs. Every output of the backend is a head of the
protocol, also while it is off. A head can get a mode, a position, a
transform and a scale, or turn off. The core tests a configuration as a
whole before it applies it. If one part fails, the core changes nothing and
answers `failed`. One output must stay on. When the last monitor that is on
goes away, the core turns on an output that was off. While the lid of a
laptop is closed and a monitor is on, its panel is off, since a closed lid
does not unplug it; the panel lights again when the lid opens. An output
that gets another size, for example by its scale, moves the outputs right of
it and below it along with its edges, unless the configuration names a new
position. After a change, the core places
the layer surfaces again and announces the outputs to plugins (see
[API](api.md#ipc-methods)). On winit, the window decides the mode, and the
output cannot turn off. Headless outputs accept every change; tests add and
remove them with `output.add` and `output.remove`, as monitors that plug in
and out. No backend has adaptive sync.

### Virtual outputs

A client of the main socket adds a **virtual output** with
`output.add(spec, virtual: true)` on every backend (D69). The gates run it on
the headless backend, and `tests/gate-virtual-winit.sh` on winit in a
nested session; the tty backend has no gate. To a window
manager it is an output: it is in `output.list` with `virtual: true` and
its `owner`, and it has a `wl_output`, a mode, a scale, a camera, a work
area, an overlay root and layer surfaces, so a window manager runs on it
with `--output VIRTUAL-1`. To the core it is an output that no screen
shows and no pointer enters. It lives in a list of its own: the pointer
layout, `wlr-output-management`, the lock and the screen copy protocols
never see it. Its scene area lies left of and above all screens.

Its frames go into a texture. A shader node of the owner reads that
texture with the uniform `{"output": NAME}`. Before a screen renders, the
core renders each virtual output that a visible node of its owner reads,
with its damage, once per frame of the fastest screen. An output that
nobody reads renders nothing, and its windows get a frame callback per
second, as hidden windows do. With `forward: true` the node passes the
pointer into the output (D70, see [input flow](#input-flow)): the pointer
is where the node shows it. A press holds the pointer behind its node
until the last button goes up.

A virtual output goes when its owner removes it or ends, after the grace
time of a `resume`, and the emergency reset removes all of them first. Its
layer surfaces close and `output.removed` goes out. A window whose centre
lies in the scene area of that output, as its default camera showed it,
gets 5 s, unless it is hidden or a screen or a new virtual output shows
it.
Then the core takes it from a window manager that left it there: it tells
that one with `surface.detached` and hands the window to the client that
gave it to that window manager, else to another window manager, else it
shows the window on the first screen. The camera of the output does not
decide which windows these are, so no client takes the windows of
another one with it. The core remembers the giver of a window only while
the window manager that got it has it.

### Renderer

The core uses Smithay's GLES renderer through Smithay's own renderer traits.
Custom shaders give blur, rounded corners, shadows, color effects and
transitions. niri shows what this approach can do. An effect is a GLSL ES
fragment shader that a node names; the node becomes a layer, and each
effect is one pass over its texture. The core compiles a shader when a
transaction names it, rejects the transaction on an error, and compiles it
again when the file changes.

Transforms are 4x4 matrices, so 3D effects need no API change. A node with
a size and a mesh, or with a transform that is not a 2D translation with a
positive scale, is a **layer**: the core renders it with its descendants into a
texture of its size, and then draws the texture through the mesh, or a
quad, with the full transform of the node and the camera. The vertices go
to the GPU in homogeneous coordinates, so textures map correctly under
perspective. Wobbly windows move the points of a mesh, in 3D
with a `depth` for each point (`Wobble::new_3d`, a smaller z is nearer), a
magic lamp animates them, and the cube of the construct turns its faces in 3D. A layer has no depth
test: the order of the siblings decides what is in front, and a plugin
hides the faces that turn away. A node with a size, or with a content size
such as a window, an image or a text, whose transform relative to its nearest
layer is not a 2D translation with a positive scale is a **plane**: it draws
through a texture of its size, and pointer input reaches it through the
inverse of its transform, so a rotated window gets the pointer at the point
that it shows.

A group with a size and a `perspective` is a **3D context**. The walk of
the scene composes its projection into the transforms of its descendants,
and the layer and hit lists stop at it. When the core draws a context, it
clips the planes of the context at w = 1/64, splits planes that cross and
sorts the pieces from back to front with the crate `plane-split`, the BSP of
WebRender. A whole plane draws as it would outside a context; a piece draws
the texture of its plane through its part of the quad, and all pieces of a
plane share one texture. The hit test walks the same pieces from the front,
so hit order equals draw order. There is no depth buffer.

The core asks each output for a frame once per refresh. It renders only
when the damage tracker of Smithay reports damage. A layer keeps its
texture and a damage tracker between frames, and draws only what changed
since: a window that commits, a node of its subtree that changes, a new
size or scale. The passes of its shader and effects run again only when
the texture, a node texture, a uniform or the shader file changed, or when
the shader reads `time`. The element of a layer counts as changed only
then or when its shape moves, so a static scene, also one with layers and
a 3D context, renders nothing and reports no damage. A node texture
keeps its own tracker, is keyed by its source and draws only when the
source changes, for all the shader nodes that read it, so a pane and its
mirror share the texture of their window.

A rect with a `backdrop` adds an element right behind its own element
(`backdrop.rs`). The element is a framebuffer effect of Smithay's damage
tracker: when the frame behind it changes, the tracker draws all of its
box behind it, also under opaque elements in front, and calls the
capture of the element before its draw. The capture copies the part of
the target under the box into a texture, halves that with the downsample
of a dual Kawase blur and doubles it back to half the size of the box;
the draw shows the result through the shape of the rect, saturated,
before the rect draws its tint.
The same element works on an output, in a layer texture and for the
planes and pieces of a 3D context, since each draws back to front into
one target. A node texture leaves it out. Before a frame,
`Backdrops::settle` compares the elements behind the box of each
backdrop with those of its last frame, by id, commit, box and alpha, and
by the damage of a changed commit inside the box. Only a change gives
the backdrop a new commit: the damage tracker then redraws its whole box
behind it, and the draw blurs again. A new opacity or uniform of the
glass alone, as in a fade, draws again with the kept blur. Otherwise
nothing draws, so a still screen renders nothing. A view shows at most 8
backdrops; each takes twice its box from the pixel budget of the frame,
and one that does not fit draws its plain tint. On the tty backend a
frame with a backdrop scans out only the cursor, so that every element
behind the backdrop lies in the frame that it copies. The blurs of a view
go when its last frame did not show them, and with the output.

The frames import the buffer of a window lazily, with the damage of all
commits since the last import. A commit imports at once in two cases
(`backend/import.rs`). When a new buffer replaces one whose damage no
renderer has imported yet, the old buffer goes into the texture before
the commit replaces it, so the new buffer brings only its own damage. A
**damage-less attach** keeps the texture as it is and uploads no pixel of
the new buffer. The protocol makes the new buffer the content of the
surface, so this is a deliberate leniency, as in wlroots; foot relies on
it, because it commits its second buffer, which still holds an older
frame, without damage when the picture did not change. A node texture
built later reads the kept texture. The commits of a paused tty session
go into the textures with the first frame after the resume, with the
merged damage of the pause, and a damage-less attach of the pause shows
the attached buffer in full.

A plane renders its texture at the output scale times a power of two,
at most 1, that follows the size of the plane on screen: a far plane
renders fewer pixels, and a camera walk allocates nothing until a plane
crosses a step; a plane keeps its step until its size falls one step
further. The order of a 3D context is computed once for as long as its
planes keep their sizes, transforms and order, and the draw and the hit
test share it. `RenderStats` counts renders, passes, texture allocations
and orders for the tests. There is no direct scanout. Milestone 0.10
replaces this with a renderer of chora (D17, D24).

A text node lays out and draws inside the core. cosmic-text shapes the
text with the system fonts and the fonts of every directory in
`CHORA_FONT_DIRS`. It falls back per character, so CJK and emoji show
without a font choice. A changed prop lays out the node again; a new
output scale rasterizes it again. One cache entry per node holds the
layout size and the raster of each physical scale.

The cost of a frame grows with the number of visible nodes: a node is a
draw call with its own texture, and software GL spends roughly 60 to
140 µs on one. A headless session at 1280x800 on llvmpipe holds about
250 animated nodes at 60 fps; the renderer of 0.10 moves the
ceiling.

### IPC socket

JSON-RPC 2.0, one message per line, on a Unix socket in
`$XDG_RUNTIME_DIR/chora/`. The socket has the name of the Wayland display,
for example `wayland-1.sock`. The core exports the path as `CHORA_SOCKET`.
calloop serves the socket in the event loop of the core, so no thread
handoff is necessary. Events are JSON-RPC notifications on the same
connection.

When a client closes its side of the connection, the core still answers the
requests that arrived, also those of waiting transactions and
`methods.call`. Then it closes the connection.

Limits keep a buggy client from exhausting the core:

| Limit | Value | Effect |
|-------|-------|--------------------|
| connections | 128, 16 per process, the last 8 for processes without one | the core sends an error line and closes the new connection |
| time until `hello` | 5 s | the core closes the connection |
| line length | 1 MiB | the core answers with an error and closes the connection |
| output buffer of a connection | 8 MiB | the core closes the connection; an answer that does not fit becomes an error |
| waiting transactions of a connection | 16 | the core rejects the transaction |
| grabs of a connection | 1024 | the core rejects the `input.grab` |
| exported methods of a connection | 64, each with at most 64 KiB of description and schema | the core rejects the `methods.export` |
| waiting calls of a connection | 64 | the core rejects the `methods.call`, also when the output buffer of the exporter has no room for it |
| nodes other than surfaces | 16,384 | the core rejects the `create` |
| levels of nodes below the root | 64 | the core rejects the `create`, `attach` or `move` |
| cameras | 64 | the core rejects the `camera` |
| `meta` of a node | 32 keys, 1 KiB per key or value, 4 KiB in all | the core rejects the command |
| popups of a Wayland client | 128 at a time | the core closes the new popup at once |
| levels of subsurfaces | 64 | the core ends the client with a protocol error |
| parents of a popup | never the popup itself | the core ends the client with a protocol error |

A plugin can export **methods**, for example `tiling.set_layout`. The core
forwards a method call to the plugin as an event and returns the answer to
the caller. A call without an answer fails after 10 s. An agent then asks
the window manager for a change instead of fighting it (see
[API](api.md#plugin-methods)).

### choractl and the MCP bridge

`choractl` is the CLI for the coordinator. It loads views and starts their
plugins. `choractl mcp` serves the API as MCP tools over stdio, with tools
for whole tasks such as `describe_screen` (see
[API](api.md#mcp-tools)). MCP stays out of the core, so the MCP side can
change without a change to the compositor.

## Transactions

A transaction is a batch of commands. The core applies it as one unit.

Some commands need a client round trip. A resize sends a configure event, and
the client must answer with a new buffer. The core therefore holds the
transaction until all affected clients commit, or until a deadline of 150 ms
passes. Then the core shows all changes in the same frame (D22). Until
then, a commit blocker holds each answer, so no new buffer shows early, at
the old place.

A surface that misses the deadline is late. No transaction waits for it
until it commits a buffer for its newest configure. A hung client
thus delays the queue once, not once per transaction.

A transaction that names an image file waits until a worker thread has
decoded the file, so a large PNG does not stop the event loop. It waits
outside the queue: the transactions of other connections, input and
frames go on, and only the later transactions of the same connection wait
behind it. A file that fails to decode rejects the transaction.

## Frame flow

```mermaid
sequenceDiagram
    participant B as Backend
    participant C as Core
    participant R as Renderer
    B->>C: vblank
    C->>C: apply the transactions that are ready
    C->>C: advance the running animations
    C->>R: render the damaged parts of each camera
    R-->>B: page flip
```

## Input flow

1. libinput sends an event to the core.
2. The safety layer checks its fixed bindings first.
3. The plugins that grabbed the key or the pointer get the event. A plugin
   consumes the event or lets it pass.
4. The focused surface gets each event that no plugin consumed. Pointer
   events go to the topmost node under the cursor that accepts input. The
   inverse of the camera maps the cursor to scene coordinates.
   The pinch, the swipe and the hold of a touchpad go to that surface too;
   no plugin gets them.

Plugins set the focus. The core changes it in three cases only:

- The emergency reset focuses the first surface.
- A click on a surface without an owner focuses it.
- A surface that becomes detached, unmaps or goes away loses the focus.

The core still implements the protocol mechanisms around focus: popup
grabs, the keyboard interactivity of `wlr-layer-shell` and
`ext-session-lock`, the locks and confinements of `pointer-constraints`,
and `text-input` with `input-method`. Activation requests of
`xdg-activation` and of taskbars go to plugins as `surface.requested`,
which says whether the person asked. A window that asks on its own never
gets the keyboard; tiling and xp mark it. A
layer surface that takes the keyboard exclusively, for example a launcher,
has it from its first commit until it goes away, and it closes an open menu.
A layer surface whose client has no `wl_keyboard` takes none.

A click gives the keyboard to a layer surface that accepts it on demand,
and ends the keyboard focus of a node.
The layer surface keeps it until one of these occurs:

- A click goes elsewhere, or a surface gets the focus.
- Its role goes, or it no longer accepts the keyboard.
- Its output goes.

A layer surface that takes the keyboard on demand also gets it from an
activation token that carries an act of the person. An act is a press that
the core or a client took as a command: a grabbed key or button (Super+a),
a key to a node with the focus, a press on a node that is no window, or a
real press on a layer surface, which goes to the manager of the claim at
the point. A key or button on a layer surface also goes to the process that
started its client: a launcher shows its list with a program such as fuzzel
and starts what the person chose there, so the chat of the Programs list
has the keyboard. A
key or button that goes to a window is no act, nor is a press while the
session is locked, nor an injected press; an injected press also ends the
act before it. The act belongs to the connections that received it: the
connection of the grab, those of the owner of the node at the press, or
those of the process that started the client of the layer surface.
`activation.token` stamps one token with the act: the first one that such
a connection mints, unconfined and outside a method call of a confined
caller, while the act is under 2 s old; the kit gives a plugin no token at
all during such a call. `chora_kit::launch::run` and `chora_kit::launch::start` mint on the
connection of the plugin and hand the token to `choractl run` in
`CHORA_RUN_TOKEN`. The
layer surface of an unnamed client gets the keyboard on
`xdg-activation` only when its token is stamped, no real press came after
the act, the token is at most 10 s old and the session is not locked; the
first such layer uses the act up. Other tokens still start programs and
place windows, so a token without an act gives no keyboard (issue #102).
An injected press sets no `focus_node` chance of a client socket and gives
a client socket client no token. A layer surface never waits for
`surface.created`.

A popup grabs the input only with the serial of the last press, or of the
last key or button event that its client got. A release counts, so a menu
opens on F10 when the key goes up.
An open menu keeps the keyboard until the focus moves to another window,
or from its window to none. The menu then closes, so that no key goes to a
menu out of sight. While it is open, no plugin hears which node the pointer
enters, so a look with `follow_mouse` leaves the menu open.

## Safety layer

The safety layer is the only built-in behavior (see
[Vision](vision.md#principles)). No plugin and no IPC client can change it.

- **Fixed bindings** (D23). Injected input never triggers them; see
  [Input injection](api.md#input-injection). They are Ctrl+Alt+BackSpace
  (quit), Ctrl+Alt+Escape (emergency reset), Ctrl+Alt+i (revoke) and
  Ctrl+Alt+F1 to F12 (VT switch).
  While the session is locked, only the VT switch works: nobody at the
  lock screen ends or resets the session. SIGUSR1 still resets.
- **Revoke binding.** Ctrl+Alt+i takes every capability away from every
  client and drops the unused activation tokens of no client. It also
  ends the grabs that need no modifier and disconnects the Wayland
  clients that a capability gave a protocol, for example screencopy. The
  IPC connections stay.
- **Injection mark.** While a client injects input, the core shows a
  small yellow rect of its own next to the pointer. It goes 500 ms after
  the last injected event. No client owns the mark or can remove it.
  The core draws it in front of the cursor, the layer surfaces and the
  overlay, so no cursor, node or window of a client covers it.
- **SIGUSR1** starts the emergency reset too, for example from a text
  console when the keyboard no longer reaches the compositor.
- **Last words.** No end of the core is silent. A faulting signal
  (SIGSEGV, SIGBUS, SIGILL, SIGABRT, SIGFPE, SIGSYS) writes the fault
  address and a backtrace to stderr before the default action ends
  chora. A signal that ends chora without a fault (SIGTERM, SIGINT,
  SIGHUP, SIGQUIT, SIGUSR2, SIGALRM, SIGXCPU, SIGXFSZ) writes its name
  and the pid of its sender. A panic writes its thread, its message and
  a backtrace; a panic outside the main thread ends only that thread.
  An end through the quit binding, `session.quit`, the window of the
  nested backend or a failed startup command logs `chora ends` with the
  reason. Only SIGKILL leaves nothing, for example from the OOM killer;
  the exit status 137 of the core then names it.
  `tests/last-words.sh` checks the signals and `session.quit`.
- **Emergency reset.** The core disconnects all plugins and ends their
  grace times. It revokes all grants, removes all effects and restores the
  default cameras. It puts all surfaces in a simple grid. This grid is the one layout in the core. It is hardcoded, so a broken
  configuration cannot break it. It closes each launcher and each menu that
  holds the keyboard, also of a program that hangs. The reset also changes the focus (see
  [Input flow](#input-flow)).
- **Session lock.** The core enforces `ext-session-lock`. One client owns
  the lock; other clients cannot lock or unlock while it lives. While the
  session is locked, each output shows only its lock surface, or black.
  Only the lock client gets input; menus close, pointer grabs end, and plugin
  grabs pause; a keyboard grab, for example of an input method, ends before
  each key. The core confirms the lock after each output showed a frame
  that it rendered under this lock. When the lock client crashes, the
  session stays locked, and only then can a new lock client take over.
- **Watchdog.** When frames take longer to render than a refresh of their
  output for two seconds, the core blames the client whose visible nodes
  cost the most on that output: a node counts 1, a layer and each effect
  25 more, and a backdrop 25 for each started 256x256 logical pixels of its size. It removes the effects, the meshes, the backdrops and the shaders
  of shader nodes of that client and sends `effects.dropped` with its name. When frames stay slow
  for two more seconds, on that output or another, the core disconnects that client, at most once a
  minute. It does so only when that client's own load reaches the owner
  budget (D57). `CHORA_OWNER_LOAD_BUDGET` sets that budget, 4000 by
  default. The nodes of a disconnected client go as on any disconnect,
  also those of a client with `keep_nodes` or `resume`, without a grace
  time. When no client alone reaches the budget, the watchdog drops the
  effects of all clients and disconnects none. The watchdog never starts
  the emergency reset; only the binding and SIGUSR1 do. The time that
  the process waited for a CPU during a frame (the run queue wait in the
  `schedstat` of its threads) does not count: on a busy host the
  frames are late without a costly scene, so the core logs at most once
  a minute that the host is busy and acts on no client. That is the longest
  wait of one thread. The threads of the software renderer of Mesa wait one
  after the other, so there it is all that the frame took beside the work of
  the main thread and of the longest renderer thread, as far as they waited.
  `tests/gate-watchdog-starved.sh` checks it beside busy loops.
- **Hang watchdog** ([D64](decisions.md)). A thread of its own logs a
  stall of the main loop and aborts chora when the loop hangs, for
  example in a shader that never returns. The time that the watchdog
  thread itself did not run, after SIGSTOP or on a starved host, counts
  for no stall, up to a ceiling: four times the abort time of wall time
  without a beat aborts too. `tests/gate-0.9-shader-hang.sh` checks it on
  llvmpipe.

## Permissions

chora trusts every client of the same user. One gap comes with the Rust
Wayland backend: a message whose size is not a multiple of four leaves
that connection deaf instead of answered with a protocol error, and the
core has no frame of its own to reject. Correct clients send no such
message. The caps of the IPC socket (16 connections per process, 128
in total) and of the client sockets (16) bound the harm; the main
Wayland socket has no cap. The core raises its limit of file descriptors
to the most that the system allows. When it has none left all the same, a
listener pauses for a second and tries again. A client that commits or
renames its surfaces for two seconds without a pause holds up all others,
so the core disconnects it. The Wayland backend reads each client until it
has nothing left, so other requests without a pause still hold the core.
The core also disconnects a client with more than 8192 surfaces. Client
sockets fix the name and the
capabilities of a client (D33, D40). The Wayland socket of a client
socket offers the privileged protocols only with grants. Only the admin
socket of `choractl` changes grants and makes client sockets (see [API](api.md#client-sockets)).

- Unsandboxed Wayland clients get all protocols, as in sway. So any client
  can, for example, take the keyboard as an input method, or configure the
  outputs.
- A sandbox such as Flatpak connects its apps through a socket of
  `wp-security-context-v1`. Those clients do not see the privileged
  protocols: the layer shell, the session lock, the input method, both
  foreign toplevel protocols, output management, both screencopy protocols
  with their sources, the importer of `xdg-foreign`, both data control
  protocols of clipboard tools, and the security context manager itself.
  A client that connects while the session is locked does not see the data
  control protocols either.
- The IPC methods `input.inject` and `screen.capture` need a **grant**
  of the user for the client name: `choractl grant NAME CAPABILITY`.
  A grant protects against mistakes of agents. It is no barrier against
  hostile code of the same user. The emergency reset revokes all grants.
- `screen.capture` and `input.inject` fail while the session is locked.
- The core starts no program except its own startup command (D42).
  `choractl run` starts programs outside it, and systemd units keep
  plugins running.
- A connection of a client socket acts only on its own nodes and on the
  windows of its `wayland.sock` ([Client sockets](api.md#client-sockets) has
  all its rules).

## Sessions and flavors

A login session runs chora as a systemd user unit, through uwsm or
through `chora-session`, and chora starts the systemd target of a
flavor. See [Sessions](configuration.md#sessions) and
[Flavors](configuration.md#flavors).
