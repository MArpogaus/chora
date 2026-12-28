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
launcher_up() { XDG_RUNTIME_DIR=$(env_of XDG_RUNTIME_DIR) session_pids -x fuzzel >/dev/null; }
