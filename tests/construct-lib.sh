#!/bin/bash
# The readers of the construct gates, sourced after gate-lib.sh: what the
# construct, its panes and the cube say of themselves over choractl.
# probe_windows prints "ID OWNER OUTPUT X Y W H" per window of chora-probe,
# with the output "-" for one that shows nowhere; pid_of NAME prints the
# first process of this session with that name.
# strong_name prints the name of the pane ahead or under the pointer, which
# alone has the full opacity; names_shown prints the names of all panes.
# A gate that needs another form of one defines its own after the source.
#
# Usage: . tests/construct-lib.sh

call() { ctl call construct "$@"; }
virtuals() { ctl outputs | python3 -I -c 'import json, sys; print(" ".join(sorted(o["name"] for o in json.load(sys.stdin) if o.get("virtual"))))'; }
prop() { ctl query "id:$1" | python3 -I -c "import json, sys; n = json.load(sys.stdin); print(n[0].get('$2', False) if n else 'gone')"; }
box() { ctl query "id:$1" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); r = n[0]["rects"].get("HEADLESS-1") if n else None; print(" ".join(str(round(v)) for v in r) if r else "")'; }
center() { ctl query "id:$1" | python3 -I -c 'import json, sys; r = next(iter(json.load(sys.stdin)[0]["rects"].values())); print(round(r[0] + r[2] / 2), round(r[1] + r[3] / 2))'; }
plain() { inject "[{\"key\": {\"key\": \"$1\", \"state\": \"pressed\"}}, {\"key\": {\"key\": \"$1\", \"state\": \"released\"}}]"; }
strong_name() { ctl query owner:construct | jq -r '[.[] | select((.id | test("^construct-label-[0-9]+-text$")) and .visible and .opacity == 1)][0].text // empty'; }
names_shown() { ctl query owner:construct | jq -r '[.[] | select((.id | test("^construct-label-[0-9]+-text$")) and .visible and .opacity > 0) | .text] | sort | join(",")'; }
quiet() { call state.get '{}' | python3 -I -c 'import json, sys; sys.exit(1 if json.load(sys.stdin)["busy"] else 0)'; }
mode() { call cube.list 2>/dev/null | jq -r .mode; }
core_focus() { ctl query '*' | python3 -I -c 'import json, sys; print("\n".join(n["id"] for n in json.load(sys.stdin) if n.get("focused")))'; }
help_shown() { ctl query id:construct-help | python3 -I -c 'import json, sys; n = json.load(sys.stdin); sys.exit(0 if n and n[0].get("opacity") == 1.0 else 1)'; }
probe_windows() {
    ctl query kind:surface | python3 -I -c '
import json, sys
for n in json.load(sys.stdin):
    if n["surface"].get("app_id") == "chora-probe":
        for out, r in n["rects"].items():
            print(n["id"], n.get("owner"), out, round(r[0]), round(r[1]), round(r[2]), round(r[3]))
            break
        else:
            print(n["id"], n.get("owner"), "-", 0, 0, 0, 0)'
}
pid_of() { session_pids -x "$1" | head -n 1; }
end_cube_xp() {
    local xp
    xp=$(pid_of chora-xp)
    [ -z "$xp" ] || kill "$xp" 2>/dev/null
}
