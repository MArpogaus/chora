# Vision and principles

*chora is the space where forms appear.*

## The name

Plato calls the space in which things come into being *chora* (χώρα). chora
is neither form nor matter. It only gives the forms a place. The compositor
works the same way: it has no content and no policy of its own. Plugins,
clients and agents bring the forms.

## The idea

A desktop decides the arrangement of the content: windows, panels,
workspaces. chora takes this decision out of the compositor. chora is a
programmable scene. It works more like a game engine than like a window
manager. The core renders a scene of nodes. One API changes the scene
live.

The motivating use case is agentic interaction. The user talks to an agent,
ideally by voice. The agent arranges the screen for the current task and for
the taste of the user. Examples are a morning view, a data exploration view
and a coding view. The agent changes the arrangement while the user works.

Agents are the motivation, not a requirement. The same scene can host a
pixel-perfect Windows XP desktop, a keyboard-driven tiling setup or a
KDE-like workflow. It can also host a kind of human-machine interaction that
does not exist yet. chora ships none of them. chora makes all of them
possible.

## Principles

1. **Everything is a plugin.** The core has no policy: no layout, no focus
   model, no keybindings, no decorations, no defaults. The window manager is a
   plugin too. A core without plugins shows a black screen.
2. **Safety is the only built-in behavior.** The core keeps an escape hatch
   that no plugin can override: VT switch, quit, and an emergency reset.
   Agents will write broken code live, so this exception is necessary.
3. **Lean core, checked stability.** The core stays small. Features grow
   in plugins, not in the core. A milestone is done only when its gate
   holds (D46).
4. **Reuse before writing.** Wayland protocol handling, rendering, widgets,
   shells and services already exist. chora connects these parts and writes
   only what is missing. Fixes go upstream. Every decision gets a check for
   existing alternatives.
5. **One API for every caller.** Plugins, scripts, the CLI, services and
   agents use the same scene language. An agent can change everything that a
   user can configure, and it can change it live.
6. **Live and real time.** Changes apply while the session runs. They need no
   restart and cause no noticeable latency.
7. **Declarative and versioned.** The configuration is plain text in git:
   views in YAML, and flavors as bundles of files. A diff shows each change.
   An agent can read and write the files easily.
8. **Isolation by default.** Plugins run as separate processes, services in
   containers. Input injection and screen capture through the API need a
   capability that the user gives (D33).

## Layers

1. **The core** draws the scene and keeps the session safe. It has no
   policy. The core is the program `chora` and its API, `chora-scene`,
   and nothing else carries the name. No code of a window manager lies in
   it: `tools/cut-check` refuses a link from it to anything else of ours.
2. **The building blocks** hold the behavior that two looks share, such as
   the windows a look owns, the keyboard focus, dialogs, notices and
   settings. They run inside the plugins, have no colors and name no
   look. What one look uses stays in that look.
3. **A look** is an asset folder, a few values and only the code that is
   truly its own. It stays small, because the blocks do the work.
4. **Agents and people** arrange the result live through the one API.

## Goals

In this order. Within each goal, a flaw in what exists ranks above a new
feature.

1. Reach 1.0: a daily driver on the reference hardware with a stable,
   versioned API (D3). chora runs as an additional session on a Fedora
   host, next to the existing desktops. The concrete host is a derived
   [secureblue](https://secureblue.dev/) image.
2. Make it possible to rebuild any existing workflow and to invent new
   ones, from the building blocks and with little code. The four looks of
   this repository are the proof, not the goal.
3. Let an agent arrange the screen for the task, ideally by voice. A
   coordinator installs and connects plugins and services. The first
   coordinator is the user. A later coordinator is an agent with special
   permissions that can also write new plugins and services.
4. Polish the looks to the pixel.

## Non-goals before 1.0

- A usable desktop out of the box. A flavor can supply one. The core never
  does.
- Agent memory and a local inventory of reusable elements. These form a
  separate, opinionated layer on top of chora.
- Distributions other than Fedora, secureblue and Arch Linux (D14, D49), and NVIDIA
  GPUs (D11).
