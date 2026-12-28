"""What a look can do and its tour does not show.

The list comes from the running look, not from a file: the actions of its bindings (`settings.get`)
and its exported methods (`methods.list`). Shown is what the log of the runtime names
(`chora_kit::acts`, crates/chora-kit/src/runtime.rs): the look got the key or the call. The menus and
dialogs of a look (`[opens]` of `unshown.toml`) are shown when an act opened them. A gap that is meant
stands in `unshown.toml` with its reason; one that is not is red, and so is a row there that the tour
shows after all.

A drawing that the core refuses is red too: the look goes on as if it showed (`refused`)."""

import json
import os
import re
import tomllib

import launch

HERE = os.path.dirname(os.path.abspath(__file__))
REFUSED = re.compile(r"^(?:\S+Z +(?:INFO|WARN|ERROR) )?([\w:-]+): (?:.*[;:] )?command \d+: (?!.*\(code 2\))(.+)$", re.M)
CORE_REFUSED = re.compile(r"chora::ipc: refused conn=\d+ client=\"([^\"]*)\" (code=\d+) command=\d+", re.M)
ACT = re.compile(r"chora_kit::acts: (\S+) (key|press|method) (.+)$")


def action_name(action):
    """The action of a binding in words: `files`, `switch next`. A number says only its sign, since the
    keys of nine tags show one action: `view_tag`, and `inc_masters` beside `inc_masters less`."""
    if isinstance(action, dict):
        return " ".join(f"{key} {action_name(value)}".strip() for key, value in action.items())
    if isinstance(action, (int, float)):
        return "less" if action < 0 else ""
    return str(action)


def spelled(keys, modifier="Super"):
    """A binding with its modifiers in one order: the core and a settings file each have their own. `MOD` is
    the key that the settings of a look name as its `modifier`."""
    *modifiers, key = keys.replace("MOD", modifier).split("+")
    return "+".join([*sorted(modifiers), key])


def able(settings, methods, look, opens=()):
    """What a look can do: each action with the keys that reach it, each method, each menu and dialog."""
    can = {f"open {node}": {f"open {node}"} for node in opens}
    for binding, action in (settings.get("bindings") or {}).items():
        if action is not None:
            keys = spelled(binding, settings.get("modifier") or "Super")
            can.setdefault(f"action {action_name(action)}", set()).add(f"key {keys}")
    for method in methods:
        if method.get("client") == look:
            can[f"method {method['name']}"] = {f"method {method['name']}"}
    return can


def acts(log, look):
    """The acts that the log of a session has for a look."""
    found = (ACT.search(line) for line in log.splitlines())
    return {f"key {spelled(act[3])}" if act[2] == "key" else f"{act[2]} {act[3]}" for act in found if act and act[1] == look}


def refused(log):
    """The drawings of the programs of chora that the core refused, without the numbers: by the line of the look,
    which has the reason, and by that of the core, which leaves out a node that is gone, a race of every client. A
    window that is gone (code 2) is one in the line of the look too."""
    found = [(who, re.sub(r"\d+", "N", why)) for who, why in REFUSED.findall(log)]
    return sorted({f"refused: {who}: {why}" for who, why in found + CORE_REFUSED.findall(log)})


def gaps(can, done, meant):
    """The lines of what is wrong: a thing that is not shown and has no reason, a reason without need."""
    unshown = {name for name, ways in can.items() if not ways & done}
    wrong = [f"not shown: {name} ({', '.join(sorted(can[name]))})" for name in sorted(unshown - set(meant))]
    wrong += [f"shown, but listed as unshown: {name}" for name in sorted(set(meant) & (set(can) - unshown))]
    return wrong + [f"listed as unshown, but the look has no such thing: {name}" for name in sorted(set(meant) - set(can))]


def listed():
    """`unshown.toml`: per look the gaps that are meant with their reasons, and what each look opens."""
    with open(os.path.join(HERE, "unshown.toml"), "rb") as f:
        return tomllib.load(f)


def note(tour, look, log):
    """Adds what the look can do and what it did in this session to the notes of the run: a chapter with
    two sessions is one tour."""
    core = tour.checker.session.core
    can = able(tour.s.call(look, "settings.get"), core.call("methods.list") or [], look, listed()["opens"].get(look, []))
    path = os.path.join(tour.out, f"gaps-{look}.json")
    old = json.load(open(path, encoding="utf-8")) if os.path.exists(path) else {"can": {}, "done": []}
    old["can"].update({name: sorted(ways) for name, ways in can.items()})
    text = "".join(open(name, encoding="utf-8", errors="replace").read() for name in (log, launch.beside(log)) if os.path.exists(name))
    old["refused"] = sorted({*old.get("refused", []), *refused(text)})
    opened = {f"open {node}" for row in tour.rows if row["status"] == "green" for node in row["opens"]}
    old["done"] = sorted({*old["done"], *opened, *acts(text, look)})
    with open(path, "w", encoding="utf-8") as f:
        json.dump(old, f, indent=1)


def of_run(look, out):
    """The gaps of a chapter that ran; none for a chapter that took no notes."""
    path = os.path.join(out, f"gaps-{look}.json")
    if not os.path.exists(path):
        return []
    noted = json.load(open(path, encoding="utf-8"))
    return gaps({name: set(ways) for name, ways in noted["can"].items()}, set(noted["done"]), listed().get(look, {})) + noted.get("refused", [])
