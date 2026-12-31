#!/bin/sh
# A screenshot in every look: all screens, without the virtual outputs of
# the cube, which grim cannot copy, or with `area` the part that slurp lets
# you select. The file goes to Screenshots in the pictures folder
# (`xdg-user-dir PICTURES` when that is installed, else XDG_PICTURES_DIR,
# else ~/Pictures) and has the time as its name; a second one in the same
# second gets a number. A copy goes to the clipboard when wl-copy is there, as
# a picture by name: wl-copy alone guesses it with the help of other programs, and
# a notice names the file and its folder, or the reason when grim fails or
# slurp is missing. German with a German locale. grim is needed, and slurp for
# an area. A press on the notice opens the picture; the script waits for that
# as long as the notice shows (notice.sh).
# Usage: sh screenshot.sh [full|area]
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*) saved="Bildschirmfoto gespeichert" failed="Bildschirmfoto fehlgeschlagen" missing="slurp ist nicht installiert" ;;
*) saved="Screenshot saved" failed="Screenshot failed" missing="slurp is not installed" ;;
esac
. "$(dirname "$0")/notice.sh"
pictures=""
if command -v xdg-user-dir >/dev/null 2>&1; then
    pictures=$(xdg-user-dir PICTURES 2>/dev/null)
    [ "$pictures" = "$HOME" ] && pictures=""
fi
dir=${pictures:-${XDG_PICTURES_DIR:-$HOME/Pictures}}/Screenshots
# mkdir-ok: the Screenshots folder of the user pictures, not a runtime directory
mkdir -p "$dir" || exit 1
name=$dir/$(date +%Y-%m-%d_%H-%M-%S)
file=$name.png
n=2
while [ -e "$file" ]; do
    file=${name}_$n.png
    n=$((n + 1))
done
if [ "${1:-full}" = area ]; then
    command -v slurp >/dev/null 2>&1 || {
        notice Screenshot "$failed" "$missing"
        exit 1
    }
    geometry=$(slurp) || exit 0
    reason=$(grim -g "$geometry" "$file" 2>&1)
else
    screens=$(choractl outputs --area 2>/dev/null)
    reason=$(grim ${screens:+-g "$screens"} "$file" 2>&1)
fi || {
    rm -f "$file"
    notice Screenshot "$failed" "${reason:-grim failed}"
    exit 1
}
if command -v wl-copy >/dev/null 2>&1; then
    wl-copy --type image/png <"$file" 2>/dev/null
fi
notice Screenshot "$saved" "$(place "$file")"
opens_when_pressed "$file"
