#!/bin/sh
# The settings doors of the tiling flavor. With `card` it shows the settings
# of every view, as Super+S does; else it opens chora-tiling.yaml in the
# terminal editor, $EDITOR or else nano or vi, in a foot window of the palette.
# The terminal starts at a size of its own and gets that of its tile a moment
# later, so the editor waits until the size stands, for half a second at most:
# an editor that starts in between draws for the first size. A
# file that does not exist yet is written first with all options and their
# defaults (chora-tiling --print-config). The change takes effect on
# Super+Ctrl+r, which reads the file again.
# Usage: sh settings.sh [card]
if [ "${1:-}" = card ]; then
    exec choractl call tiling show_settings
fi
file=${XDG_CONFIG_HOME:-$HOME/.config}/chora/chora-tiling.yaml
if [ ! -s "$file" ]; then
    # mkdir-ok: the config folder of the user, as chora-tiling itself writes it
    mkdir -p "$(dirname "$file")" && chora-tiling --print-config >"$file" || exit 1
fi
# shellcheck disable=SC2016 # the inner shell expands its own variables
exec chora-tiling --launch foot -e sh -c '
size= turn=0
while [ "$turn" -lt 12 ]; do
    now=$(stty size)
    [ "$now" != "$size" ] || break
    size=$now turn=$((turn + 1))
    sleep 0.04
done
command -v nano >/dev/null 2>&1 && editor=nano || editor=vi
exec ${EDITOR:-$editor} "$1"' sh "$file"
