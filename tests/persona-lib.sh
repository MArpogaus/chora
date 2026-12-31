#!/bin/bash
# shellcheck disable=SC2154
# The persona session (tests/persona/session.sh) of a gate: one at a time, in
# the folder `dir`, ended with the gate. Source it after gate-lib.sh.
#
#   persona_dir NAME    makes the folder of the next session
#   persona_up WHAT     takes the program that was started last as the session,
#                       which writes to $dir.out and $dir.err, and waits for it
#   stop_session        ends it, and empties $dir.out for the next start to fill
#   act, admin          the hands of a person; choractl as an administrator
#   env_of NAME         a value of the environment of the session
#   launcher_up         whether its launcher is open
#   beside_closes WHAT KEYS X Y  the menu of KEYS closes at a click on X Y
#                       beside it, and the door that stands there does nothing
spid=
dir=
persona_dir() {
    dir=$(mktemp -d "${TMPDIR:-/tmp}/$1.XXXXXX")
    tmp_dirs+=("$dir" "$dir.out" "$dir.err")
}
persona_up() {
    spid=$!
    until_ok "grep -q '^PERSONA_ENV=' '$dir.out'" 240 || fail "$1 did not start: $(cat "$dir.err")"
}
stop_session() {
    [ -z "$spid" ] || {
        "$repo/tests/persona/session.sh" --stop "$dir/session.env" >/dev/null 2>&1
        wait "$spid" 2>/dev/null
        spid=
        : >"$dir.out"
    }
}
trap 'status=$?; stop_session; gate_cleanup $status' EXIT
env_of() { sed -n "s/^$1=//p" "$dir/session.env"; }
act() { PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" "$@"; }
admin() { CHORA_SOCKET=$(env_of CHORA_SOCKET) XDG_RUNTIME_DIR=$(env_of XDG_RUNTIME_DIR) "$bin/choractl" "$@"; }
beside_closes() {
    act key "$2" >/dev/null || fail "$1: $2"
    until_ok launcher_up 80 || fail "$1: no menu after $2"
    pace 1
    act click "$3" "$4" >/dev/null || fail "$1: click beside the menu"
    until_ok '! launcher_up' 40 || fail "$1: a click beside the menu of $2 does not close it"
    pace 1
    launcher_up && fail "$1: the click that closed the menu of $2 also opened the door under it"
    ok "$1: a click beside the menu of $2 closes it and does nothing else"
}
launcher_up() { XDG_RUNTIME_DIR=$(env_of XDG_RUNTIME_DIR) session_pids -x fuzzel >/dev/null; }
