# Design: text typed while a program starts (12-30, for January; nothing is built)

**Problem.** Letters typed right after a start go to the window before, or nowhere. It decided the "not yet" of Ivo, Runa, Jonas and Nora.

**Today.** Keys go: safety keys, grabs, focused node, focused window (`crates/chora/src/input.rs:279`). A look could hold the keys on a node of its
own, but hand them on only by `input.inject`: that runs grabs and the layout a second time, a real key can overtake the held ones, and
each look would need a standing right to type into any window. So the order can be kept only in the core.

**B, recommended.** One method, `input.hold {token}`; the look decides when, the core holds and delivers.
- Held after safety keys and grabs: raw code, time, modifiers; the release follows its press.
- When the window started with that token gets the focus, the core hands them over in the same step, without the grabs.
- Ends without delivery: a click, plain Escape (passed on), lock, focus elsewhere, the caller gone, 10 s, 256 keys, another workspace.
- The held keys never leave the core. Asking needs a token that carries an act of the person.
- Core about 180 lines and 200 of tests, API 25, kit 40, each look 15 to 25. mc does not ask after a start by remote (`door_start`).
**C, after B.** The same for the Apps list itself (letters after Super+R), which is a layer and no window: about 80 lines.
**A, not to be built.** The look takes the keys and drops them: no wrong window, but the text is still lost.

**Limits.** A program without a token (X11, or one that hands over to a running instance) gets nothing. A "Restore?" dialog could take a
typed Return. Not while an input method holds the keyboard.

**Owner's word.** If no window comes, what happens to the letters? Proposal: dropped, and the notice "Cannot open" says so.

**Not in this release:** it changes the path of every key press; a bug there is a dead keyboard.
