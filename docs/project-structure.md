# Project structure

The layout of this repository: one Cargo workspace with as few crates as
possible. A module moves into its own crate only when a second consumer
can use it. All of it stays in one repository until 1.0 ([The
cut](#the-cut), D95).

```text
chora/
├── crates/
│   ├── chora-scene/   # scene model, commands, events, selectors, IPC types and client, paths (D101); no Smithay
│   ├── chora/         # the compositor: Smithay, backends, renderer, input, safety, IPC
│   ├── chora-kit/     # building blocks for plugins: the plugin runtime, shared actions, questions, words, the window book (wm), FakeCore (testing), wobbly windows, magic lamp, icons, desktop entries (D96 to D102)
│   ├── chora-draw/    # library of the blocks: asset folders, SVG and text rasterized into image nodes, bubbles (D73)
│   └── choractl/      # CLI over the IPC socket; `choractl mcp` is the MCP bridge
├── plugins/
│   ├── chora-tiling/  # reference plugin: the tags, layouts and bindings of awesome
│   ├── chora-xp/      # stacking window manager in the style of Windows XP; splits into the blocks below (D73)
│   │   ├── desk/      # chora-desk: the wallpaper and the icons of the desktop, started by chora-xp
│   │   ├── panel/     # chora-panel: the taskbar, the start menu and the tooltips, started by chora-xp
│   │   └── stack/     # library of chora-xp: the windows with their frames, and Alt+Tab
│   ├── chora-notify/  # block: notification server, with a neutral asset folder
│   ├── chora-effects/ # effects on the windows, off by default: the burn, on the snapshot flag of shader nodes
│   ├── chora-assistant/ # block: the host of the HUD folders: figure, speech, question card; with the neutral and tiling folders
│   ├── chora-mc/      # experimental: a voice-first desktop, one full-screen scene at a time
│   └── chora-construct/ # experimental: a spatial desktop with panes that float in a space
├── flavors/           # systemd units of the four flavors, the shared scripts; the theme and the asset folders of the XP flavor
├── examples/          # loader prototype and showcase apps over the API
├── demo/              # the scene and the recording of the demo clips; the content is generated, with no asset of a third party
├── services/voice/    # the voice agent and the quadlets of its models
├── dist/              # RPM build script, Fedora build requirements, session files, Quadlet examples
├── tests/             # end-to-end scripts, headless sessions, input probe
├── deny.toml          # cargo-deny: allowed licenses, advisories
├── ruff.toml          # ruff: the rules for the Python in services/voice/
├── docs/              # this documentation (MkDocs)
├── mkdocs.yml
└── Cargo.toml         # workspace, lints
```

## Reasons for this split

- **`chora-scene` has no Smithay dependency.** Tests of the data model and
  the transaction logic need no GPU and no compositor. The core, `choractl`
  and plugins share this one definition of the API.
- **`chora-kit` holds the building blocks that plugins share** and that
  are not part of the API of the core: the IPC and event connection, the
  plugin runtime, the self-computed effects and the freedesktop files.
  Code of one plugin stays in that plugin.
- **Reference plugins are workspace members.** They keep the API honest.
- **`choractl` builds the JSON schemas** from the Rust types at run time, in
  `crates/choractl/src/schema.rs`. The repository does not contain them.
  The MCP tools and the test of the documentation examples then see the
  same contract.

## The cut

D95 is the plan of the repositories and the packages; where D36, D77, the
roadmap or the split of chora-xp say something else, D95 counts. Until 1.0
there is one repository and every plugin needs the exact version of the
core. A split before the API is stable would turn each change of the API
into two pull requests and a release in between.

The first cut after 1.0 has two sides:

| Repository | Holds |
|------------|-------|
| core | `chora`, `chora-scene`, `choractl`, `dist/`, the reference docs, the tests of the core and the shared test library |
| plugins | `chora-kit`, `chora-draw`, `plugins/`, `services/`, `flavors/`, `demo/`, the docs of the looks, the acts and the gates of the looks |

The kit goes with the plugins (D121): it holds code of window managers, and
most changes of it change a plugin too. `choractl` reads the settings file
through `chora_kit::system`; that part moves out of the kit before the cut.

A later cut takes one look out of the second repository when it gets
owners of its own.

`tools/cut-check` keeps the cut possible. The core links nothing of ours
but its API, the kit nothing but that API, no plugin depends on another, and
the breaches that are left are counted in `tools/cut-known.toml`, where a
count only falls. What the cut still needs:

- **One directory per look.** A look lies in three trees today: its crate
  in `plugins/`, its files in `flavors/` and its session files in
  `dist/session/`. Most paths that leave a crate are tests that read their
  own folder in `flavors/`.
- **One package list per plugin.** The RPM list is one block in
  `crates/chora/Cargo.toml`, and `dist/arch/PKGBUILD` has its own.
- **A registry of the looks.** `chora-kit` names the four looks in the
  give keys, the desktop names and the launcher (`give.rs`, `xdg.rs`,
  `launcher.rs`); the looks should tell their names.
- **The shader of the marble.** The core tests it from the folder of
  `chora-construct` (`crates/chora/src/render/marble.rs`).

## Related repositories

| Repository | Role |
|------------|------|
| `secureblue-images` | derived image that installs chora as an additional session |
| `image-builder-action` | builds and signs that image |
| `distrobox-images` | container images for services |
