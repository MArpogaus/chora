# shellcheck shell=sh
# Sourced by the flavor scripts that save a file for the person:
# `notice APP SUMMARY BODY` shows a short balloon through `choractl call
# notify notify.show` to chora-notify on the live API; when that fails,
# through notify-send to the notification server of the session bus.
# Without either, the words go to stderr. `opens_when_pressed FILE` waits
# until that balloon ends, a minute at most, and opens the file with
# open.sh when the person pressed it. A script that somebody waits for
# puts it in the background. `flash APP SUMMARY` shows a line for 1.5
# seconds that the next one of the same APP replaces, for a key that is
# pressed again and again; it needs `runtime` of runtime.sh.
# `place FILE` prints the name of a file and then its folder, with ~ for the
# home of the person, so that a balloon keeps the name in one piece.
# `user_folder PICTURES Pictures` prints a folder of the person: the one that
# xdg-user-dir names, or without that program XDG_PICTURES_DIR, else the one of
# user-dirs.dirs. A folder that is not set, or is the home, is ~/Pictures.
user_folder() {
    folder=$(
        dirs=${XDG_CONFIG_HOME:-$HOME/.config}/user-dirs.dirs
        if command -v xdg-user-dir >/dev/null 2>&1; then
            xdg-user-dir "$1" 2>/dev/null
        else
            eval "named=\${XDG_$1_DIR:-}"
            # shellcheck disable=SC1090
            [ -n "$named" ] || [ ! -f "$dirs" ] || . "$dirs"
            eval "printf '%s' \"\${XDG_$1_DIR:-}\""
        fi
    )
    folder=${folder%/}
    [ "$folder" != "${HOME%/}" ] || folder=""
    printf '%s' "${folder:-$HOME/$2}"
}
place() {
    folder=$(dirname "$1")
    case $folder in "$HOME"/*) folder="~${folder#"$HOME"}" ;; esac
    printf '%s in %s' "$(basename "$1")" "$folder"
}
json() {
    printf '"%s"' "$(printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g')"
}
notice() {
    noticed=""
    if command -v choractl >/dev/null 2>&1 &&
        reply=$(choractl call notify notify.show \
            "{\"app\": $(json "$1"), \"summary\": $(json "$2"), \"body\": $(json "$3"), \"expire_ms\": 6000}" \
            2>/dev/null); then
        noticed=$(printf '%s' "$reply" | sed -n 's/.*"id": *\([0-9][0-9]*\).*/\1/p')
        return 0
    fi
    command -v notify-send >/dev/null 2>&1 && notify-send -a "$1" "$2" "$3" 2>/dev/null && return 0
    echo "$(basename "$0"): $2 $3" >&2
    return 0
}
flash() {
    flashed=${runtime:?}/chora-flash.$1
    before=$(cat "$flashed" 2>/dev/null)
    reply=$(choractl call notify notify.show \
        "{\"app\": $(json "$1"), \"summary\": $(json "$2"), \"replaces\": ${before:-null}, \"expire_ms\": 1500}" \
        2>/dev/null) || {
        notify-send -a "$1" -t 1500 "$2" 2>/dev/null
        return 0
    }
    printf '%s' "$reply" | sed -n 's/.*"id": *\([0-9][0-9]*\).*/\1/p' >"$flashed"
}
opens_when_pressed() {
    [ -n "$noticed" ] || return 0
    opener=$(cd "$(dirname "$0")" && pwd)/open.sh
    {
        timeout 60 choractl events notify.closed 2>/dev/null &
        echo "$!"
        wait
    } | {
        read -r events
        while read -r event; do
            case $event in
            *"\"id\":$noticed,\"pressed\":true"*)
                choractl run -- sh "$opener" "$1" >/dev/null 2>&1
                break
                ;;
            *"\"id\":$noticed,"*) break ;;
            esac
        done
        kill "$events" 2>/dev/null
    }
    return 0
}
