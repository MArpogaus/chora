#!/bin/sh
# A screencast in every look: `start` records the screen with the keyboard
# (with two outputs wf-recorder would ask which one) into
# Screencasts in the videos folder (`xdg-user-dir VIDEOS` when that is
# installed, else XDG_VIDEOS_DIR, else ~/Videos) as an MP4 with wf-recorder;
# `stop` ends it, so that the file is whole; `state` says `recording FILE`
# or `idle`, and exits 0 only while a recording runs.
# While a recording runs, a critical notice of chora-notify stays on the
# screen in every look, "Recording the screen", until `stop` closes it; it
# is the sign that the screen is recorded, and a person closes the
# recording with the key or the word that calls `stop` (Super+Shift+Print,
# "stop recording"). Without chora-notify, notify-send tries, and
# without either, the script refuses to start: no recording without the
# sign.
# The state is two files in the runtime directory: `screencast.pid` (the
# process of wf-recorder) and `screencast.file`, the notice id in
# `screencast.notice`.
# Usage: sh screencast.sh start|stop|state
. "$(dirname "$0")/runtime.sh"
pidfile=$runtime/screencast.pid
filefile=$runtime/screencast.file
noticefile=$runtime/screencast.notice
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*)
    title="Bildschirmaufnahme läuft"
    saved="Bildschirmaufnahme gespeichert"
    failed="Bildschirmaufnahme fehlgeschlagen"
    ;;
*)
    title="Recording the screen"
    saved="Screencast saved"
    failed="Screencast failed"
    ;;
esac
json() {
    printf '"%s"' "$(printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g')"
}
running() {
    pid=$(cat "$pidfile" 2>/dev/null) || return 1
    [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null
}
sign() {
    if command -v choractl >/dev/null 2>&1; then
        reply=$(choractl call notify notify.show \
            "{\"app\": \"Screencast\", \"summary\": $(json "$title"), \"body\": $(json "$(basename "$1")"), \"urgency\": \"critical\"}" 2>/dev/null) &&
            printf '%s' "$reply" | sed -n 's/.*"id": *\([0-9][0-9]*\).*/\1/p' >"$noticefile" &&
            return 0
    fi
    command -v notify-send >/dev/null 2>&1 &&
        notify-send -u critical -a Screencast "$title" "$(basename "$1")" 2>/dev/null
}
say() {
    if command -v choractl >/dev/null 2>&1 &&
        choractl call notify notify.show \
            "{\"app\": \"Screencast\", \"summary\": $(json "$1"), \"body\": $(json "$2"), \"expire_ms\": 6000}" \
            >/dev/null 2>&1; then
        return 0
    fi
    command -v notify-send >/dev/null 2>&1 && notify-send -a Screencast "$1" "$2" 2>/dev/null && return 0
    echo "screencast.sh: $1 $2" >&2
    return 0
}
shown() {
    case $1 in
    "$HOME"/*) printf '%s/%s' '~' "${1#"$HOME"/}" ;;
    *) printf '%s' "$1" ;;
    esac
}
unsign() {
    id=$(cat "$noticefile" 2>/dev/null)
    rm -f "$noticefile"
    [ -n "$id" ] && command -v choractl >/dev/null 2>&1 &&
        choractl call notify notify.close "{\"id\": $id}" >/dev/null 2>&1
    return 0
}
case ${1:-state} in
start)
    if running; then
        echo "screencast.sh: a recording runs already: $(cat "$filefile")" >&2
        exit 1
    fi
    command -v wf-recorder >/dev/null 2>&1 || {
        echo "screencast.sh: wf-recorder is not installed" >&2
        say "$failed" "wf-recorder is not installed"
        exit 1
    }
    videos=""
    if command -v xdg-user-dir >/dev/null 2>&1; then
        videos=$(xdg-user-dir VIDEOS 2>/dev/null)
        [ "$videos" = "$HOME" ] && videos=""
    fi
    dir=${videos:-${XDG_VIDEOS_DIR:-$HOME/Videos}}/Screencasts
    # mkdir-ok: the Screencasts folder of the user videos, not a runtime directory
    mkdir -p "$dir" || exit 1
    file=$dir/$(date +%Y-%m-%d_%H-%M-%S).mp4
    sign "$file" || {
        echo "screencast.sh: no notice server to show the sign; no recording" >&2
        exit 1
    }
    screen=$(choractl outputs --screen 2>/dev/null)
    setsid wf-recorder ${screen:+-o "$screen"} -f "$file" >/dev/null 2>"$runtime/screencast.log" &
    echo $! >"$pidfile"
    echo "$file" >"$filefile"
    sleep 0.3
    running || {
        reason=$(tail -n 1 "$runtime/screencast.log" 2>/dev/null)
        rm -f "$pidfile" "$filefile" "$file"
        unsign
        say "$failed" "${reason:-wf-recorder stopped}"
        exit 1
    }
    echo "recording $file"
    ;;
stop)
    if ! running; then
        rm -f "$pidfile"
        unsign
        echo idle
        exit 0
    fi
    pid=$(cat "$pidfile")
    file=$(cat "$filefile")
    kill -INT "$pid"
    for _ in $(seq 50); do
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.2
    done
    kill -0 "$pid" 2>/dev/null && kill -KILL "$pid"
    rm -f "$pidfile" "$filefile"
    unsign
    say "$saved" "$(shown "$file")"
    echo "saved $file"
    ;;
state)
    if running; then
        echo "recording $(cat "$filefile")"
    else
        echo idle
        exit 1
    fi
    ;;
*)
    echo "usage: sh screencast.sh start|stop|state" >&2
    exit 2
    ;;
esac
