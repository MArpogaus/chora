# API

!!! note "Before 1.0"
    The API changes without notice before 1.0 (D3). The
    [Roadmap](roadmap.md) lists the planned changes. Plugins, `choractl` and
    agents use one language of commands and events.

## Model

A **command** changes the scene. An **event** reports a change. Commands
travel in **transactions** (see [Architecture](architecture.md#transactions)).
[Ownership](architecture.md#ownership) decides who may change a node.

<!-- parses: commands -->
```yaml
# one transaction
- create: {id: work, kind: group, parent: root}
- create: {id: bar, kind: rect, parent: work, props: {size: [1280, 30], color: [0.2, 0.4, 0.8, 1]}}
- attach: {surface: s42, parent: work}
- configure: {surface: s42, size: [900, 600], states: [activated]}
- update: {id: s42, props: {transform: {translate: [40, 40]}}}
- focus: {surface: s42}
```

`create` and `update` take the node properties in `props`. Unknown fields
are errors, so a typo never passes silently.

## Nodes

The nodes form a tree under `root`, which the cameras show. Each output
has a second root, `screen:NAME`, for example `screen:DP-1` (D43). Its
nodes stay fixed to the screen: they sit in the logical coordinates of the
output, without its camera, above the scene and below the top and overlay
layers of layer shell. The tree is at most 64 levels deep below a root:
a `create`, `attach` or `move` that puts a node, or the subtree of a
moved node, deeper fails with code 6 and the transaction changes
nothing. A HUD or a progress bar goes there, also during an
animated camera move. The nodes under `screen:NAME` work as all others,
with input, effects and ownership. The overlay root stays when its output
goes, with its nodes, for the return of the output; the emergency reset
empties it.

The children of `root` draw by their `order` (D89), bottom first:
`background`, `normal`, `held`, `overlay`, `lock`. A root group of a
higher order draws above every root group of a lower order, whatever the
order in which the plugins built them; a surface under `root` is
`normal`. Inside one order, `create`, `attach` and `move` place a node as
before, but only between the first and the last root of its order: an
`index` outside that band goes to its nearest end. A new `order` puts the
group on top of its new order. `lock` is reserved: no node holds
it, the lock draws outside the scene, and a client that asks for it
fails with code 1, so no plugin draws above the lock. The order of a
group deeper in the tree has no effect.

This table is the one list of node properties.

| Property | Nodes | Meaning |
|----------|-------|---------|
| `id` | all | stable id, at most 1024 bytes; ids of the form `s1`, `s2` belong to surfaces, and the core assigns them; `chora:inject` belongs to the injection mark of the core |
| `owner` | all | client name of the owner; read-only |
| `focused` | all | `true` in `scene.query` on the surface with the keyboard focus and on the node of `focus_node`; read-only, left out on all other nodes |
| `rects` | all | in `scene.query`: the output name maps to `[x, y, w, h]` in logical pixels of that output. The core applies all parent transforms and the camera, and projects like the renderer. The query leaves out outputs where the node does not show. The box holds the drawn shape under rotation, perspective or a mesh. A clip, an ancestor layer or an ancestor plane cuts the box to its own box. In a 3D context the box ends at the near plane of the context. The mesh of a layer does not move the boxes of its descendants. Read-only. |
| `to` | surface | the only client name that can attach this detached surface, after a `remove` with `to` or for a new toplevel; read-only |
| `claim` | all | `[x, y, w, h]` in scene coordinates: the area of the owner as a window manager; a new toplevel can go to it (see [below](#window-managers)); `null` removes the claim |
| `transform` | all | a 4x4 matrix in column-major order, with the translation at the indices 12 to 14, or the short form translate, scale, rotate |
| `opacity`, `visible` | all | |
| `clip` | group, rect, image, shader | `{"radius": r}`: the node and its descendants show only inside its size, with corners rounded by `r` logical pixels, and take pointer input only there; the node becomes a layer; the popups of the windows in a group that only clips show in front of the group and outside its size; a mesh, an effect, a plane or a 3D context between or around them keeps them inside its own size; `null` removes the clip |
| `effects` | group, rect, image, shader | up to 8 effects `{"shader": path, "uniforms": {name: number or 2 to 4 numbers}}`; the node becomes a layer, and the core applies the shaders in order; `[]` removes them |
| `input` | all | `accept`, `pass` or `block`; `pass` and `block` apply to all descendants |
| `meta` | all | free key/value pairs to tag and find nodes; an empty value removes a key; at most 32 keys, 1 KiB per key or value and 4 KiB in all per node |
| `size` | group, rect, image, shader | width and height; an image without a size has the size of its file; for a group, the area of its layer |
| `order` | group | `background`, `normal` (the default, left out), `held`, `overlay`; for a group under `root`, the band it draws in (see above): background for a page under the windows of other window managers, held for the window a person drags, overlay for bars and menus; `lock` fails |
| `perspective` | group | from 1 to 10^6 logical pixels, on a group with a `size`: the distance of the eye in front of the centre of the group, which makes it a 3D context (see below); `null` removes it |
| `mesh` | group, rect, image, shader | `cols` and `rows` from 1 to 64, and `points`: the place of each grid point in node coordinates, row by row from the top left; optional `depth`: the z of each point, which the transform of the node projects; the node becomes a layer that shows through the grid; `points: []` removes the mesh |
| `color` | rect, shader, text | RGBA, each from 0 to 1, with straight alpha: `[1, 1, 1, 0.5]` is white at half opacity |
| `radius` | rect, shader | the radius of the corners in logical pixels; the rect becomes a layer |
| `border` | rect, shader | `{"width": w, "color": [r, g, b, a]}`: a line of `w` logical pixels along the inner edge; the rect becomes a layer; `null` removes it. A shader node keeps its `color`, `radius` and `border` as its plain form: they show once the watchdog took its shader (`effects.dropped`), under the node texture that it reads, if its `uniforms` name exactly one |
| `backdrop` | rect | `{"blur": b, "saturation": s}`: the rect draws the frame behind its shape blurred by `b` logical pixels, from 2 to 128, with its colors saturated by `s`, from 0 to 4, 1 by default, and its `color`, border and children on top, so the color is the tint (see [Backdrops](#backdrops)); `null` removes it |
| `image` | image | absolute path of a PNG file; the core loads it again after a change; it draws from halvings of the file, down to 1/16 a side, when smaller than the file; a cell uses the most halvings that keep one file pixel for each output pixel on its most reduced axis, so it is softer on the other axis; each edge of a node rounds to the nearest physical pixel on its own, so at x = 0.4 and a width of 10.4 the image covers the pixels 0 to 10 |
| `slice` | image | insets left, top, right, bottom in pixels of the file: the corners keep their size, the edges and the center stretch; a cell is halved only while its edges in the file are multiples of the halving, so that no color crosses a slice border, and an inset that is not a multiple of 2 draws from the file pixels |
| `shader`, `uniforms` | shader | the absolute path of a GLSL ES fragment shader, and its uniforms as for an effect; a uniform `{"node": id}` is a `sampler2D` with that node as it shows on its own, and a uniform `{"output": name}` is a `sampler2D` with the last frame of a virtual output that the client added, transparent while the output is gone or the session is locked, at most 4 of both together; only the owner of a virtual output reads it, and a client socket or a confined connection reads none; with `forward: true` such a node passes the pointer into the virtual output that it reads: the pointer is at the point of the output that the node shows under it, by the sizes of both, so hover, presses, button grabs and the manager of a new toplevel see the virtual output; such a node has exactly one output uniform; while a button of a real device is down the pointer stays where the first such press began, which alone chooses the pane, and injected buttons neither hold nor end that press, behind that pane also outside of it, at most one size of the output beyond its edges, or on the screen, and the release of the last button carries the point under the pointer again; one level only, not while the session is locked, and injected pointer positions and the cursor stay on the screen; an update of `uniforms` replaces all uniforms of the node, so it names each one again |
| `snapshot` | shader | `true`: the node keeps each node texture of its `uniforms` as it first drew it, a snapshot that shows the node as it was after the node changed, hid or went; it lasts while the shader node does |
| `text`, `family`, `font_size`, `max_width` | text | `text`: UTF-8, needed at `create`, at most 4 KiB; `family`: a font family, at most 4 KiB, a system font without it; `font_size`: logical pixels, from 1 to 1024; `max_width`: the width at which lines wrap, and nothing else; a text node has no `size`, it sizes itself by its layout, so it is never a layer; under a transform that is not a 2D translation with a positive scale it is a plane (see below); the core draws it in `color`, white at 16 logical pixels by default; the raster limit is 16 MiB per output scale, and 256 MiB for all text nodes together; a raster beyond the second limit draws nothing until its node changes; a text beyond it at scale 1 gets no rect and no draw; a text beyond it only at another scale draws nothing at that scale |
| `line_height`, `weight`, `style`, `letter_spacing`, `features` | text | `line_height`: the distance of the lines as a multiple of the font size, from 0.5 to 10, 1.2 by default; `weight`: from 1 to 1000, 400 normal, 700 bold, the nearest face of the family; `style`: `normal` or `italic`, slanted when the family has no italic; `letter_spacing`: extra space after each character in em, from -1 to 1, also after the last one; `features`: at most 32 OpenType features by their tag of four ASCII characters and their value, for example `{"smcp": 1, "onum": 1}` for small caps and old-style figures; a feature that the font lacks changes nothing; an update of `features` replaces all |

A surface node gets its size from its client. The `configure` command asks
the client for a new size.

A shader node draws its shader over its size, as a layer. Its children
render into `uniform sampler2D tex`, and the shader gets the same inputs as
an effect. A node texture shows the node without its transform, at its size
or, for a surface, at the size of the window. The node may belong to another
client, so a plugin can show a node tree of another plugin. A node with
opacity 0 hides in the scene and still shows in a node texture. A node
texture of a node with `visible: false` stays empty; the visibility of its
ancestors does not count. Inside a node texture,
shader nodes get no node textures of their own, so that two shader nodes
that read each other do not recurse.

<!-- parses: commands -->
```yaml
# a rounded button with a border, a round clip and a shader that reads it
- create: {id: button, kind: rect, parent: root, props: {size: [120, 40], color: [0.2, 0.4, 0.8, 1], radius: 8, border: {width: 2, color: [1, 1, 1, 1]}}}
- create: {id: avatar, kind: group, parent: root, props: {size: [64, 64], clip: {radius: 32}}}
- create: {id: glow, kind: shader, parent: root, props: {size: [400, 300], shader: /home/me/glow.frag, uniforms: {strength: 0.5, picture: {node: avatar}}}}
- update: {id: button, props: {border: null}}
```

A node with a size and a mesh, or with a transform that is not a 2D
translation with a positive scale, for example a rotation, a mirror or a
perspective, is a layer (see [Architecture](architecture.md#renderer)).
`animate` moves the points of a mesh of the same grid, for example for a
magic lamp minimize.

A **plane** is a node with a size whose transform, relative to its nearest
layer, is not a 2D translation with a positive scale. The size is the
`size`, or the content: the geometry of a window, the file of an image, the
layout of a text. A group without a `size` passes its transform on, so each
child below it is its own plane. Every plane draws: a rotated window, a
mirrored text or a node under a group with a perspective matrix needs no
layer in the scene. A plane that is edge on or collapsed draws nothing.
Pointer input reaches a plane through the inverse of its transform: the
core maps the pointer into the plane and then runs the hit test of the
plane there. Input reaches a plane and what it holds only inside its area,
and never where the plane shows the pointer behind the eye. A node with a
mesh under such a transform keeps the box of its shape. A plane whose
texture would pass 4096 pixels a side, or the `GL_MAX_TEXTURE_SIZE` of the
GPU when that is less, renders at a lower scale, so that it
shows all of its content and takes input where it shows it. A layer, plane,
mesh or piece that the layer budget leaves out of the last frame of an
output draws nothing there, so on that output it and every node in it take
the input where they would take it and give it to nobody. The budget counts
a node texture that a shader node reads, and the layers inside it, under
the shader node: `layers.dropped` names the shader node, but it still
draws without that texture, so it and the source node keep their input. The keyboard stays where it is; the
owner and the window manager learn of it from `layers.dropped`, whose
`keyboard` names such a focused window. During a press, the core maps
every motion through the plane that the press hit, also outside it; where
the plane shows the pointer behind the eye, the last point stays. The popups of a window under a
plane stay inside the geometry of the window. All others stay inside the
work area of the output that shows the window, those of a fullscreen window
inside the whole output. The pin ends with the release
of the last button, when the node leaves the scene or the layer budget
leaves its plane out, or where another grab takes the pointer: when a popup
opens during a press, an interactive move starts, or a client starts a drag
and drop, each motion goes to the surface that shows under the pointer, so a
menu that opens on a press takes the drag and the release, and a drop goes
to the window under the pointer and not to the source. A press in a popup
pins the popup, and its drag keeps sending points outside the plane.

The core runs the drag and drop of a client, without an icon; before, it
cancelled every drag. Only the client under the real button press of the
person can start a drag, with the serial of that press, while the button is
down; a key press starts no drag. The keyboard enter of a window that the
press brought into use carries the serial of the press, so a client that
takes its newest serial, as GTK does, can start the drag too. Injected input never
starts, moves or drops a drag: an injected button or move cancels one that
runs. A lock, an emergency reset or another grab cancels a drag too. Every
unconfined client that the drag crosses can read its data. Confined clients
(client sockets and sandboxes) take no part: they never get an offer and
cannot start a drag.

A group with a `size` and a `perspective` d is a **3D context**: its
descendants share one space. The eye sits at distance d in front of the
centre of the group and looks along +z, with x to the right and y down. A
point at depth z shows with w = 1 + z / d around the centre, so z = 0 shows
at 1:1 and a pane flown in at z = 0 draws as in 2D. The camera is the
transform of a child group without a size. The core sorts the planes of a
context from back to front and splits planes that cross, so each shows in
front where it is nearer. Planes on one geometric plane keep the order of
the scene, so a glow stays behind its pane. A node with a mesh sorts as one
unit, and a nested context sorts and splits as a flat plane of its size. The core cuts each plane at the near
plane w = 1/64, so nothing shows that lies at or behind the eye. With
more than 64 planes, or when the split gives more than 4 pieces per plane,
a context sorts its planes by their centres and splits nothing; the hit
test then follows the same order. Pointer input in a context follows the ray from the eye:
the nearest plane that shows at the point and takes input gets it, in the
order that the context draws. A part of a plane that the layer budget
leaves out of the frame takes the input and gives it to nobody, as above.
The empty area of a context takes no input, so a click there reaches what lies
behind it.

<!-- parses: commands -->
```yaml
# a 3D context with a camera, and a pane turned 40 degrees, 200 deep
- create: {id: space, kind: group, parent: root, props: {size: [1920, 1080], perspective: 1200}}
- create: {id: camera, kind: group, parent: space}
- create: {id: pane, kind: rect, parent: camera, props: {size: [400, 300], color: [0.2, 0.4, 0.8, 1], transform: {matrix: [0.766, 0, -0.643, 0, 0, 1, 0, 0, 0.643, 0, 0.766, 0, 760, 390, 200, 1]}}}
```

With `depth`, a grid bends into 3D, for example a strip on a ring around
the viewer, and a perspective transform projects it. The texture maps
perspective-correct. A triangle with some points behind the viewer shows
the part in front of it; a triangle with all points behind it does not
show.

An effect is a GLSL ES fragment shader with absolute path. It reads the
layer in `uniform sampler2D tex` at `varying vec2 v_uv`. `v_uv` is
`(0, 0)` at the top left of the node and grows to the right and down, as
the scene does; a flame that rises therefore rises toward small `v_uv.y`.
A shader node and an effect may use `uniform float alpha`,
`uniform vec2 size` (the texture size in pixels), `uniform float time`
(seconds, from 0 again each hour), `uniform float scale` and their own `float` and `vec2` to
`vec4` uniforms. `scale` is the number of texture pixels per logical
pixel, so a radius in logical pixels is `radius * scale`; it drops below
the output scale for a plane far from the eye, and the core sets it over a
uniform of that name. A shader that reads `time` runs in every frame; one
that does not runs again only when its inputs change. In a 3D context they
also get `uniform float depth`, the
distance from the eye to the centre of the plane over d, 1 at 1:1, and
`uniform float facing`, the cosine of the angle between the front of the
plane and the way to the eye, negative from behind; a haze or an edge that
reads them follows the camera without updates. The texture holds
premultiplied colors, and the shader writes
premultiplied colors; the core passes the uniforms as they are, so a
color uniform is whatever the shader takes it to be. A transaction that
names a shader that does not compile fails with the log of the compiler.
The core compiles a shader again when its file changes. The package installs examples in `/usr/share/chora/shaders/`:
`grayscale.frag`, `rounded.frag` and `blur.frag` (with `radius`).

Two hints for shaders. With `precision mediump float`, the common hash
`fract(sin(dot(p, …)) * 43758.5)` loses its digits and gives garbage;
noise and hashes need `precision highp float`. `fwidth`, `dFdx` and `dFdy`
need `GL_OES_standard_derivatives`, which the core enables for a shader
that uses them.

### Backdrops

A rect with a `backdrop` is glass: it draws what lies behind its shape
blurred, and then its own color, border and children on top. The color
is the tint, so a window manager draws the vibrancy of a panel with one
node:

<!-- parses: commands -->
```yaml
# a glass panel: the frame behind it blurred by 30, more saturated, with a white tint
- create: {id: panel, kind: rect, parent: root, props: {size: [480, 320], color: [1, 1, 1, 0.35], radius: 12, backdrop: {blur: 30, saturation: 1.6}}}
```

- **What it blurs.** The frame as it stands where the rect draws:
  windows, layer surfaces below, other nodes, shader nodes with their
  node textures, all as they show, and nothing in front of the rect.
  The blur reads only the box of the rect on the output, and repeats the
  pixels at its edges. Inside a layer, for example a group with a clip,
  the frame is the texture of the layer, so the backdrop blurs only what
  the layer drew behind it. A rect in a 3D context blurs what shows
  behind its plane on the output.
- **The blur.** A dual Kawase blur. A sharp edge behind the rect turns
  into a ramp whose rise from 10 % to 90 % is about `blur` pixels wide.
  It runs at the output scale on the box of the rect and ends at half
  that size, which the glass samples smoothly.
- **Cost.** Only the box under the rect. The core blurs again only when
  something behind that box changed: a commit with damage there, or a
  node behind it that moved, changed or went. A still screen, and a
  change in front of the rect or beside it, run no blur. One blur takes
  2n - 1 passes for n halvings, at least 2, so 3 passes up to a blur of
  24 logical pixels at scale 1. On llvmpipe with 4 threads, the frame
  with a blur takes about 2 ms more for a rect of 400x300, and about 5
  ms more for 800x500 with a blur of 32. `render.stats` leaves the blurs
  out of `passes`.
- **Limits.** An output, and each capture of it, shows at most 8
  backdrops in a frame; each takes twice the pixels of its box from the
  budget of layer textures of the frame. A backdrop beyond either draws
  its plain tint and keeps its input.
- **Watchdog.** A backdrop costs as much as an effect for each started
  256x256 logical pixels of its size. `effects.dropped` removes it, and
  the rect shows its plain tint.
- **Node textures and captures.** A node texture shows no backdrop: a
  shader that reads the rect, or a node above it, gets the rect without
  the blur. A capture of an output shows the backdrop as the output
  does.

A backdrop needs no grant. A client sets it only on its own rects, and
the pixels of other clients that it blurs reach only the screen, which
the person already sees: no event, node texture or answer gives them
back to a client. Reading pixels back stays with `screen.capture` and
recordings, which need the grant (see [Screen capture](#screen-capture)).
A shader node already shows the nodes of other clients sharp on the
screen through node textures, without a grant; a backdrop shows them
only blurred, by at least 2 logical pixels. When the blur runs again
tells when the frame behind a rect changed, so `render.stats` does not
count the blurs.

The core loads the file of an image when a transaction names it, on a
worker thread: the transaction answers when the file is decoded, while
other clients go on, and the later transactions of the same connection
wait for it. A file that does not load, that is larger than 32 MiB or
larger than 8192 pixels on a side rejects the transaction. A plugin in a container shares its
asset directory with the core, as it shares the socket directory.

A client that shares no directory with the core, for example an agent in
another container, hands its files to the core with `assets.put`. The
core stores them in `$XDG_RUNTIME_DIR/chora/` and answers with the absolute
path for `image`, `shader` and effects. A file has at most 512 KiB, a
client at most 64 files, all clients together at most 64 MiB. A second put
of a name replaces the file, and the nodes that use it load it again. The
files of a client go with its nodes. With `keep_nodes`, they go when
chora exits. With `resume` only, they go after the grace time. Otherwise,
they go at the last disconnect. `choractl asset put NAME FILE` prints the
path.

## Commands

| Command | Purpose |
|---------|---------|
| `create` | create a group, rect, image, shader or text node under a parent |
| `attach` | put a surface without an owner under a parent; the caller becomes its owner |
| `update` | change node properties. An update of only opacity, effects and meta of a node of another client answers with `node.requested` to its owner (D58), if the owner subscribes to `node.requested`; else it fails as other changes of a foreign node do, so the change is not lost unseen. An update that mixes other props with them fails with an error that names the other props. A confined client socket may send this request too. |
| `animate` | change properties over a duration with an easing curve |
| `move` | change the parent or the position among the siblings |
| `remove` | Remove a node. A removed surface becomes detached. With `to`, only the client `to` can attach the surface and gets `surface.detached`. `to` must have a connection and hold a claim (D55). |
| `give_grab` | Give the drag of a window with the window: `surface`, `to`, `point` (the point of the window that the pointer holds), and optionally `velocity` and `wobble`. It follows a `remove` of `surface` with the same `to` in the same transaction. See [A give during a drag](#a-give-during-a-drag). |
| `configure` | send size, toplevel states (activated, tiled, maximized, fullscreen) and decoration mode to a client |
| `focus` | set the keyboard focus to an own surface, or clear it without a surface. A surface of another client answers with `node.requested` to its owner (D31). A client that cleared the focus may give it back once to the surface that had it, also of another client. A focus on another surface since then ends this return. |
| `focus_node` | give the keyboard to an own node that is no surface, or without a node give it back (see [Keyboard focus of nodes](#keyboard-focus-of-nodes)) |
| `close` | ask a client to close a surface |
| `camera` | set the camera of an output, also of a monitor that is unplugged, or restore its default camera without a transform; with a `duration`, move it there; the first client that sets the camera owns it, and a `camera` without a transform gives it up |

`animate` lets plugins and agents animate without code in every frame:

<!-- parses: command -->
```json
{"animate": {"id": "frame", "props": {"opacity": 0, "visible": false},
             "duration": 300, "easing": "ease_out"}}
```

The core moves `transform`, `opacity`, `size` and `color` toward the
targets along the curve: `linear` (the default), `ease_in`, `ease_out` or
`ease_in_out`. The other properties change at the end, so this example
fades the node out and then hides it.

A `transform` moves as translation, rotation and scale apart: the
translation and the scale move straight and the rotation turns along the
shortest arc (a quaternion slerp), so a node keeps its size while it
turns. A transform with a shear, a perspective part or a zero scale does
not decompose; if the start or the end is such a matrix, the 16 entries
blend one by one. The same holds for the `camera` move.

`effects` in `animate` is the full list of the end. An effect of the
list that has the same index and the same `shader` as the effect of the
node now moves its numeric uniforms, a number or 2 to 4 numbers, toward
the targets. All other changes, a new shader, a new uniform or a list of
another length, come at the end. So a shader with a uniform `progress`
runs from 0 to 1:

<!-- parses: commands -->
```yaml
- update: {id: title, props: {effects: [{shader: /home/me/write.frag, uniforms: {progress: 0}}]}}
- animate: {id: title, props: {effects: [{shader: /home/me/write.frag, uniforms: {progress: 1}}]}, duration: 900}
```

`uniforms` of a shader node in `animate` is the full set of the end. A
number or 2 to 4 numbers of the node now moves toward the target of the
same name, and a node texture or another change comes at the end. A
snapshot of a window that burns over its place is one shader node with
`snapshot: true`, a node texture uniform `win` and an animated
`progress`:

<!-- parses: commands -->
```yaml
- create: {id: ash, kind: shader, parent: root, props: {size: [400, 300], shader: /home/me/burn.frag, snapshot: true, uniforms: {win: {node: s1}, progress: 0}}}
- animate: {id: ash, props: {uniforms: {win: {node: s1}, progress: 1}}, duration: 1800}
```

The duration is in milliseconds, at
most one minute. A later `animate` or `update` of the node ends the
animation where it is; an `update` of nothing but `meta`, which shows
nothing, lets it go on. The end sends `animation.done`.

A camera moves the same way, with `duration` and `easing`. It starts
where the camera is now, also in the middle of another move, and the end
sends `animation.done` with the output and then `output.changed`:

<!-- parses: command -->
```json
{"camera": {"output": "DP-1", "transform": {"scale": 2, "translate": [-640, -400]},
            "duration": 500, "easing": "ease_in_out"}}
```

## Keyboard focus of nodes

The chrome of a plugin, for example a menu or a dialog, is made of nodes
and takes the keyboard with `focus_node`:

<!-- parses: command -->
```json
{"focus_node": {"node": "start-menu"}}
```

While the node has the focus, no surface gets keys: the focused surface
gets a leave, and the core sends each key as `node.key` to the
connections of the owner of the node that subscribed to it. A press
carries the text that it types:

```json
{"event": "node.key", "node": "start-menu", "key": "a", "code": 30,
 "state": "pressed", "modifiers": ["Shift"], "text": "A"}
```

- `key` is the keysym name with the modifiers applied, `code` the Linux
  key code, and `modifiers` lists `Ctrl`, `Alt`, `Shift` and `Super` as
  they are down.
- `text` is missing for a release, for a key without text such as
  `Return`, and while Ctrl, Alt or Super is down. A dead key types
  nothing; the core does no compose.
- The core repeats a held key as a Wayland client does: after 200 ms,
  25 times a second, with the same `pressed` event. Modifiers do not
  repeat. The repeat ends when the key goes up, when another key goes
  down, or when the node loses the focus.
- The safety layer and the grabs come first, also for injected keys.

A node that goes and comes back under its id in one transaction, as a page
that its client draws anew, keeps the keyboard if it has it. So a client
does not ask for it again: it may not know yet that another one took it.

The focus returns to the focused surface, which gets an enter, in these
cases:

- The owner sends `{"focus_node": {}}`.
- The node goes.
- Its client disconnects, also with `keep_nodes` or `resume`.
- No connection of its owner subscribes to `node.key`: the keys go to the
  surface until one does. A confined client loses the focus for good, so
  it subscribes before it asks.
- A surface gets the focus, by a command or by the core.

A layer surface that takes the keyboard exclusively, for example a
launcher, gets the keys before the node. The node keeps the focus under
it: `focus.node` tells no node while the layer has the keys and the node
again when the layer goes, so a look that holds the keyboard with a node
asks `scene.query` with the filter `focused` before it says that it lost
it (kit `Focus::refresh_node`, I3). A lock of the session does the same:
no key reaches the node behind it, and the unlock gives the keyboard
back. Some layer surfaces take the
keyboard on demand, for example the search field of a panel. A click on
such a surface ends the focus of the node and gives it the keyboard. When
the surface goes, the node gets the keyboard back, as a focused surface
does, unless another node or surface took it meanwhile.

## Window managers

Several window managers share the scene (D55). A window manager sets
`claim` on a node, for example on its root group. At the first commit of
a toplevel, the core reserves it for one window manager:

1. the owner of its parent toplevel, for a dialog;
2. else the window manager that a click or a key of the user chose, if
   it holds a claim;
3. else the owner of the node or surface with the keyboard focus, if it
   holds a claim;
4. else the owner of the smallest claim that contains the pointer;
5. else the window manager that connected first, if it holds a claim.

A window manager that joins a session where another one holds a claim
does not take the keyboard from it (D119): it takes the keyboard when the
person clicks it, gives it a window (`Super+Alt+N`) or focuses one of its
windows, and when no other look holds a claim. chora-xp holds the
keyboard with its desktop icons while it has no window, but not when it
starts beside another look, not after a window of that look closes, and
not for a click on its wallpaper in a smaller claim of that look, which
the click chose; rule 5 keeps the next new window with the look that was
there first.

A give that the person makes, a menu row or a give key, keeps the
keyboard with the giver (D119): a window that goes to a window manager
on another output leaves the keyboard with the look that the person
acted in, on its next window or, without one, on its desktop (its root
node), until the person clicks on that output. The person's give runs
through `chora_kit::give::Windows::hand_kept`: the give keys and the
rows "window to" of the Control Panel of chora-xp (`give::focused`; a
give key on a window of another look calls its `window.give` with
`stay: true`), and the rows of a menu (`window.give` with `stay: true`
from `give.sh` of the Looks door and the Apps rows of tiling, and
`choractl give TO --stay`). The giver keeps the keyboard in a
transaction before the give when no claim of the receiver overlaps the
output of the window (`chora_kit::give::claims_over`), and gives it
back to the window when the give fails. A receiver gives a window that
comes while a window or the desktop (the root node) of another look
holds the keyboard no focus; a passing node, such as the walk of the
construct, does not count (`Focus::takes_given`, `Book::confirm_keys`).
chora-tiling, chora-xp and chora-mc keep and yield (mc on the window
of the scene that shows next, else on its root node `mc`); the
construct hands as before and takes a window given in with the
keyboard (open). A
give without `stay` (a drag, automation, the voice, the MCP tool) goes
with the window, as below, when it gives the focused window, since the
core then focuses none; a give of a window that does not hold the
keyboard leaves the keyboard with its holder.

A press of a real pointer button on a point of a claim with no window
under it chooses the owner of the smallest such claim, unless that one
has the keyboard focus anyway: who clicks the empty screen of another
window manager gets the next new windows there. That press also takes
the keyboard from whatever had it (a window, or a node of any plugin),
so that no key typed next strays into the look the person left, unless
an input node lies under the press or the session is locked; until the
chosen manager focuses a window, no client gets a key, and only the
grabs of managers of virtual outputs wait for it (sh-23). A key of the user that
a window manager grabbed chooses that one in the same way when its
claim holds the pointer or the keyboard focus, unless it has the
keyboard focus anyway: the window that its key starts, such as the
terminal of `Super+Return`, opens where the person is, also while a
window of a face of a cube or a pane has the keyboard. Where the look
with the keyboard claims the same point, as two looks on one screen do,
and elsewhere the key changes nothing: the window opens in the look that
has the keyboard. The grabs of the manager that owns the keyboard
focus never wait for the choice, so a chord of the screen's manager
takes no key from the program on a face: the next chord of the face
reaches it, and ends a choice that a key made. The choice ends with
the next press of the user that chooses nobody, and when the keyboard
focus changes, for example when the chosen manager focuses its new
window. An injected press neither chooses nor ends a choice, except
in the test mode of the headless backend, where it counts as a press
of the user, as it does for a button.

Two looks on two screens each take the keys of their own screen. A key
that another look grabbed for its screen goes to the node with the
keyboard focus when that node belongs to the look where the person is
(the walk of the construct beside xp) and both manage screens: the walk
gets `Super+T`, `Super+C` and `Super+F1` as it does alone, and xp opens
no Help and no terminal on the other screen (co-93). The give keys
`Super+Alt+1` to `4` stay with their grabs.

One case differs. When the pointer is over a pane that forwards into a
virtual output, no click chose a manager, and the rule of the keyboard
focus names the owner of that pane, the host of the output, through a
node of the host with the keyboard focus, the toplevel goes to the owner
of the smallest claim that contains the pointer on the virtual output
instead: a host that has the keyboard passes a new window to the window
manager under its pane. A window of the host with the keyboard focus
keeps the new window with the host, and a dialog stays with rule 1. As
in rule 4, the pointer is where the last motion put it, real or
injected: a client with `input.inject` that moves the pointer over a
pane opens its next window there, as a person does.

Only clients with a connection or in their grace time count. Only the
chosen client can attach the surface, and `surface.created` names it in
`to`. Without a match, any client attaches the surface. When the last
connection of the client closes, the reservation ends with
`surface.detached`. With `resume`, it ends at the end of the grace time.
When a window manager removes its last claim, its reservations end too. A
`remove` with `to` hands a surface to another window manager in the same
way; `to` must hold a claim, because only window managers receive
windows. A reservation that its window manager does not attach within 5
seconds ends too, and all clients get `surface.detached`, so that no
window stays hidden.

Every window manager of the repository exports `window.give` with
`surface` and `to`, and answers with the surface id. The method is
privileged, because the receiver can focus, close or configure the
window. It hands the window over with a `remove` with `to`, and the
receiver focuses it, unless `stay` is true and the receiver is on another
output (D119, above). A `to` that is not connected or holds no claim
fails, and the window stays. `choractl give
TO [--surface ID] [--stay]` calls `window.give` of the owner of the window, by
default of the focused one. A window dropped outside the claim of its
window manager goes to the owner of the smallest other claim that holds
the drop point, as for a new toplevel; `chora_kit::give` finds it in
the claims of `scene.query`. chora-tiling claims one box around all its
outputs, so it tests a drop against the outputs themselves: a drop on an
output of another window manager between two tiling outputs hands the
window over.

The actions that every look shares are one enum, `chora_kit::actions::System`
(`run`, `terminal`, `launcher`, `keys`, `chat`, `lock`, `power`, `screenshot`,
`volume`, `close`, `give`, `drag`, `desk`, `cube`, `settings`, `screencast`,
`microphone`, `brightness`), with one spelling in a
binding. A look adds its own actions as a second enum and binds both with
`chora_kit::actions::Action<Look>`; its settings take the shared keys
`bindings` and `test_accept_injected_keys` from `chora_kit::settings::Common`
through `#[serde(flatten)]`. tiling, xp and the construct drop a binding to a `System` value that
they have no act for, with one warning that names the key; mc refuses the file. No look acts on
`desk` yet, and only xp acts on `cube: left` and `cube: right`, which show the
previous and the next desktop. All four looks read `bindings`.

The key list of every look is made from the same rows, `chora_kit::keysheet::rows`:
one row per wording, with the chords that do it (`chords`), the action of the
first binding and that binding, as a click on the row acts like it. The words of
an action of `System` are in `keysheet::words`, one wording per action in English
and German (`keys` is "All keys", `lock` "Lock the screen", `power` "Power menu",
`screenshot` "Take a screenshot", `chat` "Chat with a helper", `launcher` and `run: fuzzel`
"Start a program or run a command", `close` "Close window", `volume` "Volume up",
"Volume down" and "Mute sound", `give: NAME` "Give window to NAME"). A key is spelled
as its cap, `keysheet::caps` and `keysheet::chord`: `Esc`, `Enter`, `Space`, `/`, `.`,
`←`, `→`, `Vol+`, `Vol-`, `Mute`, `drag`, a letter in capital, and a thin space
between the plus and an arrow. A look names its own actions and may give one binding
its own words (the `labels` of tiling), and draws the rows in its own costume: its
groups, its caps, its order, as `Super+Alt+1-4` for the give keys that no file binds
(`keysheet::give_row`, which says "Give window to a look" in the words of `give`; tiling
draws one row with `keysheet::move_row`, "Move window to another look", under a title that
names them, and its launcher one row per look in the words of `give::move_words`, "Move window
to the xp desktop").
The four looks take every row of a bound action from `keysheet::rows`: mc and tiling
draw them as a list, construct groups them in its help, xp in its table of keys; the
keys that no binding holds (the move modifier, `Alt+y`) stay rows of the look. The key
list of tiling shows a binding only when it names `MOD`, and the media keys of the volume. The act `the key list of LOOK speaks the keysheet` of
`tests/acts` and the cell of the help of xp read the drawn texts of each look against
`tests/keysheet/words.table`.

The key action `give` is the same on every window manager. A binding
`give: NAME` gives the focused window to the window manager `NAME`.
`chora_kit::give::focused(windows, to)` implements it: it queries the
focused window and reads its owner. A window of the plugin goes through
`Windows::hand`, which does what `window.give` does: `Conn::give`, then
the bookkeeping and the relayout of the plugin. It refuses a window that
the plugin does not know, and a give to the window manager that owns
the window already. A window of another window manager goes through
`methods.call` to `window.give` of its owner, because a key has one
holder (D55), whoever owns the focused window; the call waits 2 seconds
at most. Without a focused window or an owner, or when the owner is gone
or refuses, the action fails and only logs. A new window manager implements `chora_kit::give::Windows` with
`conn`, `has` and `hand`, and binds the key with one line:

```rust
impl give::Windows for MyWm {
    fn conn(&mut self) -> &mut Conn { &mut self.rt.conn }
    fn has(&self, surface: &str) -> bool { self.windows.contains(surface) }
    fn hand(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        self.give_and_relayout(surface, to)
    }
}
```

The table `chora_kit::give::KEYS` holds the default keys: `Super+Alt+1`
for `tiling`, `Super+Alt+2` for `xp`, `Super+Alt+3` for `mc` and
`Super+Alt+4` for `construct`. tiling, xp, mc and construct grab them
with `Runtime::give_keys` and `Runtime::grab_give_keys`, so a settings
file without give bindings has them too. A key that another client holds
stays free: the plugin tries again after an event, every 2 seconds at
most, so the keys pass to the next window manager when their holder
leaves. The holder is the window manager that started first, and it
serves the keys for every window. A binding `give: NAME` of the settings
of tiling or mc grabs another key, which that window manager holds.

A window manager ignores a key that came from `input.inject`, as for every
binding ([Injected keys](configuration.md#injected-keys)), so the give key
needs a real key press outside tests. Automation and agents call the
privileged `window.give` of the owner, or `choractl give`.

`tests/gate-handover-matrix.sh` injects the key for every pair with the
test setting on and construct as the holder, since it starts first. `tests/gate-give-holders.sh`
repeats two pairs with xp, tiling and mc as the holder, one for a window
of the holder and one for a window of another manager that the holder
forwards, and the gate fails when a manager other than the holder serves
a key. A last run has the setting off and expects that an injected give
key gives nothing.

### A give during a drag

A window manager can hand a window over while the user still drags it,
so that the window leaves its area with the button down. Its transaction
holds a `remove` with `to` and a `give_grab` with the same `surface` and
`to`. When the transaction applies, the core moves the pointer grab to
`to`: the receiver gets `surface.detached`, then `input.button` with the
binding `move`, the state `pressed`, the `surface` and `grab`, then
`input.moved` and the release as for any move. The giver hears no more
of that button. A drag that started through a pane of a virtual output
leaves that pane with the give: the receiver gets the point under the
pointer on the screen. The receiver attaches the window and goes on with the
drag from `grab`: `point`, `velocity` and the state of an effect in
`wobble`.

The core refuses the whole transaction unless all of this holds:

- the giver and `to` hold a claim, and neither is confined; the giver
  also answers no method call of a confined caller at that time;
- no other client holds a button of the pointer;
- the giver holds the button press: the grab of a button binding or of
  `move`, or a press on one of its own nodes;
- that press drags `surface`: the window asked for the move, was under
  the pointer at the press of the binding, or sits in the group of the
  pressed node, as under a title bar;
- the user made that button press and still holds the button; any
  injected input after it, also a move of the pointer or a key, ends
  this;
- the pointer is on an output, and `to` grabbed `move`;
- `point` and `velocity` are finite, and `wobble` has at most 16 kB as
  JSON.

The core checks this twice: when the transaction arrives, before any
command runs, and again when it applies, since a transaction can wait
for its clients. At the second check the button press must be the one of
the first; when the user let go and pressed again in between, or any
rule fails by then, the whole transaction fails with an error, and the
window and the drag stay with the giver.

The core passes `velocity` and `wobble` on unread. `chora-xp` sends the
speed of the pointer, smoothed over its last moves, as `velocity`; no
window manager of the repository reads it yet.

`window.give` of every window manager takes `grab` and sends the
`give_grab`. `chora-tiling` and `chora-xp` add the springs of their
wobble as `wobble` (`offsets` and `velocity` of the 16 control points)
unless the caller sent some, and stop their own drag. `chora-tiling`
goes on with a drag that it receives: the window sits with `point`,
kept inside the window, under the pointer and wobbles on from the
springs. `chora-construct` grabs `move` too, while the camera
is in no window; inside a window a press of `move` goes to that window,
so a window that draws its own title bar keeps its click. A window that
comes with its drag becomes a pane, moved so that `point` is under the
pointer, and the moves and the release of `move` drag and drop the pane
as a drag with the modifier does. The pane of an own window wobbles on
with a depth, and the camera stays where it is: it leaves a window
that it is in, and a pane with a corner behind the eye goes ahead of it
first. A pane of an own window that a drag drops over a resting face of
the cube goes back: the construct gives the window to the window
manager whose claim holds the drop point on the output of that face, as
a drop on a screen does, and asks it, with `window.move` and `at`, to
put it there. `window.move` of `chora-xp` is privileged, and the
construct calls it as a free client of the main socket. A construct on
a client socket or a confined connection never gets there: the core
refuses its virtual outputs, so `cube.open` fails with code 9, and
without a face it pulls no window out and drops none on one. If the
call still fails, the window stays a window of the manager that got
it, at the place that manager chose, and the construct logs the error. So a move from face to face looks like a move inside that window
manager. `chora-xp` goes on with a drag that it receives, as
`chora-tiling` does. `chora-mc` grabs no `move` and so receives no drag.

`chora-xp` gives by itself on a virtual output: when the drag of a title
bar is more than 8 pixels outside the output where it started, the
window goes with the drag
to the owner of that output, the client that shows it as a pane. When
the core refuses, as for an injected drag, the window stays with
`chora-xp` for the rest of the drag.

A gate has no real pointer. The flag `--test-injected-press-is-real` of
the core, valid only right after `--headless SPECS`, makes an injected
key or button press count as a press of the user: for `give_grab`, for
the choice of the window manager of a new window (see
[Window managers](#window-managers)), and as the act of the person that
an activation token carries, so that a token minted after an injected
`Super+a` gives the chat field the keyboard, and for a drag, which stays
on the screen or behind the pane where it started. Injected input also moves
and drops the drag and drop of a client there. The `pointer.pressed` of
such a press on a node has no `injected`, so a gate can click the
answer button of a question. It also turns off the rule that no input was injected
since the press, as every input of a gate is injected. The core logs a
warning at its start, and no child inherits the mode, as it is no
variable of the environment. It is for tests.
`tests/gate-construct-pull.sh` pulls a window out of a face of the cube
with it, and checks without it that the core refuses the give of an
injected drag. `tests/gate-click-routes.sh` checks both for the click
that chooses a window manager, and `tests/gate-chat-keys.sh` for the
keyboard of the chat field.

The grab ends when its receiver disconnects, and when the receiver does
not own the window and no reservation keeps the window for it, for
example 5 seconds after the give. In the second case the receiver gets
`input.button` with `move` and `released`; the release of the button
itself then reaches no client.

## Selectors

A selector finds nodes: `id:work`, `kind:surface`, `owner:tiling`,
`app_id:firefox`, `title:"make test"` (exact), `title~:Inbox` (contains),
`meta:role=editor`. Conditions separated by spaces must all match. A value
with spaces goes in double quotes. An empty selector or `*` matches every
node. Selectors work in queries only. A query returns all current matches,
or an empty list. It always sees the current titles.

`scene.query` also takes a JSON filter next to the selector: `{"selector":
"kind:surface", "filter": {"owner": "tiling", "focused": true}}`. The
fields are `owner`, `kind`, `app_id`, `focused: true`, `visible: true` and
`output: "NAME"`. All of them must match, and so must the selector.
`focused` keeps the surface with the keyboard focus and the node of
`focus_node`. `visible` keeps nodes that show on some output,
`output` nodes that show on that one. Both read the `rects` of the
result, so an invisible node matches neither. An empty filter matches
everything;
`focused` and `visible` filter only when true. Unknown fields fail.

`choractl wait SELECTOR` polls the query every 100 ms until something
matches, then prints the matches as one JSON line and exits 0. `--gone`
waits until nothing matches. `--visible` counts only the nodes that show
on some output, as the `visible` filter of `scene.query` does. `--timeout
SECS` limits the wait, 10 seconds by default; a timeout exits 1 with the
reason on stderr.

## Boxes

`scene.boxes` answers what each output shows, as boxes, for checks such
as overlapping text or the seams of a cube. It is read-only, holds no
policy and changes nothing. The answer maps each output name, virtual
outputs too, to `size`, its logical size, and `boxes`, bottom first in
the order the output stacks them:

```json
{"HEADLESS-1": {"size": [1280, 800], "boxes": [
  {"node": "bar", "kind": "rect", "owner": "xp", "layer": "scene",
   "rect": [0, 770, 1280, 30], "opaque": true},
  {"node": "clock", "kind": "text", "owner": "mc", "layer": "overlay",
   "rect": [1200, 776, 62, 19], "opaque": false, "text": "12:04",
   "font_size": 16}]}}
```

| Field | Meaning |
|-------|---------|
| `node`, `kind`, `owner` | the node, its kind and the client name of its owner; a layer surface has `namespace` instead |
| `layer` | `background` and `bottom` (layer surfaces below the scene), `scene` (the nodes below the root, through the camera), `overlay` (the nodes under `screen:NAME`), `top` and `shell_overlay` (layer surfaces above) |
| `order` | for a node under `root`: the `order` of the root group that holds it |
| `rect` | `[x, y, w, h]` in logical pixels of the output, the same box as the `rects` of `scene.query` |
| `opaque` | `true` for a window, or a rect with an opaque fill, square corners and no backdrop, each at full opacity after its ancestors; images, text, shaders and layer surfaces are never opaque |
| `corners` | for a node that draws as a plane, or a node in a 3D context: the corners of its size after its transforms, the camera and the perspective, top left, top right, bottom right, bottom left; left out when a corner lies at or behind the near plane |
| `text`, `font_size` | for a text node: its text and its font size in its own logical pixels |

A node that is hidden, fully clear or outside the output has no box on
it. A client socket gets only its own nodes and no layer surface, as with
`scene.query`. Text that a plugin paints into an image is not a text
node; a plugin reports such runs in the `texts` of its `state.get`.

## Events

| Event | Data |
|-------|------|
| `surface.created` | a toplevel waits for a plugin: surface id, `app_id`, title, and `decoration`: `server` when the client asked for a frame of the plugins through `xdg-decoration`, `client` when it draws its own. `to` names the window manager that the core reserved it for (see [Window managers](#window-managers)). `pid` is the process of the client as the socket reports it, a hint that a pid namespace can hide; `token` is the activation token that mapped the surface, when one did, and `asked: true` that it carries the last press of the person, a command of theirs or a press that the program with the token got, and that they pressed nothing since: they asked for this window, so a look may give it the keyboard over a field that has it. A command of theirs counts for 5 minutes, as a program may start slowly and they wait for it. `pressed_ms` says of every window how many milliseconds ago the person last pressed a key or a button, wherever that was, so that a look knows whether they went on since something that it saw; absent when they never did, after an injected press, behind the lock, and in cores before it. A token only reaches this event when the client asked for activation before its first commit. An activation in the same batch of requests counts too, as in foot. The core sends the event at the end of that batch. `parent` is the surface of the xdg parent of a dialog, as it is at the first commit, when it has one, also of a dialog that another client opens for a window through `xdg-foreign`, as the desktop portal does for a file; a later parent comes with `surface.changed`. `fixed: true` says that the smallest and the largest size of the window are one, so that it cannot change its size; absent else, and many programs say it only with their first picture, in `surface.changed`. |
| `surface.changed` | surface id, `app_id`, title, size, `decoration`, `parent` and `fixed` (as in `surface.created`), after any of them changed; `parent` is the surface of the xdg parent now, and absent without one: the desktop portal names the window that asks only after the first commit of its dialog; never before the `surface.created` of the surface, which holds what it is by then |
| `surface.destroyed`, `surface.detached` | surface id. `surface.destroyed` follows only a `surface.created`. A toplevel that its client unmaps with a commit without a buffer also counts as destroyed. At its next initial commit, the core sends `surface.created` with the same id. After a `remove` with `to`, only `to` gets `surface.detached`. When `to` disconnects, or does not attach the surface within 5 seconds, the surface is free again, and all clients get `surface.detached`. With `resume`, a disconnect frees it at the end of the grace time. |
| `focus.changed` | the focused surface changed, by a `focus` of a client or by the core: `surface`, or `null`. Window managers draw their frames from it (D55). A node that takes the keyboard with `focus_node` sends none: the focused surface stays, and the keyboard returns to it when the node lets go. |
| `focus.node` | a node took the keyboard with `focus_node`, or no node has it any more (its client let go, a click, the lock until the unlock, its client went): `node` and its `owner`, or both `null`. The focused surface stays, so a window manager whose window is that surface learns here that another client holds the keys meanwhile, and says so in `state.get` (one holder, I3). |
| `surface.requested` | surface id and `request`: `activate`, `close`, `fullscreen`, `unfullscreen`, `maximize`, `unmaximize` or `minimize`; a client or a taskbar asks, and plugins decide. `output` names the output that it wants for a `fullscreen`, when it names one; a plugin may use it. `asked: true` on an `activate` says that the person stands behind it and pressed nothing since: a taskbar asks, the activation token names the last press that its client got, or it answers their last command, a click on a node or a bar or a start whose token still waits, for at most 10 s. Without `asked`, the client asks on its own, maybe while the person types elsewhere, so a look only marks the window |
| `node.requested` | a client asks to change a node of another client: `node`, the asking `client`, `action` and `args`. The actions are `focus`, `move`, `resize`, `close` and `update`, with the arguments of the command; the arguments of `update` are its props. The core checks the props before it sends the request. Only the owner of the node gets it, and decides by doing the change or not (D31). An `update` of an owner that does not subscribe to `node.requested` fails with the error `belongs to`. Other changes of a foreign node stay refused. |
| `input.key` | the grabbed `binding` and its `state`: `pressed` each time its key goes down with its modifiers, `released` once when Ctrl, Alt or Super of the binding goes up; the press of a button or key binding of another client ends a binding of a lone modifier, such as `Super+Super_L`, without a `released`, so a drag or a chord with Super is no tap of Super; `injected: true` when the key came from `input.inject`, which a client that takes a key for the user, such as a confirmation, must ignore (see [IPC methods](#ipc-methods)) |
| `input.ungrabbed` | a grab ended, with `input.ungrab`, with its connection (exit or crash of the holder) or with the revoke of `input.grab-any`: the `binding` as the client grabbed it, to every connection that subscribed to it (D117). A client that was refused a binding because another client holds it asks again on it. A `move` grab is not told. A button binding that window managers share (D55) is told while another window manager still holds it, so a client that hears the event may not get the binding yet and must be ready for another refusal |
| `input.button`, `input.moved` | the button of a grabbed button binding went down or up, or the pointer moved while it is down: `binding`, `state` (not for `input.moved`), `position` in scene coordinates, `output` and `local`, the position in the output; at the press of `move`, `surface`, the window that asked for the move, and after a `give_grab` also `grab` with `point`, `velocity` and `wobble` as the giver sent them; only to the connection of the grab; `injected: true` (absent otherwise) when the press of the grab, or for `input.moved` the move, came from `input.inject`, which a window manager that takes a drag for the user must ignore |
| `node.key` | a key while a node of the client has the keyboard focus: node, keysym name, Linux code, state, modifiers and text (see [Keyboard focus of nodes](#keyboard-focus-of-nodes)) |
| `pointer.entered`, `pointer.left` | the pointer came over or left the top node under it that takes input: node, and for `pointer.entered` `moved`: false when the scene moved under a pointer that stood still; not during a drag of a node, while a menu of a program is open or while locked; `pointer.entered` has `injected: true` when the move of the pointer came from `input.inject`, which a client that takes a hover for the user, such as a window manager that focuses the window under the pointer, must ignore; `pointer.left` has no flag, as it only ends a hover |
| `pointer.pressed` | a button went down over a node that takes input: node, Linux button code, position in scene coordinates, or in output coordinates for a node under `screen:NAME`, `local`, the point in the coordinates of the node (the geometry origin for a window), and the `modifiers` that are down; `injected: true` when the press came from `input.inject` (absent otherwise), which a client that takes a press for the user must ignore |
| `pointer.moved`, `pointer.released` | after a press over a rect or an image, until the button goes up: node, position, `local`, modifiers and `time`, the time of the input in milliseconds of the monotonic clock, from which a client takes the speed of a drag. `time` is a 32-bit count: it starts again at 0 after 2^32 ms, about 49.7 days, so a client compares only the times of one press. A move that follows a change of the scene under a pointer that rests has the time of the last input. A `time` of 0 means that the time is not known, and a client uses its own clock then; `pointer.released` with the button. `injected: true` marks a move or a release that came from `input.inject`; a client that takes a drag for the user ignores it. `local` is the point of the plane of the node that the pointer shows, also outside the node; it stays at the last point while the plane shows the pointer behind the eye, and each coordinate stops at 10^6 near the horizon of the plane; for a node with a mesh, `local` is the point of the flat quad of its size under its transform, in a press as in a drag |
| `pointer.scroll` | the wheel or the touchpad scrolled over a rect, an image or a shader node: node, position, `dx` and `dy` in logical pixels, `discrete` wheel steps, `source` (`wheel`, `finger`, `continuous` or `wheel_tilt`) and modifiers; only to the owner of the node; `injected: true` when the scroll came from `input.inject`, which a client that takes a scroll for the user must ignore |
| `animation.done` | the `node` whose animation reached its targets, or the `output` whose camera did |
| `effect.failed` | the shader of an effect failed after a change of its file; the single field `error` holds the path and the log, and the effect keeps its last working version |
| `layers.dropped` | the layers of these `nodes` did not fit into the pixel budget of a frame of the `output` and stay out of it; sent when the list changes, and an empty list means that all show again; `keyboard` names the surface node with the keyboard focus when one of these nodes holds it, so that the person types into a window that shows nothing; the core leaves the focus there, and the window manager of that window may move it |
| `effects.dropped` | the watchdog removed the effects, the meshes, the backdrops and the shaders of shader nodes of `client`, so a glass rect shows its plain tint and a shader node that reads one node texture shows it as it is; a perspective stays, because frames were slow for two seconds and its visible nodes cost the most; if frames stay slow and that client's own load reaches the owner budget (D57), the core disconnects it and removes its nodes, also with `keep_nodes` or `resume`; below the budget the slowdown is shared, the effects of all clients go and none is disconnected |
| `output.changed` | output name, layout position and size, scale, camera, and the work area: the scene area that the output shows without panels and reserves; `default_work_area` is the same area as the default camera shows it, the place for windows that a camera move should not move |
| `output.removed` | output name |
| `output.pressed` | a button went down on an output, over whatever is there, a window, a panel or nothing: `output`, the virtual one under a pane, and `injected: true` when the press came from `input.inject`. A window manager picks the output for the next window from it. The lock screen keeps its presses |
| `session.lock` | the session locked or unlocked: `locked`. The core sends it when the lock takes hold, before the lock screen shows. A lock program that dies leaves the session locked and sends nothing. A client socket or a confined connection never gets it, since it tells when the person is away; `session.state` reads the same |
| `client.connected`, `client.disconnected` | client name |
| `method.called` | another client calls a method that this connection exported: `call` id, `caller`, `method` and `params`, `confined: true` when the connection of the caller is confined (the field is absent otherwise), and `connection`, the number of the connection of the caller, unique while the core runs; only the exporting connection gets it, subscribed or not |
| `NAME.something` | a client emitted it with `events.emit`, for example `voice.state`: `client`, the name of the emitter, and its `data`; only to the connections that name the event or a pattern of it (D65) |

Every event carries `seq`, the count of its connection (D32). Every event
that the core pushes to a connection carries the next number of that
connection, also before `events.subscribe`. The answer of
`events.subscribe` is a snapshot of the current scene, the same list that
`scene.query` gives for all nodes. The snapshot covers the state before
it, the events that follow cover every change after it. A number that
skips tells the client that it missed an event, so it queries again. After
a reconnect a client works from the new snapshot and forgets the old
numbers.

A client emits events of its own with `events.emit` (D65), for example a
voice agent that tells a HUD its state:

```json
{"jsonrpc": "2.0", "id": 7, "method": "events.emit",
 "params": {"event": "voice.state", "data": {"state": "listening"}}}
{"jsonrpc": "2.0", "method": "event",
 "params": {"event": "voice.state", "client": "voice", "data": {"state": "listening"}, "seq": 12}}
```

- The name starts with the client name and a dot. The rest has lowercase
  letters, digits, `_`, `-` and `.`, from a letter, at most 64 bytes. So
  no client sends a core event or the event of another name. A client
  whose name starts as a core namespace, such as `surface` or `output`,
  cannot emit.
- The exception is the shared events of the looks, `look.theme` (`theme`:
  `light` or `dark`) and `look.view` (`pane`: whether the camera of the
  space is in a pane, or `covered`: the outputs that a window on the full
  screen covers). Any client emits them, and the core sets the field
  `look` of their data to the name of the emitter, whatever the client
  sent. A HUD host subscribes to `look.*` once and learns each look by its
  name; a new look needs no change in the host. No other `look.` name is
  accepted.
- `setting.changed` is shared too: the door of the
  [settings of the system](configuration.md#system-settings) tells the
  looks that `chora/settings.yaml` changed, with the `key` and its new
  `value`, and the core sets the field `by` to the emitter. A look reads
  the file again and takes no value from the event, so an event of any
  client only makes the looks read the file. No other `setting.` name is
  accepted.
- A connection subscribes to the name, for example `voice.state`, or to
  a pattern `PREFIX.*`, for example `voice.*`. A pattern also works for
  core events, for example `surface.*`. An empty list means every core
  event, not the events of clients. In `events.subscribe`, a name outside
  the core namespaces is the event of a client, so a typo there is no
  error; a typo in a core name, such as `surface.creatd`, is.
- `data` is any JSON value of at most 64 KiB; `null` when it is missing.
- A client name emits at most 32 events per second, over all its
  connections. The core refuses the rest with code 6 and sends nothing.
  It does not coalesce: after a burst, the client sends its last state
  again.
- Any named client may emit, also through a client socket without
  capabilities: an event reaches only subscribers. Any connection may
  subscribe to the events of other clients, also a client socket; it
  gets them as it gets core events. The emitter gets its own event when
  it subscribed to it.
- Only the main socket lets a client take a free name. A name of a client
  socket is safe from emitters on other sockets (D33).

The response of `scene.apply` reports the result of a transaction. When
the transaction applied, the result is `{"warnings": [...]}`. When it did
not apply, the response is an error.
A warning does not stop the transaction. It tells the client that a
command applied but does not give the result that the client probably
expects (D59). Each warning has a stable `code`, the `node` and a short
`message`:

```json
{"warnings": [{"code": "deaf_surface", "node": "s1",
               "message": "an ancestor has input pass or block, so the surface gets no pointer input"}]}
```

| Code | Cause |
|------|-------|
| `deaf_surface` | an `attach` or a `move` puts a surface under an ancestor with `input: pass` or `block`; the surface gets no pointer input |
| `layer_over_budget` | after a `create`, `update`, `animate`, `attach` or `move`, the layer textures of a layer node and its descendants need more pixels than the budget of one frame on every output; the core counts them at the smallest scale of the outputs. The node is the named node or its outermost layer ancestor that passes the budget, so a child added under a big layer warns for that layer. No frame draws the node |

The pixel budget of a frame is 64 Mi pixels on an output of up to 1920x1200
physical pixels. On a larger output it grows with the pixels, up to 128 Mi.
When it is short, the decorations stay out first: a rect or a shader node
without children that reads no node and no output, and is not in the band
`background`, takes only what the other layers of the frame leave. The
layers that do not fit into a frame because of other layers are no warning:
the event `layers.dropped` tells them when the frame shows.

`choractl apply FILE` reads one list of commands as JSON, from standard
input when the file is `-`. It prints nothing when it applied and the
reason when not, so the exit code is the answer. It prints each warning
on standard error and exits with success. Only `view` and `clients up`
read YAML.
A request that a client makes before its `surface.created` follows
that event. A taskbar asks through `wlr-foreign-toplevel-management`.
The core does not act on a request, also not on `close`. A plugin answers
with commands, for example `close`. A press over a surface reaches its
client as well; a press over a rect or an image goes to plugins only, with
the moves and the release that follow, so that a plugin can drag a window
by its title bar. `modifiers` lists `Ctrl`, `Alt`, `Shift` and `Super` as
they are down, for example for a Ctrl+click.

Scrolling over a surface reaches its client through Wayland. Over a rect,
an image or a shader node, the core sends `pointer.scroll` to the
connections of the owner of the node that subscribed to it, so that a
list of a plugin scrolls:

```json
{"event": "pointer.scroll", "node": "start-menu", "position": [40, 700],
 "dx": 0, "dy": 15, "discrete": [0, 1], "source": "wheel", "modifiers": []}
```

The scene holds at most 16,384 nodes besides the surfaces. The watchdog limits their cost: when
frames stay slow, the effects of the client whose nodes cost the most go, or
the client itself (see `effects.dropped`, and the watchdog of the
[safety layer](architecture.md#safety-layer) for the budget). Later milestones add events for size limits.

## IPC methods

JSON-RPC 2.0, one message per line, on the socket in `CHORA_SOCKET`. A
client sends `hello` first. A method that changes the session or needs a
grant fails before `hello`. `scene.query`, `scene.boxes`, `events.subscribe`,
`output.list`, `clients.list`, `clients.create`, `methods.list`, `camera.release`,
`grants.set`, `grants.revoke` and `grants.list` also work before it,
for tools.

A client may send several requests before it reads their responses: the
core handles every line that one wake of the connection brings, in order,
so the requests cost one round trip and not one each. The responses keep
the ids of the requests; an error answers its request alone. In a plugin,
`chora_kit::conn::Conn::call_all(&[(method, params), ...])` sends them so
and gives one answer per call, in the order of the calls; chora-construct
adds the outputs of the faces of a cube with it, so that `cube.open`
waits for one frame of the core and not for four.

The core opens an admin socket next to the IPC socket, for example
`wayland-1.admin.sock` next to `wayland-1.sock` (D40). It offers all
methods. Only there do `grants.set`, `grants.revoke` and `clients.create`
work. `choractl grant`, `choractl revoke` and `choractl clients create`
use it, and so does `choractl clients up`, which applies the
[clients file](configuration.md#clients-file). `clients.create` answers the
`socket_exists` reason for a socket with the equal capabilities, which stays,
and the `connected` reason for a name that is connected or in its grace time,
whose socket cannot open. An empty or relative `$XDG_CONFIG_HOME` or `$HOME`
does not count. The core answers every request.

| Method | Purpose |
|--------|---------|
| `hello(name, keep_nodes, resume, protocol, features, confined)` | name the client (lowercase letters, digits, `_`, `-` and `.`, from a letter, at most 64 bytes); `keep_nodes` keeps its nodes and cameras after the disconnect, `resume` keeps them for a grace time (see below); `protocol` and `features` say what the client speaks (see [Protocol versions](#protocol-versions)); `confined: true` gives this connection the capability rules of a client socket also on the main socket (see [Client sockets](#client-sockets)), and `choractl mcp` sends it; returns `{"version": ..., "protocol": ..., "features": [...], "software": ...}`, where `software` is `true` when the core renders in software, as on llvmpipe, so that a client can choose a cheaper look |
| `scene.query(selector, filter)` | read nodes |
| `scene.boxes` | read the boxes that each output shows, bottom first (see [Boxes](#boxes)) |
| `scene.apply(commands)` | apply a transaction |
| `events.subscribe(events)` | stream the named events, or all core events for an empty list, as notifications; a name can be the event of a client, such as `voice.state`, or a pattern such as `voice.*` (D65); answers with a snapshot of the scene first (see [Events](#events)); each subscribed connection gets each event, also when several connections share a client name; an unknown core name is refused |
| `events.emit(event, data)` | send an event of this client, named `NAME.something` after its client name, or `look.theme` or `look.view` (the core adds `look` to their data), or `setting.changed` (the core adds `by`), with `data` of at most 64 KiB to its subscribers; at most 32 per second per client name, the rest fails with code 6 (see [Events](#events), D65) |
| `input.grab(binding, anywhere?)` | get the events of a key or a pointer button with modifiers, for example `Super+Return` or `Super+BTN_LEFT`, or `move` for the interactive moves of the own windows; a binding needs Ctrl, Alt or Super unless the client has the capability `input.grab-any`, or the key is a media key below and the client is an unconfined window manager with a claim; window managers with claims on the main socket can share a button binding (D55); `Ctrl+Alt` with a key of the safety layer stays refused either way; an unknown key fails with code -32602; a connection holds at most 1024 grabs, and a further grab fails with code 6; `anywhere: true` marks a give key: a key of it goes to the grab wherever the keyboard is, also while the walk of another look has it, as `Super+Alt+1` to `4` do for the window managers; without the flag the key goes to the walk there (qc8-1); returns the binding as `input.key` and `input.button` name it |
| `input.ungrab(binding)` | end a grab of this connection, and tell the subscribers of `input.ungrabbed`; a grab also ends with its connection, which tells the same |
| `input.inject(events)` | send synthetic input: pointer, buttons, scrolling, keys, shortcuts and text; needs a grant; injected input is no activity for `ext-idle-notify`, so it does not keep the session from locking |
| `input.configure(keyboard, touchpad, mouse)` | set the input devices of the session (D35): `keyboard` has `repeat_rate` (0 to 100 per second, 0 for no repeat) and `repeat_delay` (100 to 5000 ms), which every `wl_keyboard` gets as `repeat_info` and which the keys of nodes follow; `touchpad` (devices that can tap) and `mouse` (the other pointer devices) have `tap`, `natural_scroll`, `left_handed`, `accel_profile` (`flat` or `adaptive`) and `accel_speed` (-1 to 1), which the core sets through libinput on the tty backend, also on devices that come later; the settings last until the session ends; a device that lacks a setting skips it; a missing field keeps its value, so empty params only read; `null` resets a field, the key repeat to the 25 per second and 200 ms of the core, a libinput setting to the default of each device; returns all settings that are set; a value out of range fails with code -32602; a client socket needs the capability `methods.privileged`; the `input` of a view calls it ([Views](configuration.md#views)) |
| `screen.capture(output, node, max_side)` | capture an output or a node as a PNG file; needs a grant |
| `record.step(fps)`, `record.frame(output, pointer)`, `record.stop`, `record.hold(on)` | a recording with a stepped scene clock (see [Recording](#recording)); they work only on the admin socket and only on the headless backend, `choractl record` calls them |
| `camera.release(output)` | take the camera of an output away from its owner, live or gone, without telling it, so that the view goes back to its default and any client can own the camera again; the old owner takes the camera back with its next camera command; works only on the admin socket, `choractl camera release OUTPUT` calls it |
| `grants.set(client, capabilities)`, `grants.revoke(client, capabilities)`, `grants.list` | grant or revoke capabilities for a client name. `choractl grant` and `choractl revoke` call them. `grants.set` and `grants.revoke` work only on the admin socket. A name with a client socket answers code 9, because `clients.yaml` holds its capabilities. For a name of the main socket, `methods.call`, `session.quit`, `methods.privileged` and `activation.token` count only on connections with `confined: true` in their `hello`, such as `choractl mcp`. |
| `clients.create(name, capabilities)` | open the client socket of a name with exactly those capabilities and return its `path` (see [Client sockets](#client-sockets)); equal capabilities keep the socket and give back what the revoke binding took, changed ones recreate it; without `capabilities`, an existing socket keeps its own; only on the admin socket; `choractl clients create NAME` and `choractl clients up` call it |
| `output.list` | list the outputs and their cameras; `in_use` is true for the one that the person works on: the output with the keyboard after a key, else the one under the pointer; `monitor` is the make, model and serial number of the monitor, the same on every connector, and is left out when the monitor does not tell its serial number |
| `render.stats` | what rendering did for each output since it came, virtual outputs too: `outputs` maps each name to `frames`, `damaged_frames` and `passes`, the offscreen renders of its frames (node contents and shader passes; a capture and the blurs of backdrops do not count); the counters only grow, so a caller compares two answers, for example to check that a still scene draws nothing; a client socket or a confined connection gets code 9, since the counters tell when other clients draw; `choractl render-stats` calls it |
| `output.reserve(output, edges)` | leave space at the edges of an output out of its work area while the connection lives, as the exclusive zone of a panel does; `edges` has `top`, `right`, `bottom` and `left` in logical pixels, and no space removes the reserve; a client socket needs the capability `methods.privileged`; returns the output |
| `output.configure(output, scale, transform)` | set the scale or the transform of an output, the first one without `output`; `transform` is `normal`, `90`, `180`, `270`, `flipped`, `flipped-90`, `flipped-180` or `flipped-270`; scale and mode must keep the logical size within 16384 pixels a side; a client socket needs the capability `methods.privileged`; returns the output |
| `output.add(spec)`, `output.remove(output)` | for tests on the headless backend only: add a virtual output `WxH[@SCALE][+X+Y][#SERIAL]`, which returns the output, or remove one, as a monitor plugs in or out; the mode side has 1 to 16384 pixels and `WxH` divided by `SCALE` must stay within 16384 a side and at most 16 outputs are live; other backends and confined connections refuse, and the last output stays; `choractl add-output` and `choractl remove-output` call them. With `virtual: true`, `output.add(spec, virtual)` works on every backend and adds a virtual output `WxH[@SCALE]` that no screen shows: the core names it `VIRTUAL-n` and places it left of and above the screens, `output.list` shows it with `virtual: true` and its `owner`, and it has a `wl_output`, a camera, a work area, an overlay root and layer surfaces, but no pointer, no lock surface that shows and no screen copy; a side has 1 to 4096 pixels, all virtual outputs together at most 2^26 pixels, and at most 16 are live, else code 6; only a free client of the main socket adds one, a client socket or a confined connection gets code 9; only its owner or the admin socket removes it, and it goes when its owner ends, after the grace time of a `resume`; a window whose centre lies in the scene area of the removed output, as its default camera showed it, stays with its window manager for 5 s, or until that one has no connection; if its centre still lies there then, and neither a new virtual output nor a screen shows the window, the core sends its window manager `surface.detached`, removes the window in its name and hands it to the client that gave it to that window manager, else to another window manager, else shows it on the first screen; where the camera of the output looked does not count, and a hidden window in that area stays with its window manager |
| `clients.list` | list the connected client names and the methods that each exported |
| `methods.export(names)` | offer methods of this client to other clients; a connection exports at most 64 methods, each with at most 64 KiB of description and schema; more fails with code 6 |
| `methods.list` | list the methods that clients exported, each with its description, input schema and privileged flag |
| `methods.call(client, method, params)` | call a method of another client; the answer is the result of the method; a client socket needs the capability `methods.call`, and for a privileged method, such as `settings.set`, `settings.reload` or one that the export marks `privileged`, also `methods.privileged`; fails with code 6 when the caller waits for 64 calls or the output buffer of the exporter has no room for the call |
| `methods.return(call, result, error)` | answer a `method.called` event |
| `session.state` | whether the session is locked: `{"locked": ...}`. A client that must know subscribes to `session.lock` first and reads this then, so that it misses no change; a client socket or a confined connection gets code 9 |
| `session.quit` | end chora as Ctrl+Alt+Backspace does, after the answer; a client socket needs the capability `session.quit`, the main socket may always; `choractl quit` calls it |
| `activation.token` | answer an xdg activation token of no client, for `choractl run` (D42, see [Programs](#programs)); the next toplevel that activates with it shows the token in `surface.created`; one use ends it; an unused token of no client is forgotten after 5 minutes, so that the window of a slow program still finds the place of its start, and the oldest when 256 wait; a client socket needs the capability `activation.token`; the token carries the act of the person (a grabbed key or button, a key to a node, a press on a node that is no window, a real press on a layer surface, to the manager of the claim at the point and to the process that started the client of the surface, as a launcher starts fuzzel; a key goes to that process only) when the caller is unconfined, is a connection that received the act (the connection of the grab, a connection of the owner of the node at the press, a connection of that process), handles no method call of a confined caller, the act is under 2 s old and no token carries it yet, and only such a token gives the keyboard to an on-demand layer surface (see [input flow](architecture.md#input-flow)); another token still starts programs |
| `assets.put(name, data)` | store a file in base64 for image nodes, shader nodes and effects; returns its `path` |
| `assets.remove(name)` | remove a file of `assets.put` |

An error has a `code`, a `message` and, where it helps, a machine
readable `data`. [Error codes](#error-codes) lists the stable codes. A
rejected transaction carries `{"command": INDEX}` in `data`, the
position of the failed command in the transaction.

A request is one line of at most 1 MiB (`MAX_LINE`). The core reads a
longer line to its end, answers it with code 6 and the id `null`, and
closes the connection. The core works on the requests of a connection for
about 50 ms in a turn, then the others have theirs. It holds at most 8 MiB (`MAX_OUTPUT`) of
answers and events that a connection did not read yet; a connection that
passes this limit closes, so a client reads its socket while it waits. An
answer that does not fit, for example of a query of all nodes, fails with
code 6 instead, and the connection stays.

The core takes at most 128 connections, at most 16 of one process. The
last 8 go only to a process without a connection, so `choractl` and a
window manager that starts again still connect while one client holds many.
A refused connection gets an error line with code 6 and the reason, `too
many connections: ...`, before the core closes it.

`hello` answers with the version of the core: the crate version and,
for a build in a git checkout, the commit
([Protocol versions](#protocol-versions) has an example and the other two
fields). `chora --version` prints the same version.
The client library of `chora-scene` warns once on stderr when the core is
another build, so `choractl` and the plugins tell why a request fails
after an update.

A connection sends `hello` once, within 5 s. Connections with the same name share their
nodes, so they must agree on `keep_nodes` and `resume`. The core refuses a
`hello` with different values. For example, `choractl --name tiling` fails
while the tiling plugin runs. With `keep_nodes`, `resume` has no effect.
A `hello` with `resume` also fails while another connection of the name
is live. So a second instance of a plugin cannot take the nodes of the
first. The error says that the name is connected.

On the main and the admin socket, a live name belongs to its program: a
`hello` with a name that has a live connection fails with code 7 unless
it comes from the same process or from the same executable, such as a
second `choractl` (review A1). So a script cannot connect as `mc` while
mc runs and use what the name has, such as a claim of the indicator of
the voice agent or a grant. A name without a live connection is free to
any process. Connections of a client socket share their fixed name.

`resume` lets a plugin restart without a loss, for example after a crash
or a change of its configuration. When the last connection of a name
with `resume` closes, the core keeps the nodes of the name for a grace
time of 10 s. It keeps their tree, stacking, properties and `meta`. It
also keeps the surfaces that they hold, the cameras and the assets. The
grabs, the exported methods, the reserves and the keyboard focus of a
node end as at any disconnect, and `client.disconnected` follows at once.

```json
{"jsonrpc": "2.0", "id": 1, "method": "hello", "params": {"name": "wm", "resume": true}}
```

- A `hello` of the same name with `resume` within the grace time gets the
  nodes back. The plugin finds them with `scene.query` and `owner:NAME`.
  When the list is not empty, it rebuilds its model from them instead of
  creating its nodes again.
- A `hello` of the name without `resume` removes the kept nodes first, so
  the client starts as without a grace time.
- After the grace time, the core removes the nodes as at any disconnect:
  the surfaces become detached, and the core sends `surface.detached` for
  each.
- No client of another name can change the kept nodes. Only a name with
  a client socket is safe from other clients that take it (see
  [Client sockets](#client-sockets)).
- A toplevel that maps during the grace time gets `surface.created` as
  usual, and stays without an owner if no other plugin attaches it. The
  resumed plugin takes it as at any start, with a query of `kind:surface`
  for surfaces without an owner.
- The emergency reset and a disconnect of the watchdog end the grace time
  at once.
- The kept nodes stay shown during the grace time: the core does not hide
  them, so a quick restart causes no flicker.

A reserve of `output.reserve` belongs to a connection and ends with it,
also when its client crashes. The reserves of all connections on an
output add up, and count from the edges of the area that the exclusive
zones of layer surfaces leave free. At least one pixel of the work area
stays. `choractl reserve --top 30` holds a reserve until it ends.

A key binding needs Ctrl, Alt or Super, so that typing still works, unless
the client holds `input.grab-any` (D45). A window manager, an
unconfined client that holds a claim, grabs these media keys without a
modifier, as they type nothing: `XF86AudioRaiseVolume`,
`XF86AudioLowerVolume`, `XF86AudioMute`, `XF86AudioMicMute`,
`XF86AudioPlay`, `XF86AudioNext`, `XF86AudioPrev`,
`XF86MonBrightnessUp`, `XF86MonBrightnessDown`, the keys of a remote
without Super, `XF86Back` and `XF86HomePage`, and `Print`. The
bindings of the safety layer, Ctrl+Alt with BackSpace, Escape, i or F1 to
F12, belong to no client. A key binding has one owner at a time. A
window manager whose claims all lie on virtual outputs, as one in a pane
or on a face of a cube, gets its key only where the person is: the
manager that a click on its empty claim chose, else the owner of the
keyboard focus (of a node or a window), else the owner of the smallest
claim under the pointer. Elsewhere the key goes to nobody, not to the
focused window. The keyboard goes before the pointer, which may rest
on another pane while the person types. An injected key follows the
same rule without the pointer, which an injection moves too: with no
click choice and no keyboard focus of a manager it goes to the grab. A pointer button binding has one
owner too, unless each client that grabs it holds a claim and is on the
main socket (D55): then a
press goes to the client of the smallest claim that contains the pointer,
as for a new toplevel, else to the first grab, and the moves and the
release of that press go to the same client. Revoking
`input.grab-any` drops the registrations of grabs that need no modifier
and ends a held one.

A key of a binding is the keysym of the key without Shift, so
`Super+Shift+7` names Shift. A symbol that the layout has only with Shift
needs no Shift in the binding: `Super+slash` is Super, Shift and 7 on a
German keyboard, unless a client binds `Super+Shift+7` itself.

A key grab is held from the press of its key until one of its modifiers
Ctrl, Alt or Super goes up; a grab without any of them ends with the
release of its own key. Shift does not end a key grab. Each press of
the key in that time sends `pressed`; the release of the key sends nothing
and reaches no surface. When the grab ends, the client gets one
`released`. So an Alt+Tab switcher sees Alt
down, Tab, Tab, Alt up as `pressed`, `pressed`, `released`, and knows when
to switch.

A button binding names a pointer button in place of the key: `BTN_LEFT`,
`BTN_RIGHT`, `BTN_MIDDLE`, `BTN_SIDE`, `BTN_EXTRA`, `BTN_FORWARD` or
`BTN_BACK`. It needs Ctrl, Alt or Super too, or `input.grab-any`, so that
a plain click still works. While its button is down, the client of the grab gets the press,
each move and the release, also when the modifiers went up first, and no
surface gets them:

```json
{"event": "input.button", "binding": "Super+BTN_LEFT", "state": "pressed",
 "position": [812, 140], "output": "DP-1", "local": [812, 140]}
{"event": "input.moved", "binding": "Super+BTN_LEFT",
 "position": [830, 152], "output": "DP-1", "local": [830, 152]}
```

A window manager moves a window with `Super+BTN_LEFT` so, wherever the
pointer grabs it.

The binding `move` needs no modifier and takes no button from others: a
window manager that grabs it gets the interactive moves of its own
windows. When a client asks for a move during a press, for example
`xdg_toplevel.move` from its title bar, the owner of the window gets the
press, the moves and the release as `input.button` and `input.moved`
with the binding `move`, and the window gets a leave. The press names
the window in `surface`, so that the window manager drags that window
and not the one under the pointer. Without a grab of
`move`, the press stays with the client. The serial of the move must be
the one of the press that still holds the pointer on that window; a move
with an old serial does nothing.

The core implements `wlr-output-management`, so kanshi and wlr-randr
configure the outputs (see
[Architecture](architecture.md#output-configuration)). `output.configure`
sets the scale and the transform on the same path (D44), for an agent
without wlr-randr. After a new mode, position, transform or scale,
the core sends `output.changed`. For an output that turns off, it sends
`output.removed`, and `output.list` no longer lists the output.

## Error codes

Each failure has a stable code (T2). The negative codes are the JSON-RPC
codes for requests the core cannot route. The positive codes name the
kind of refusal, and a client can act on them without reading the
message.

| code | kind | example |
| --- | --- | --- |
| -32700 | the line is no JSON request | a line without a JSON object |
| -32601 | no method of this name | `scene.drop` |
| -32602 | parameters are missing or invalid | `scene.query` with `"selector": 3` |
| 1 | the request breaks a rule of the scene or of the core | updating a node of another client |
| 2 | a surface node of a transaction is gone | a window closed during the wait |
| 3 | a protocol the core does not speak | a `hello` with `protocol` 2 (D29) |
| 4 | a capability the method needs | `screen.capture` without a grant |
| 5 | an unknown node | `update` of a node id that never existed |
| 6 | a limit of the core is reached | a request longer than 1 MiB |
| 7 | a client name that is taken, or in use with other settings | a `hello` with a name that has a client socket; a `hello` whose `confined`, `keep_nodes` or `resume` differs from a live connection of its name; a `hello` on the main or admin socket with a name that another program has connected (a different process and a different executable); a `hello` with `resume` on a name that is connected |
| 8 | a method of the admin socket | `grants.set` on the main socket |
| 9 | a rule of client sockets | a `hello` with another name on `clients/agent/ipc.sock` |

Code 1 stays for every refusal the table has no own code for, for
example a scene rule. The message always names the rule. A plugin can
ignore code 2. A transaction that a rule of the scene rejects carries
the index of the failed command in `data`; a bad file, shader, asset path or
`give_grab` has only the message.

## Protocol versions

Both sides of the IPC say which protocol they speak (D29). `hello` takes
an optional `protocol`, an integer, and a list `features`. It answers
with the `protocol`, the `features` and the `version` of the core:

```json
{"jsonrpc": "2.0", "id": 1, "method": "hello", "params": {"name": "wm", "protocol": 1, "features": []}}
{"jsonrpc": "2.0", "id": 1, "result": {"version": "0.7.0+1ea0e89", "protocol": 1, "features": []}}
```

The core speaks protocol 1. It refuses a client with a higher protocol
with code 3, and the client must upgrade its core. A lower protocol
works, so an older client keeps running. A missing `protocol` means a
client from before the versioning, and works. Compatible additions
arrive as named features while the protocol stays 1; a breaking change
raises the number. The core answers with its own list, never with a mix.
The client library of `chora-scene` sends its own `protocol` and
`features`. It warns once on stderr when the core answers with another
protocol.

## Grants

`input.inject` and `screen.capture` see or drive the whole session, and
`input.grab-any` lets a client catch keys and buttons without a
modifier, so they need a grant of the user for the client name. A name
with a client socket needs no grant: `clients.create` and
`clients.yaml` give it the capabilities
(D33, D40):

```console
$ choractl grant agent screen.capture input.inject
$ choractl grants
{"agent": ["input.inject", "screen.capture"]}
$ choractl revoke agent
```

A grant lasts until `choractl revoke` or the end of the session. The
emergency reset revokes all grants. A connection through a client socket
instead has exactly the capabilities the socket was opened with. A
recreate with changed capabilities ends the Wayland clients that
connected before it, and so does the reset. Only the admin socket
changes grants. A process of the user on the host reaches the admin
socket too. So a
grant protects against hostile code only when that code sees its client
socket alone, with the gaps that [Client sockets](#client-sockets) lists.
`choractl mcp` offers no tool for grants. On the main socket,
`methods.call`, `activation.token`, `session.quit` and
`methods.privileged` change nothing, except for a connection whose
`hello` has `confined: true`. `choractl mcp` confines its connection, so its
client name, `agent` by default, needs the grants that
[MCP tools](#mcp-tools) names.

## Client sockets

A client socket fixes the name of its clients (D33). `clients.create`
on the admin socket opens `clients/NAME/ipc.sock` below the directory of
the main socket, which has mode 0700. The core refuses a directory that
another user owns, that has group or other bits, or that is a symlink,
and logs the reason. `capabilities` says what a
connection through it may do; `clients.yaml` and `clients up` fill it
in. `choractl clients create agent` prints its path. A program connects
through it with that path in `CHORA_SOCKET`. The main socket then refuses
the name with code 7:

```json
{"jsonrpc": "2.0", "id": 1, "method": "clients.create", "params": {"name": "agent", "capabilities": ["screen.capture"]}}
```

- `clients.create` also opens `clients/NAME/wayland.sock`, a Wayland
  socket for the windows of the client. Its answer has the `path` of the
  IPC socket and the `wayland` path.
- A connection through it says `hello` with that name only.
- It cannot change grants or make client sockets, as these need the
  admin socket.
- It fixes the name, confines the files and narrows the scene. On it,
  `scene.apply` follows these rules. A refusal by one of them has code 9,
  names its rule and carries the index of the command in `data`. The
  rules of the scene keep codes 1, 2, 5 and 6:
  - `focus_node` with a node needs the last press of the user on a node
    or a window of the name. The press counts once, and a key press
    ends it.
  - A name that holds the focus of a node moves it to its other nodes
    without a press.
  - No `create`, `attach` or `move` puts a node under `screen:*` or below it.
  - No `camera` command works.
  - `attach`, `focus`, `close` and `configure` take only a window of its
    own `wayland.sock` or a surface that the name owns. `focus` needs a
    press as `focus_node` does, also to drop the focus.
- `scene.query` on it returns only the nodes of the name and the windows
  of its `wayland.sock`. The `surface.*` events come only for these
  windows.
- A claim of the name gets only the new windows of its `wayland.sock`.
- The socket has exactly the capabilities of its `clients.create`; the
  other methods answer by them. A process that may use the socket
  drives the session as far as they reach.
- `grants.set` and `grants.revoke` answer code 9 for the name: change
  `clients.yaml` and run `choractl clients up`.
- `methods.call` needs the capability `methods.call`,
  `activation.token` the capability `activation.token`,
  `session.quit` the capability `session.quit`, and `input.configure`,
  `output.configure` and `output.reserve` the capability
  `methods.privileged`. A `methods.call` of a privileged
  method also needs `methods.privileged`: `settings.set` and
  `settings.reload` of any client, because plugin settings hold commands
  that the plugin runs and paths that it reads, and each method that its
  export marks `"privileged": true`, such as `app.open` of `chora-mc`.
  Without them they answer code 4.
- The main socket needs none of these capabilities, unless the `hello`
  of the connection has `confined: true`. Then the rules above hold for
  it too, with the grants of its name. A connection can confine itself,
  never free itself. A confined connection of the main socket still sees
  the whole scene in `scene.query` and all surface events.
- The connections of a name are all confined or all free. A connection
  on a client socket counts as confined. A `hello` whose effective
  confinement differs from a live connection of its name fails with code
  7. The event connection of `choractl mcp` is confined too. So a
  confined agent cannot end chora or change the settings of a plugin by
  default.
- A token of `activation.token` belongs to no client. Any window that
  activates with it takes the focus without a press, also a window of the
  client itself. With `methods.call`, a client can also ask a window
  manager for the focus. So both capabilities let a client take the
  keyboard. A window of its `wayland.sock` asks for tokens through
  `xdg-activation`, under the focus rules above.
- Its `image`, `shader` and effect paths name only its own files of
  `assets.put`. The main socket has no such rule, unless the `hello` has
  `confined: true`; `choractl mcp` sets it. A shader path to any file
  would leak its content in a compile error. A confined connection of
  the main socket also has the scene rules of a client socket. It never
  shares a button binding with other grabs by claim, because it could
  claim a little less than an output and so take every press of the
  binding.
- It holds at most 16 connections, and its Wayland socket at most 16
  clients. All client sockets together leave 32 connections to the main
  socket.
- The main socket refuses a `hello` with a name that has a client
  socket, so no client of the main socket takes that name.
- Equal capabilities keep an existing socket. `clients.create` answers
  the `socket_exists` reason with the `path` of that socket. `choractl
  clients create NAME` prints `NAME has a client socket already: PATH`
  on stderr and exits 1. Changed capabilities recreate the socket at
  the same path and disconnect its Wayland clients.
- `clients.create` fails for a name with a connection or in its grace
  time, and beyond 64 client sockets.
- The name has lowercase letters, digits, `_`, `-` and `.`, and starts
  with a letter, at most 64 bytes; `hello` and `clients.create` refuse
  everything else. Its socket path must fit a Unix socket. A second
  `clients.create` of a name takes only other capabilities.
- The emergency reset removes the client sockets, and so does the exit of
  chora.

The callers of `methods.call` are certain only for names with a client
socket.

A Wayland client of `wayland.sock` gets the protocols of the main Wayland
socket, with these exceptions:

- Screencopy and image capture need the grant `screen.capture` of the
  name.
- The input method needs the grant `input.inject`.
- Output management, the session lock, both foreign toplevel protocols,
  the importer of `xdg-foreign`, both data control protocols, the security
  context manager, idle inhibit and idle notify are not
  offered. On Wayland the client cannot lock the session, list the
  windows, control the windows of others, open a socket of its own or
  keep the screen awake. On `ipc.sock`, `focus_node` and `focus` take the
  keyboard only after a press of the user on the client, as a token
  below does.

The layer shell stays, so a panel can run in a container. Such a client
can draw over all windows in the top layer, but the core refuses the
overlay layer. A layer surface of it takes the keyboard on demand at
most, never exclusively. After a click on it, it gets the keys until a
click goes elsewhere. So a full-screen panel can look like a lock screen
and read what the user types into it.

An `xdg-activation` token or a popup grab of such a client needs the
serial of its last key or button press, and never 0. A token also needs
the keyboard focus on the client, and uses the press up. So the client
takes the focus only after input, once per press. Synthetic input from
`input.inject` sets that serial too, so a client with that grant can
create the press itself. When the token is used, it must still be at
most 10 s old and the client must still have the keyboard focus.

The client gets the capabilities of the socket at the time it connects.
A recreate with changed capabilities disconnects it, and so does the
emergency reset. Its frames of screencopy and image capture that wait
then get nothing. Its socket closes at its next request. Its windows carry the name: a query shows it in
`surface.client`. It reads the clipboard only while it has the keyboard
focus: the protocols of clipboard tools are hidden from it.

A container that mounts only its client directory cannot take another
name or give itself capabilities.

## Programs

The core starts no program except its own startup command (D30, D42).
`choractl run` starts programs outside the core, and systemd keeps
plugins running.

`choractl run [--] CMD ARGS...` starts a program outside the core. It
asks the core for an activation token with `activation.token`, or takes
the one in `CHORA_RUN_TOKEN`, which a plugin minted on its own connection
so that it carries the act that the plugin received, and passes it to
the program in `XDG_ACTIVATION_TOKEN`, and in
`DESKTOP_STARTUP_ID` for GTK 3. The children of the program inherit
both variables unless the program removes them, as GTK does after it
read the token. It prints the pid, the unit and the token as one
JSON line while the program runs.

- When `systemctl --user is-system-running` shows a state other than
  `offline`, a user manager runs. `systemd-run --user` then starts the
  program in the transient unit `chora-run-PID-TIME.service`.
  `journalctl --user -u UNIT` shows its output. The unit lives until the
  last process in it ends, so an app that a launcher starts lives on.
  The arguments reach the program literally, without the expansion of
  `$` by systemd.
- This needs systemd 254 or later. When `systemd-run` fails, for example
  because the unit exists already, `run` exits 1 with its error and
  starts nothing.
- The unit gets the environment of the user manager, plus the token.
  `PATH`, `XDG_RUNTIME_DIR`, `WAYLAND_DISPLAY` and `CHORA_SOCKET` get
  the value of the caller, or none when the caller has none. It gets `DISPLAY` and the other
  host session variables only from the caller, never from the user
  manager. It starts in the directory of the caller.
- Without a running user manager, `choractl` starts the program itself,
  with the environment of the caller. The program stays in the process
  group of the caller.
  Its output goes to `/dev/null`, and `unit` is `null`.
- When the unit starts but its `MainPID` stays unknown after a short
  wait, for example because the program ended at once, `pid` is `null`.
  The command never starts the program twice.

A window that activates with the token before its first commit, or in
the same batch, shows the token in `surface.created`. `chora-tiling` and `chora-xp` start apps with
`choractl run` too, so a restart of a window manager leaves its apps
running.

```console
$ choractl run -- foot
{"pid":4343,"token":"a1b2c3d4e5f60718","unit":"chora-run-4342-1761400000123456789.service"}
```

`choractl restart NAME` restarts a plugin with `systemctl --user restart`.
The unit is `chora-NAME-SESSION.service` of a view in this session,
where SESSION is a short hash of `CHORA_SOCKET`. Else it is
`chora-NAME.service` of a flavor (see [Plugins](#plugins)). The flavor
unit counts only in the session whose `WAYLAND_DISPLAY` the user
manager holds, so a nested chora never restarts a plugin of its host.
A name without an active unit is an error: the command exits 1 with the
reason on stderr, and starts nothing. It prints the unit as one JSON
line and calls no core.

```console
$ choractl restart tiling
{"unit":"chora-tiling.service"}
```

## Screen capture

`screen.capture` renders an output, or a node with its descendants, and
answers with a PNG file in base64:

| Parameter | Meaning |
|-----------|---------|
| `output` | the output name; the first output if neither `output` nor `node` is set |
| `node` | a node id, for example a surface or a group |
| `max_side` | shrink the picture until its longer side has at most this many pixels |

The result has the `width` and `height` in pixels, the `scale` in pixels per
logical pixel, the `origin` and the `png`. A pixel at (px, py) shows the
point `origin + (px, py) / scale`: in the logical coordinates of the output,
whose origin is (0, 0), or in the coordinates of the node.

- An output shows as on screen, without the cursor.
- A node shows without its own transform, opacity, mesh and effects, on a
  transparent background, but with its rounded corners, border, clip and
  the shader of a shader node. Its area covers the descendants with a
  size.
- A picture has at most 16 Mi pixels and 8192 pixels a side; a larger one
  shrinks. `max_side` must be at least 1.
- A capture renders the scene again. Layers that the pixel budget of the
  last frame left out of the screen show in the capture; `left_out` names
  them, and `layers.dropped` tells it as it happens.
- A capture fails while the session is locked, and when the PNG file is
  larger than 5 MiB; a smaller `max_side` helps then.

`choractl capture FILE` saves a picture. The name of `--name` needs a
grant, and it must be a name of its own: that of a client socket or of a
running `choractl mcp`, such as `agent`, fails with code 7 (see
[Client sockets](#client-sockets)):

```console
$ choractl grant shots screen.capture
$ choractl --name shots capture --node s1 window.png
```

## Recording

A recording saves frames whose motion does not depend on the speed of
the renderer. It is for demo media and tests of a headless session.

- `record.step(fps)` starts a recording, or moves a running one by one
  frame: the animations of the scene and the `time` of the shaders move
  by exactly `1 / fps` seconds. Between the steps they stand still. The
  answer has the count of the steps as `frame` and the scene time of the
  recording as `time_ms`. `fps` is 1 to 240 and stays the same during a
  recording.
- `record.frame(output, pointer)` answers the picture of an output, as
  `screen.capture` does; the first output if `output` is missing. It
  fails while the session is locked. `pointer` says how the picture
  shows the pointer: `mark` (the default) as the screen does, with no
  cursor and with the mark of injected input; `arrow` with a plain arrow
  at the pointer and without the mark; `none` with neither. The mark
  stays on the screen in every case.
- `record.stop` ends the recording, and so does the end of its
  connection: the clock runs again.
- `record.hold(on)` keeps the scene clock still while no recording
  steps it: with `on` true, the animations and the shader time stand
  still after `record.stop` too, so that the next recording of a take
  goes on where the last one stopped and the time between them is no
  scene time. `on` false lets the clock run again. A hold belongs to no
  connection; it ends with `record.hold`, or with the session.

The four methods work only on the admin socket and only on the headless
backend, because a recording stops the animations of the whole session
and shows every output. One connection records at a time.

A plugin with animations of its own takes their time from
`chora_kit::clock` and exports the method `clock.step(ms, hold)`: it stops the
clock of the plugin at `ms` of the recording and draws one frame;
`null` lets the clock run again. The first step stops the clock where
it is, and the later steps move it on by the difference of their `ms`;
an `ms` below the one before starts anew. A clock that gets no step
for ten seconds runs again, so a recording that ends without `null`,
or a call on a session that nobody records, stops no animation for
long. With `hold`, which `choractl record --hold` sends, it waits ten
minutes, so that a pause of a take on a busy machine moves nothing. The method is privileged.
`chora-construct` exports it for the glide of the camera and the wobble
of the panes.

`choractl record --hold` calls `record.hold` first, so that the stretches
of a take follow each other with no scene time between them.

`choractl record --fps 30 --frames N --out DIR` writes
`DIR/frame-00001.png` and on. A first step stops all clocks. Then, for
each frame, it calls `record.step`, then `clock.step` of every plugin
that exports it, then `record.frame`. A plugin whose parts are programs
of their own, as those of `chora-xp`, names them in its answer
(`{"parts": ["desk", "panel"]}`): they are stepped once more after it, so
that the frame shows what it told them.
At the end, also after a failure, it lets all clocks run again, but not with `--hold`. With
`--pointer arrow` or `--pointer none`, the frames show an arrow or
nothing in place of the mark of injected input. With `--script FILE`,
it sends requests at given frames, before the step of
the frame; the file has one JSON object per line:

```json
{"frame": 12, "method": "input.inject", "params": {"events": [{"pointer_move": {"position": [640, 360]}}]}}
```

The requests go through the admin socket under the client name of
`choractl`, so `input.inject` and `methods.call` need their grants for
that name.

## Input injection

`input.inject` sends a list of events as one request:

<!-- parses: inject -->
```json
{"events": [
  {"pointer_move": {"position": [640, 400], "output": "DP-1"}},
  {"click": {"button": 272}},
  {"text": {"text": "make test\n"}},
  {"shortcut": {"keys": "Super+Return"}}
]}
```

A click on a node needs no client math, whatever pan, zoom or parent
scale the scene shows:

<!-- parses: inject -->
```json
{"events": [
  {"pointer_move": {"node": "menu", "point": [10, 20]}},
  {"click": {"button": 272}}
]}
```

| Event | Fields |
|-------|--------|
| `pointer_move` | `position` in the logical coordinates of the output, as in a capture; `output`, the first one by default; or `node` with `point` inside it |
| `button` | `button`, a Linux code, 272 (left) by default; `state`: `pressed` or `released`; `hold`: a press stays down when the request ends |
| `click` | `button`; presses and releases it |
| `scroll` | `dx` and `dy` in logical pixels; a positive `dy` scrolls down |
| `key` | `key`: a keysym name such as `Return`, or a Linux key code such as 28; `state`; `hold`, as for `button` |
| `shortcut` | `keys`, a binding such as `Ctrl+Shift+t`: the modifiers go down, the key goes down and up, the modifiers go up; a symbol that the layout has only with Shift, as in `Super+question`, takes that Shift |
| `text` | `text`; typed as keys, or committed as a whole to an enabled text input, see below; as keys, a newline presses Return, a tab presses Tab |

- `node` and `point` replace `position`. The core maps the point through
  the same transforms that give the `rects` of a query for the node. The
  point must lie in the box the node draws. An `output` limits the search
  to that output, and a node that shows no such point rejects the
  request.
- The core checks all events before the first one runs. An event that does
  not resolve, for example a character without a key, rejects the request.
- Without an enabled text input at the focus, key names and text use the
  first layout of the keymap. A character then needs a key with Shift or
  `AltGr` at most.
- A focused surface with an enabled text input receives a text as keys when
  the keyboard can type it as it stands: the first layout, no modifier
  down, no newline or tab in the text. Every other text goes whole as one
  commit. The commit carries characters the keymap cannot reach, for
  example German umlauts on a US layout. Some terminals, such as foot,
  drop a commit that crosses a request of their own; keys always arrive.
- Keys and buttons that the events leave down go up at the end of the
  request, so that no key sticks.
- A press with `hold` stays down. A later event of the key or the button
  releases it, in the same request or in a later one.
- Injected keys never reach the safety layer: Ctrl+Alt+BackSpace,
  Ctrl+Alt+Escape, Ctrl+Alt+i and the VT switch do nothing. The grabs of
  plugins see them, and the focused surface gets the rest.
- Every executed request shows the injection mark: a small yellow rect of
  the core next to the pointer, gone 500 ms after the last injected event
  (see [Safety layer](architecture.md#safety-layer)).
- A request has at most 256 events, 4096 characters of text in all and
  32,768 steps, a key press and a release being two. It fails while the
  session is locked.
- With `"dry_run": true` next to `events`, the core checks every event and
  answers ok or the error, without sending input.

`choractl inject` reads the list of events as JSON, for example
`echo '[{"text": {"text": "ls\n"}}]' | choractl --name typist inject` after
`choractl grant typist input.inject`. As for a capture, the name is one of
its own.
`choractl inject --dry-run` checks the events without sending input.

## Plugin methods

A plugin exports methods, and other clients call them by the client name
and the method name, for example `tiling.set_layout`:

```console
$ choractl call tiling set_layout '{"layout": "fair"}'
{"columns": 1, "gap": 4, "layout": "fair", "master_width": 0.5, "masters": 1, "windows": ["s2", "s1"]}
```

The core sends the exporting connection a `method.called` event. Its
`confined` field is `true` when the caller is a client socket or a main
socket connection that said `confined` in `hello`, so an exporter can
refuse such a caller. The
plugin answers with `methods.return`: the same `call` and a `result`, or an
`error` with a `code` and a `message`. The core passes the answer to the
caller. The `Client` of `chora-scene` answers with `Client::answer`.

Each entry of `methods.export` is a plain name, or an object with `name`,
`description`, `input_schema`, `privileged` and `ask`. A method that runs a
command or writes a file sets `"privileged": true`: a caller on a client
socket then needs the capability `methods.privileged` besides
`methods.call`. `settings.set` and `settings.reload` are always
privileged. `methods.list` answers every exported
method as `{"client", "name", "description", "input_schema", "privileged", "ask"}`,
with `null` for description, schema and question of a plain export. `ask` is
the question that a helper puts to the person before the call, one plain
sentence without internal words, such as `Shall I open the cube?`; `{NAME}`
in it is the parameter `NAME`. `privileged` is
`true` for a privileged method, so a caller can ask its user first. The
core passes description and schema through unchanged, and `chora-tiling`
gives one to each of its methods.

- A method name has at most 64 characters: lowercase letters, digits, `_`,
  `-` and `.`, starting with a letter.
- A connection exports at most 64 methods. Another connection of the same
  client name cannot export the same method.
- A call without an answer fails after 10 s, and so does a call whose
  exporter disconnects. A connection has at most 64 calls in flight, and it
  cannot call its own methods.

`chora-tiling` exports these four; [chora-tiling](configuration.md#chora-tiling)
lists all of its methods:

| Method | Parameters | Result |
|--------|------------|--------|
| `set_layout` | `layout` of the current tag: `tile`, `tile_left`, `tile_bottom`, `tile_top`, `fair`, `fair_horizontal`, `spiral`, `dwindle`, `max`, `fullscreen`, `magnifier` or `floating`; `gap` in logical pixels, which stays when the settings change; a missing field keeps its value | the layout, the gap, the gaps in use (`gap_outer` to the edge, `gap_inner` between tiles), `master_width`, `masters` and `columns` of the current tag, the windows that show on the current output, how many of the current tags are `minimized`, and the `keys` of `next_layout` and `restore_minimized` as the key list spells them |
| `get_layout` | `output`, the current one by default | the same |
| `get_tags` | none | `outputs`: for each output its `name`, `focused` when it has the focus, and `tags`: for each tag its number `tag`, `shown`, `focused` (shown on the focused output), `occupied` (a window of the output is on it) and `urgent` (such a window asked for attention); `keys` and `settings`: whether the key list or the settings show |
| `window.give` | `surface`, `to`: a client name, and optionally `grab` with `point`, `velocity` and `wobble` | hands the window to `to` with a `remove` with `to`, and answers with its surface id; with `grab` the drag goes too (see [A give during a drag](#a-give-during-a-drag)) |

Window effects need no API of their own. A window manager that sets
`effects` in its settings sends `mesh` updates for its own nodes through
`chora_kit::effects`, as any owner does; no request to another client is
involved (D58 stays as it is).

A plugin with settings exports `settings.get`, `settings.set` and
`settings.reload` through the runtime of `chora-kit` (D62). `settings.get`
answers all settings. `settings.reload` reads the file again after an
edit by hand, applies it and answers all settings; a wrong file gets the
error `-32602` and changes nothing.
`settings.set` takes a JSON merge patch (RFC 7386) of the settings: an
object merges into the current settings key by key, also in nested
structs and maps, and a list or another value replaces its value, also an
enum such as the action of a binding. The other
settings stay. `null` removes the key: a map such as `bindings` loses that
entry, and a fixed setting takes its default again. So `null` cannot set an
optional setting such as `session.log_off` to none; the file can. The
plugin checks the result, applies it at once and then saves it in its YAML
file in `$XDG_CONFIG_HOME/chora/`: it writes a new file of mode 0600
next to it and renames it over the old one. A symlink there stays, and
the file that it points to gets the settings. `settings.set` answers all
settings. A
wrong value gets the error `-32602` and changes nothing. A change that the
plugin cannot apply is taken back and not saved, also by `settings.reload`. A change that the plugin cannot save
stays applied until the next start, and the caller gets the error. That
includes a file with an edit by hand that no `settings.reload` took.
In `methods.list`, the schema of `settings.set` lists every setting.
On a client socket, `settings.set` and `settings.reload` need the
capability `methods.privileged` besides `methods.call`.

```console
$ choractl call tiling settings.set '{"style": {"opacity": 0.9}}'
$ choractl call tiling settings.set '{"bindings": {"MOD+u": null}}'
$ choractl call tiling settings.reload
```

A plugin that implements `Plugin::state` also exports `state.get`, which
answers what it shows and holds: its windows, the focus, what is open
and what still moves (`busy`). `choractl state mc` prints it. All four
looks answer it. `focus.holder` names the look only while the focus is
on one of its windows or on one of its own nodes (the construct on its
space, mc on its page), else it is null; `focus.surface` names the
window. A field that a look does not fill is left out, never empty. Every
look fills `open`, the menus, popups, dialogs, sheets, launchers and
switchers that show: each entry has `id`, `kind` (`menu`, `popup`,
`dialog`, `sheet`, `launcher` or `switcher`), `modal` and, for a
surface that belongs to a window, `by` (the surface of that window).
The list runs newest first, the order in which Escape shuts the
surfaces: a surface that opens again moves to the front. xp and tiling
add `desks` (counted from 1) and `z`, xp also `title` and `app_id`, and
`left_cube`, the `client` and the `faces` of a cube that went and that it
waits for;
the construct adds `views`, the panes of windows, plugin nodes and
virtual outputs that it shows but does not own. Every look adds the
`origin` of each window: `new`, `given` (another window manager gave it)
or `kept` (over a restart). xp and chora-notify add `texts`, the runs
of text that `chora_draw` painted into their image nodes: `node`,
`text` (the line as drawn, with its ellipsis), `rect` (`[x, y, w, h]`
of its ink in the logical pixels of the node at its own size), `px` (the
font size) and `fg` (RGBA). chora-notify answers `shown`, the
notification on screen with its `id`, `summary`, `body`, the `node` of
its card picture (`notify-card-body`) and the `rect` of the card on its
output (`[x, y, w, h]`); `accepted`, `waiting` and `closed`, the ids
that it took, that wait for their turn and that went; `chat`, the box of
the open chat of the HUD host that the card keeps clear, or null; and an
empty `busy`, since a card shows and goes without an animation.

Every look and the presenter chora-assistant answer `helper`, the state
of the helper machine of the kit (`chora_kit::helper`, from the events
of voice): `no_helper` (no helper exists, or voice does not run; the
voice agent alone is no helper, and its thinking and speaking show only
in the figure), `working` (a helper works, whoever reported after it),
`answered` (no helper works and the latest report of a helper is an
answer: spoken, a question, done or blocked; the voice agent listening
again changes nothing, a new utterance of the person, recording or
transcribing, clears it to `idle` or `listening`, and it is never
`working` after it until a helper works again), else `idle` or
`listening`, by the latest report. chora-assistant, the only presenter
of the helper, adds `door`, the words of a helper door (`No helper`, or
the name and state of the helper that works and reported last, else of
the helper that reported last), which `chora-chat --door` prints for a
panel, and `shown`, the helper surfaces on screen (`hud-figure`,
`hud-card`, `hud-chat`). Each of them hears `voice.state`, `voice.say`
and `voice.remove`, and asks voice for its `state` when it starts and
when voice connects, so that a look that starts after voice says what
the presenter says.

A look built on `chora_kit::wm` (tiling, mc, the construct, xp) emits
`<look>.window` with `{surface, node, phase, rect}` when a window becomes
its own (`opened`), closes (`closed`) or goes to another window manager
(`given`). `node` is the group that carries the window, or the surface
itself where a look has no groups (mc, the construct). `rect` is where
the window showed, or null (mc and the construct tell no rect: their
windows lie in a scene or a pane; xp tells none while the window has no
size yet). Such a look applies a foreign `update` of opacity,
effects and meta (D58) on its windows, on the groups that carry them and
on its root group, without its own meta keys. tiling keeps its restart state
in node meta under the keys `kept.1.*`, xp under `xp.kept`. Its focus
comes from `chora_kit::wm::focus` (tiling, mc): after another window
manager took the keyboard the look holds no focus and sends none until
one of its windows takes it back, and the look's policy names the window
that gets the keyboard after the focused one goes.

```console
$ choractl state mc
```

The cube role (D71): the client that hosts a cube of faces, today the
construct, exports `cube.list`, `cube.turn` and `cube.pull`, and emits
`<client>.cube` with `{front, turning}` whenever the front face or the
turning changes. `cube.list` answers the faces in turn order, each with
its virtual `output`, the client name of its window `manager` and its
`health` (`starting`, `up`, `failed`), and the `front` face, `turning`
and the `mode` (`use` at 1:1, else `navigate`). `cube.turn` takes either
`by` quarter turns, positive to the right, or `to` a face, the short
way, with an optional `ms` a quarter, and answers whether the cube took
the turn: `false` when it is ignored, because a turn runs or `to` names
the front face. `cube.pull` takes the `surface` of a window on a face and
makes it a pane in the space, and answers `{pane}`, the name of the pane,
which `pane.remove` takes; the window goes back to the manager of the
faces when the pane goes. It is refused for a window that is not on a face
and while no cube is open. A look reaches the cube through
`chora_kit::cube`, which finds the exporter with `methods.list`, and
never names the plugin:

```console
$ choractl call construct cube.list
$ choractl call construct cube.turn '{"to": 2}'
```

`chora-xp` exports `start_menu`, `minimize`, `restore`, `activate`,
`turn_to`, `switch`, `window.move`, `windows.float` and `restart`, and its settings: the wallpaper, the taskbar, the
effects, the programs of the start menu and the commands of Log Off and
Turn Off. [The XP flavor](configuration.md#the-xp-flavor) lists them.
Its dialogs change the settings in the same way as `settings.set`.
On the virtual outputs of a cube host, `chora-xp` is hosted: it finds
the host by the cube role, the pager of each face calls `cube.turn` with
`to`, and the host holds the keys and the drag of the turn. When the host
disconnects, `chora-xp` goes flat on the screens, with the windows of each
face on the desktop of that face, and when the host lists the same faces
again, the windows go back to them. On virtual outputs without a host, there is no desk switch. The
method `restart` runs `chora-xp` again, which also reads the file again:

```console
$ choractl call xp settings.set '{"effects": {"wobbly": false, "sounds": false}}'
```

`chora-notify` connects as `notify` and is the one server of notices:
a look calls these two through `chora_kit::notice` and draws none of its
own. The ids are the ones of `org.freedesktop.Notifications` on the
session bus, so a `notify.close` of an id that a bus client got closes
that notification too. Without the bus name (another server owns it, or
there is no session bus) the two methods still serve the plugins.

| Method | Parameters | Result |
|--------|------------|--------|
| `notify.show` | `summary`, the bold title (required); `body`, the text under it; `app`, the caller; `icon`, a name of the icon theme or a path; `replaces`, the id of an earlier notice to replace in place, or null (a notice with the same words that still shows or waits is replaced all the same); `expire_ms`, how long it shows: `-1` (the default) for the shortest time of the settings, another time is kept as it is, and such a notice shows at once, before the one on screen, which comes back after it; `0` until a click; `urgency`, `normal` or `critical` (a critical one stays until a click, whatever `expire_ms` says) | `{id}`, the id of the notice; it shows after the cards before it, a critical one after the card on screen; one that ends by itself waits for no click, only for the turn of each critical one, the shortest time |
| `notify.close` | `id` | null; the notice goes, from the screen or from the queue |
| `notify.press` | `id` | null; what a click on the card does: the default action of the notice, then it goes |
| `notify.print` | `view`, the client name and look of a view, `on` and `folded` | null; while `on`, no card shows as long as the look of the view is on the screen; `folded`, optional: the view shows only that some wait, and the time of a notice starts when it comes into sight; the view hears `notify.changed` with `view` and `notices`, each with `id`, `summary`, `body` and `urgent`. It ends when the view goes |
| `clock.step` | `ms`, `hold` | null; privileged: `choractl record` calls it for each frame, and a card goes in the time of the recording |

The event `notify.closed` tells the end of each notice: its `id`, and
`pressed`, whether a person clicked the card or `notify.press` stood for it. A
script that shows a notice opens what the notice names itself, so a notice
gives no client a right that it does not have
(`flavors/shared/notice.sh`).

```console
$ choractl call notify notify.show '{"app": "me", "summary": "Saved", "body": "notes.md"}'
{"id": 3}
$ choractl call notify notify.close '{"id": 3}'
```

## Plugins

A plugin is a client with a
[manifest](configuration.md#plugin-manifests). `choractl view load` reads the
manifest of each plugin of a view, starts a plugin that does not run and
passes it its `config` ([Views](configuration.md#views)). The start goes
through `choractl run`. With a user manager, the unit
`chora-NAME-SESSION.service` restarts the plugin when it fails. It
carries the session, so that every chora on the same user manager
starts its own plugins. A flavor starts its plugins as its own systemd
units `chora-NAME.service` instead. A view whose plugin unit runs
already, for example while the plugin starts, waits for that plugin.
`choractl view load` works only from the main socket: a view connects
as `view-NAME`, and a client socket refuses any name but its own.
The MCP tools `load_view`, `save_view` and `unload_view` confine the
connection `view-NAME` as `choractl mcp` confines its own. So the
rules above hold for it with the grants of `view-NAME`: `input` needs
`methods.privileged`, a plugin start `activation.token` and a `config`
`methods.call`. A view of nodes only needs no grant. The user grants
them to the name of a view that an agent may load in full.

## MCP tools

`choractl mcp` serves the API as MCP tools over stdio (D34). It connects
as the client `agent`, or under `--name`. An MCP client starts it, for
example in the `.mcp.json` of Claude Code:

```json
{"mcpServers": {"chora": {"command": "choractl", "args": ["--name", "agent", "mcp"]}}}
```

`choractl mcp` connects with `keep_nodes`, so the nodes of the agent stay
after the server stops. After a restart, the agent removes its own old
nodes that it does not need (D61).

| Tool | Purpose |
|------|---------|
| `describe_screen` | a screenshot of an output, at most 1280 pixels a side by default, and in words: the outputs, the windows with their positions in scene coordinates and sizes, and the plugins with their methods |
| `capture` | a picture of an output or of a node, as `screen.capture`, at most 1920 pixels a side by default |
| `query_scene` | the nodes of a selector |
| `apply_commands` | a transaction; the answer is `applied`, and the warnings of `scene.apply` as JSON when there are some |
| `list_plugins` | the connected clients and their methods |
| `call_method` | a method of a plugin, for example `tiling.set_layout` |
| `inject_input` | synthetic input, as `input.inject` |
| `load_view`, `save_view`, `unload_view` | the views of [Configuration](configuration.md#views), by name only |
| `run_program` | start a program as `choractl run` does, on the machine of the MCP server; answers pid, unit and token, or the error of the start; the output of the program never comes back |
| `reserve_space` | space at the edges of an output, as `output.reserve`, while the server runs |
| `configure_output` | the scale or the transform of an output, as `output.configure` |
| `switch_look` | switch the screen to a look (`tiling`, `xp`, `mc` or `construct`): every window of the other looks goes there through the `window.give` of its owner, as the keys `Super+Alt+1` to `4` do for one window; answers what moved, or that the look does not run; no window is lost, a window that does not arrive is an error |
| `open_desktop` | open the desktop of a look with the focused window alone, the same switch for one window; the other windows stay |
| `get_settings`, `set_setting` | the settings of the system, as `choractl get` and `choractl set` ([Configuration](configuration.md#system-settings)): `set_setting` takes `key` and `value`, saves, tells the looks and answers both |
| `put_asset` | a file for image nodes, shader nodes and effects, as `assets.put`: `name`, and `text` for a shader or `base64` for a PNG; returns the path |
| `subscribe_events` | start to collect events, and grab keys and buttons; `events` and `keys` as in `events.subscribe` and `input.grab`; replaces the current subscription, which stays if the new one fails |
| `wait_events` | the collected events: waits up to `timeout_ms` (5000 by default, at most 30000) for the first one, and returns at most `max` (50 by default, at most 500, 0 takes nothing) |

The input schemas of `apply_commands` and `inject_input` come from the
types of `chora-scene`. They list every command, every input event and
every field, with its description, so the model sees the shape of a call
before the first try. A wrong or unknown argument of `query_scene` or
`describe_screen` is an error that names it. A test checks that the schemas, the types and the
examples of this page agree.

The screenshot of `describe_screen`, `capture` and `inject_input` need
the grants of the client name, for example
`choractl grant agent screen.capture`. Without a grant, `describe_screen`
still describes the scene. No tool grants anything (D40). The connection is
confined, so `call_method` and the tools of plugin methods need the capability
`methods.call`, and privileged methods, such as `settings.set` and
`settings.reload`, also `methods.privileged`. `reserve_space` and
`configure_output` need `methods.privileged` too, and their tools carry
`"privileged": true` in `_meta`. `switch_look` and `open_desktop` need
`methods.call` and `methods.privileged` for the `window.give` that they
call, and carry no flag: the person who says "open a tiling desktop"
asked for it, so the voice agent asks no question. `run_program` needs the grant `activation.token` on
every socket, because a started program can do all that the user can.
On the main socket, `choractl grant agent activation.token` gives it; a
client socket lists it in `clients.yaml`. The program starts where the
MCP server runs, for example inside the container of an agent.

A subscription has a connection of its own under the same client name. A
thread reads its events into a buffer of 1000 events, so the core never
waits for the agent. When the buffer is full, the oldest events go, and
`wait_events` counts them in `dropped`. The grabs of the keys end with
the subscription.

A tool that fails, also on invalid arguments, answers with `isError` and
the reason, so that the model can correct its call. An unknown tool is a
JSON-RPC error.

Every method that a plugin exports is a tool of its own, named
`client.method`, with the description and the input schema of the
export. Its `_meta` has `"privileged": true` for a privileged method, and
its question as `ask`, so that a client of the server can ask its user first. `call_method` stays
for the general case. The tool list answers
fresh on every `tools/list`, so a later `methods.export` needs no
restart. A call of such a tool passes its whole arguments object as the
params of the method.

While the core is not reachable, `tools/list` answers with the built-in
tools alone and logs the reason on stderr. The plugin tools come back with
the next call.

The server answers requests in parallel: a running `wait_events` blocks
no other call. A `notifications/cancelled` ends the wait of
`wait_events` within 100 ms; the cancelled call gets no answer, as the
protocol keeps it.
