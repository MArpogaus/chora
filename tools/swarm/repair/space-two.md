# A second screen in construct (owner's word, 12-30: "yes, both")
No findings file. Today the second screen stays black. "Monitors are cameras on one scene" is the rule of the project: the second screen shows the same room through a camera of its own. Study how the scene places outputs (`docs/api.md`,
`crates/chora/src/space.rs`, `output.rs`), how the view of construct is tied to one output, and how tiling and xp follow outputs. Then send the main session a design of one page BEFORE you build: where the second camera stands and what moves
it, on which screen the bar, notices, key bar and key list are, how the keyboard and a window in full view behave when the other screen shows the same window, what happens when a screen goes. Prefer the smallest version that is useful on a
desk: laptop and monitor, a window close up on one and the room or another window on the other. If the core cannot do it without policy or a large change, say so with the numbers. Another session (`swarm/construct`) repairs
`plugins/chora-construct` meanwhile: keep your code in files of its own where you can and rebase on its branch when the main session says so.
