# chora-construct style guide

These rules apply to every element that `chora-construct` draws over its
space: the notices, the window list, the pane labels and the help. The
HUD host `chora-assistant` draws the voice HUD and the confirmation
questions with the folder `plugins/chora-construct/hud`, after the
section [Blurred glass](#blurred-glass-the-hud-rework); the rules for
them below are those of the own voice HUD of earlier versions. The
space is a calm 3D void. The light theme has a floor of white polished
marble with soft grey veins, a crisp horizon and a pale sky. The dark
theme has a black void over black polished marble with faint white
veins. The mirror images in the floor blur with
the distance from their pane. Panes float with a fixed turn; walking past one shows it at an angle.
All elements share one visual language: floating glass, few sizes, one
accent and calm motion.

This page gives the rules. The section `style` of
`plugins/chora-construct/construct.yaml` holds the values, as `mc.yaml`
does for `chora-mc`. The tables below show the defaults of that section.
When a value changes, change it in the file and run the contrast test of
rule 5. `plans/construct-hud.md` adds the section.

## Type

1. **Two families.** Inter sets labels and text. DejaVu Sans Mono sets
   data: commands, paths, owners, sizes and the detail of a question.
   Do not add a third family.
2. **Three sizes.** Use only these sizes, in logical pixels:

    | Role | Size | Line | Family and face |
    |------|------|------|-----------------|
    | `label` | 11 | 16 | Inter 500, capitals, letter spacing 0.16 em |
    | `data` | 12 | 16 | DejaVu Sans Mono 400 |
    | `text` | 16 | 24 | Inter 400 |

    A label names a thing or a state, for example `WINDOWS` or
    `LISTENING`. Text is what people read: a spoken sentence, a prompt,
    a window name. Do not use bold, italic or other sizes.

## Colour

3. **Four roles per theme.** `glass` fills a panel. `edge` is the
   hairline of a panel. `text` is for content and the selected row.
   `muted` is for labels, notes and rows that are not selected.

    | Role | Light | Dark |
    |------|-------|------|
    | `glass` | `[1.00, 0.99, 0.975, 0.94]`, a warm white | `[0.04, 0.05, 0.07, 0.86]` |
    | `edge` | `[0.08, 0.09, 0.12, 0.24]` | `[1.00, 1.00, 1.00, 0.16]` |
    | `text` | `[0.08, 0.09, 0.12]` (#14181E) | `[0.93, 0.93, 0.95]` (#ECEEF2) |
    | `muted` | `[0.29, 0.32, 0.38]` (#4A5260) | `[0.64, 0.67, 0.71]` (#A3AAB5) |
    | glow | `accent` at 0.10 | `accent` at 0.22 |

4. **One accent for both themes.** `accent` is `[0.149, 0.502, 0.706]`
   (#2680B4). It colours the state ring, the waveform, the selection
   mark, the glow and the edge of the focused pane. It never colours
   text. Do not use other hues.
5. **Contrast.** Check each colour on the glass over the worst
   background: a black pane and a white pane. The minimum contrast
   ratios of the defaults are:

    | Role | Light | Dark | Threshold |
    |------|-------|------|-----------|
    | `text` | 15.4 | 11.6 | 7.0 |
    | `muted` | 6.8 | 5.7 | 4.5 |
    | `accent` | 3.8 | 3.1 | 3.0 (graphics only) |

    On the bare floor and the sky, `accent` reaches 3.8 or more in both
    themes. A unit test computes these ratios from `construct.yaml` and
    fails below a threshold.

## Glass

6. **The glass panel.** A panel is a rect with the `glass` fill, a
   corner radius of 12 and a hairline of 1 in `edge`. A glow in
   `accent` surrounds it and falls to zero within 16. Panes behind the
   panel do not blur. A node texture of the pane group renders the pane
   shaders without their node textures, so a blur shows empty panes.
   The opacity keeps the text readable instead: 0.94 in the light
   theme, so that the glass over a black pane stays a clean warm white
   (#F0EDEA) and not a flat grey, and 0.86 in the dark theme.
7. **The glow is the only shader.** The rect carries the fill and the
   hairline as core props. A shader node above it draws only the glow,
   the state ring and the waveform. When the watchdog removes the
   shaders, the rect and the text stay readable. A pane label has no
   surface, so it has no glow.

## Space and place

8. **One spacing unit of 8.** Give every padding, gap, line and margin
   as a whole number of units. A panel has a padding of 16. A row of a
   list is 24 high. A screen-fixed element keeps 32 from the edge of the
   output.
9. **Screen-fixed on `screen:OUTPUT`.** The voice HUD, the window list
   and the questions are flat nodes under the group of the space on the
   screen root. They never turn or scale with the camera. The stack from
   the back is: panes, pane labels, voice HUD, window list, question.
10. **Labels sit in the space, drawn flat.** A pane label is one line of
    bare text in `small` 500: no fill, no border, no shadow. It stands
    under the middle of the part of the pane that shows, 8 below the
    lowest point of the bottom edge over it, also for a turned pane. It is
    a flat node, not a projected one, so it stays sharp. The pane ahead,
    or under the pointer, has its name at full opacity, the others at 0.75
    in the light theme and 0.85 in the dark. A name keeps 8 px clear of
    every nearer pane, of the cube, of a cylinder and of the other names:
    the one in focus is placed first, then from near to far, and a name
    without room hides until it has 16 px. The name is the handle of its
    pane: a drag on it moves the pane, a click flies in. The face label of a cube is the
    same bare text over the hints. The person can hide the names: then
    only a pane that the pointer rests on shows its name, and all of them
    while a question is open.
11. **Text only on glass.** Text never sits on the bare space or on a
    pane; the names of rule 10, which stand on the floor alone, are the
    one exception. Every text stays inside its panel, within the padding, as
    the core measures it. A spoken sentence wraps at 480, or narrower on
    a small output, and shows at most two lines. Longer text keeps its
    end and starts with an ellipsis. A question wraps, and its panel
    grows with it. A text that must stay on one line, such as a row of
    the window list or a pane label (at most 320 wide), ends with an
    ellipsis.

## Motion

12. **Calm and short.** An element fades in over 160 ms, with its glow
    rising over 240 ms. It fades out over 120 ms. All motion eases out.
    Use the core `animate` for fades, not frames of the plugin.

    | Motion | Timing |
    |--------|--------|
    | the arc of `thinking` | one turn in 1.2 s |
    | the arc of `working` | one turn in 2.4 s |
    | the pulse of `question` | opacity 0.6 to 1.0, a period of 2 s |
    | the bars of `speaking` | for the `duration_ms` of the sentence |
    | a spoken sentence | stays 2 s after its end, then fades out |

    Do not bounce, scale, slide or flash.

## Contents

13. **What each element shows.**

    | Element | Contents |
    |---------|----------|
    | voice HUD | the state ring; the state as a label; while speaking, the sentence; while thinking or working, the task in `muted` |
    | question | the label `QUESTION`; the prompt in `text`; the whole detail in `data`; the label `ANSWER YES OR NO` |
    | window list | the label `WINDOWS` or `GIVE TO`; per row, the name in `text` and a `muted` note in `data`; an `accent` mark left of the selected row |
    | pane label | the name of the pane, bare, in `text` (rule 10) |

14. **The state never depends on colour or motion alone.** The label
    always names the state. Then the HUD stays clear without shaders and
    for people who do not see the accent.
15. **New elements.** A new element uses the glass panel, the three
    sizes and the four roles. A new role gets a value in the section
    `style` and a rule on this page. Before a merge, capture it at
    1920x1080 and 1280x720, in both themes, over a white and a black
    pane, and compare it with these rules.

## Panes

16. **The focused pane.** The focused pane has full opacity and an accent
    hairline with a soft glow. It is the pane flown into, else the pane
    under the pointer or ahead, as the pane label picks it; none is
    ahead while the keys and the bar go to a cube, and a cube that a
    cylinder hides has neither. The other panes fade into the fog with their distance. While a cube is open
    the fog starts behind the panes beside it, so that they are as clear
    as its faces.
17. **A pane bends as one thing.** With the effect `wobbly`, a dragged
    pane bends in 3D. Its hairline, its glow, its mirror image and its
    shadow follow the bend, so that no gap opens between the content
    and its frame. The pane rests again within about a second. The
    pane label hides while a pane moves.

## Blurred glass (the HUD rework)

This section replaces rules 2, 3, 6, 7, 12 and 13 where they differ.
The own voice HUD of `voice_hud: own` is gone: the HUD host draws the
voice HUD, and `own` is refused. The tokens are
`chora_kit::glass`, which the construct and the host share. A surface
is a rect with the `backdrop` of the core, a blur of 40 and the
saturation of its theme, whose colour is the tint; the host lays its
pictures over such a rect. After the watchdog, and where the core draws
no blur (more than 8 on an output), a surface takes the fallback of rule
19, the strong tint plus 0.08. `chora_kit::glass::BACKDROP` is the one
switch of the blur. The full spec with every value, the states and the
keyboard maps is `design/construct-hud-spec.md` on the log branch, with
mockups rendered over real captures.

18. **One material.** Every surface is glass that blurs what lies
    behind it: a blur of 40, a saturation of 1.8 in the light theme and
    1.6 in the dark, and a faint tint, a cool white at 0.64 in the light
    theme and a graphite at 0.56 in the dark. A white highlight of 1 px
    runs along the top edge inside, an outer hairline of 1 px sets the
    surface off the space, and a soft long shadow lifts it. Panels and
    cards have a radius of 24, rows and fields 16, keycaps 6, and
    capsules are fully round. A capsule up to 40 high takes a short
    shadow, 0 1 2 at 0.06 and 0 4 12 at 0.08, since the long shadow of a
    panel shows under a capsule as a grey smudge three times its height.
19. **The tint adapts.** Where the space behind a surface is too dark
    for the light theme, or too bright for the dark, the tint rises to
    0.82 or 0.84 over 240 ms, so the contrast of rule 5 holds over any
    pane. The question card, the chat, the window list and the help are
    always at that strong tint. Without the blur, the strong tint stands
    alone, and the HUD stays readable.
20. **No buttons.** Actions come from keys, pointer focus and hover.
    A hint shows a key as a keycap and a word, appears only where it
    applies and fades when it is not needed. A hint, a row and a cube
    face answer the pointer, with a hover fill, but carry no button
    chrome. Yes and No of a question stay click targets, as every look
    keeps them, drawn as key segments.
21. **Focus you can see.** The surface or row that has the keyboard
    shows a ring of 2 in the accent with a soft halo. The pointer never
    draws this ring; it shows the hover fill. A chosen row in a list
    has an accent fill at 0.16 in the light theme and 0.30 in the dark.
22. **Three families of places.** Ambient capsules sit at the edges
    and on the pane: the voice island at the top right, which shows only
    with a sentence, a question or the muted mic (owner 12-25),
    the hints at the bottom centre; the notices are cards of `chora-notify`
    in the same glass, under the voice island.
    One more capsule in the top left corner holds the clock and the
    doors, plain words on glass that a click works: `Programs`, `Keys`,
    `Lock`, `Power`, `Screenshot`, the volume word and the word of the
    helper with its state, `atlas · listening`. It hides in a
    face of a cube, whose look has its own doors, and shows again stood
    back from the cube, as in the walk. It hides
    in a pane too: the window there has the whole screen.
    The conversation lives in the right column: the island expands
    into the chat in place, and the question card sits under the
    island and keeps its place when the chat opens. Commands sit in the
    centre over a scrim of 0.48 (light) or 0.56 (dark) alpha, on a strong
    tint of 0.92 so that nothing of the space reads through: the window
    list and the help, each with a search line that filters as the
    person types. Pane labels hide while one of them shows.
23. **Four sizes.** `label` 11, `small` 14 for keys and the pane label,
    `data` 14 in DejaVu Sans Mono, `text` 16, and `display` 24 only for
    the search line of the window list and the help.
24. **Materialise, do not move.** A surface appears over 160 ms while
    its blur rises over 200 ms, and disappears over 120 ms. The island
    grows into the chat over 240 ms. Nothing bounces, slides or scales.
25. **One help for every look.** `Super+F1`, with `Super+/` as a
    silent alias, opens the bindings overlay. `F1` opens it too, in the walk and while a cube stands
    back; in a pane or a face the construct grabs F1 only with the grant
    `input.grab-any`, else F1 reaches the program there and `Super+F1` or the
    hint `All keys` opens the list (the hint names the key that works; in a pane the bar shows `Step back` alone for 3 s after the arrival, owner 12-25; a view
    with nothing in it names the way back, `H Back to the start`). It lists the
    keys that the focused look holds now and the keys shared by every
    look, grouped and searchable. Each window manager declares its keys
    with words through `chora-kit`, so the overlay never lists a key
    that does not work. Each look draws it in its own style: glass here,
    a classic help window in xp, a page in large type in mc, and a dense
    list in tiling.
26. **The start card.** While no pane exists, one glass card stands
    where the first pane will appear: ahead and centred in the output,
    drawn flat, strong tint, 448 wide, radius 24. It has the head
    `Nothing is open yet` in `text`, the line `Start a program. It
    opens here, in front of you.` in `small` and muted, three rows of
    48 high with radius 16 (`Terminal`, `All programs`, `A cube of
    desktops`, each with the keycaps of its key), and a footer with
    `Click a row or press its keys.` and `Super F1 All keys`. The row under
    the pointer has the hover fill at once; a click on a row does what
    its key does. No hint bar shows while the card does. The card fades
    out over 120 ms when the first pane appears, and also while the
    window list, the help, a question, the launcher, a cube or a cylinder
    shows.
27. **A pane is never a slab, and a label is never an id.** A pane whose
    window has no first buffer is clear, with its mirror image and its
    label, and fades in (rule 24) from when the buffer comes, the label after it. The pane label is the window title; while the title is
    empty or only names the program it reads `Terminal` for the terminal
    that the construct started, else the app id as a name, never the id;
    the second one of a name reads `Terminal 2`, and so on.
    A label fades out over 120 ms with its pane, and no label shows in
    use mode. A refused give says `Tiling did not take the window:
    <reason>.` with the display name of the manager.
