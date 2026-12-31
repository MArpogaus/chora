#!/bin/bash
# The theme of tiling (tiling-v2, items 11 and the decision Q3): the theme
# follows the colour scheme of the system and is Ink when the system says
# nothing; Paper is the light palette; one change of accent in the yaml
# recolours the focus border, the panel colours, the launcher and the lock
# screen after one reload. The system is a stand-in of busctl and of gdbus, which tells of a change. The open
# terminals are stand-ins too: a process with the command line of foot that
# writes down the signals that it gets, and one that handles none, as an
# older foot, which the change of the theme must leave alive.
#
# Usage: tests/gate-tiling-theme.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-tiling chora-probe
fake=$(mktemp -d "${TMPDIR:-/tmp}/gate-theme.XXXXXX")
tmp_dirs+=("$fake")
# shellcheck disable=SC2016 # the stand-in expands its own arguments
printf '#!/bin/sh\nfor a in "$@"; do case $a in color-scheme) cat "%s/scheme" 2>/dev/null; exit 0 ;; esac; done\nexit 1\n' "$fake" >"$fake/busctl"
mkfifo "$fake/events"
printf '#!/bin/sh\nexec cat <>"%s/events"\n' "$fake" >"$fake/gdbus"
chmod +x "$fake/busctl" "$fake/gdbus"
export PATH=$fake:$bin:$PATH
temp_config
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
grant screen.capture
theme=$XDG_RUNTIME_DIR/chora-tiling/theme
shot=$XDG_CONFIG_HOME/theme.png

[ "$(cat "$theme/scheme")" = ink ] || fail "without an answer of the system the theme is not Ink"
grep -q "@define-color surface #1a1d27" "$theme/colors.css" || fail "colors.css is not Ink"
ok "the system says nothing: Ink"

stop() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; }
echo "v u 2" >"$fake/scheme"
mkdir -p "$XDG_CONFIG_HOME/chora"
"$bin/chora-tiling" --print-config >"$XDG_CONFIG_HOME/chora/chora-tiling.yaml"
ctl call tiling settings.reload >/dev/null || fail "settings.reload"
sleep 1
[ "$(cat "$theme/scheme")" = paper ] || fail "the system asks for light and the theme is $(cat "$theme/scheme")"
grep -q "@define-color surface #ffffff" "$theme/colors.css" || fail "colors.css is not Paper"
grep -q "background=ffffffff" "$theme/fuzzel.ini" || fail "fuzzel.ini is not Paper"
grep -q 'stroke="#1b1e27"' "$theme/icons/keys.svg" || fail "the icons are not Paper"
ok "the system asks for light: Paper, in the panel, launcher and icons"

cat >"$fake/terminal.py" <<'STAND_IN'
import pathlib, signal, sys

seen = pathlib.Path(sys.argv[1])
if sys.argv[2] == "handles":
    for name in ("SIGUSR1", "SIGUSR2"):
        signal.signal(getattr(signal, name), lambda _, __, name=name: seen.open("a").write(name + "\n"))
seen.write_text("")
while True:
    signal.pause()
STAND_IN
for kind in handles older; do
    (exec -a foot python3 -I "$fake/terminal.py" "$fake/$kind" "$kind" -c "$theme/foot.ini") &
    pids+=($!)
    older=$!
    until_ok "[ -e '$fake/$kind' ]" 40 || fail "the stand-in of an open terminal does not run"
done

write_dark "$XDG_CONFIG_HOME/chora" ink
ctl call tiling settings.reload >/dev/null || fail "settings.reload"
sleep 1
[ "$(cat "$theme/scheme")" = ink ] || fail "dark mode of chora does not beat the desktop"
ok "dark mode of chora beats the desktop"
until_ok "[ \"\$(cat '$fake/handles')\" = SIGUSR1 ]" 40 || fail "an open terminal did not turn dark: $(cat "$fake/handles")"
grep -qx "initial-color-theme=dark" "$theme/foot.ini" || fail "a new terminal is not dark"
kill -0 "$older" 2>/dev/null || fail "the change of the theme ended a terminal that does not know the signal"
ok "the open terminals turn dark, and one that cannot stays as it is"

sed -i "s/^  shadows: true/  shadows: false/;s/^  palette: {}/  palette:\n    accent: '#f59e0b'\n    accent_2: '#f59e0b'/" "$XDG_CONFIG_HOME/chora/chora-tiling.yaml"
started=$(ctl run "$bin/chora-probe" window 0 0 0) || fail "the run of a window"
pid=$(sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p' <<<"$started")
run_pid "$pid"
ctl call tiling settings.reload >/dev/null || fail "settings.reload"
sleep 6
ctl capture --output HEADLESS-1 "$shot" >/dev/null || fail "the capture"
[ "$(pixel "$shot" 12 400 | cut -d' ' -f1-3)" = "245 158 11" ] || fail "the focus border is not the new accent: $(pixel "$shot" 12 400)"
grep -q "@define-color accent #f59e0b" "$theme/colors.css" || fail "colors.css kept the old accent"
grep -q "match=f59e0bff" "$theme/fuzzel.ini" || fail "fuzzel.ini kept the old accent"
grep -q "key-hl-color=f59e0b" "$theme/swaylock.conf" || fail "swaylock.conf kept the old accent"
grep -q "regular5=f59e0b" "$theme/foot.ini" || fail "foot.ini kept the old accent"
ok "one change of accent recolours border, panel, launcher, lock and terminal"

write_dark "$XDG_CONFIG_HOME/chora" system
echo "v u 1" >"$fake/scheme"
ctl call tiling settings.reload >/dev/null || fail "settings.reload"
sleep 1
[ "$(cat "$theme/scheme")" = ink ] || fail "the system asks for dark and the theme is $(cat "$theme/scheme")"
echo "v u 2" >"$fake/scheme"
echo "/org/freedesktop/portal/desktop: org.freedesktop.portal.Settings.SettingChanged ('org.freedesktop.appearance', 'color-scheme', <uint32 2>)" 1<>"$fake/events"
for _ in $(seq 16); do
    [ "$(cat "$theme/scheme")" = paper ] && break
    sleep 0.5
done
[ "$(cat "$theme/scheme")" = paper ] || fail "the theme did not follow the system within 8 s"
until_ok "[ \"\$(tail -n 1 '$fake/handles')\" = SIGUSR2 ]" 40 || fail "an open terminal did not turn light: $(cat "$fake/handles")"
ok "the theme follows a change of the system without a reload, in the open terminals too"

export CHORA_FLAVOR_DIR=$repo/flavors/tiling
"$bin/chora-tiling" --launch look dark || fail "launch look dark"
sleep 1
[ "$(cat "$theme/scheme")" = ink ] || fail "Dark theme does not give Ink while the system says light: $(cat "$theme/scheme")"
grep -qx '  dark: true' "$XDG_CONFIG_HOME/chora/settings.yaml" || fail "Dark theme is not in the settings of the system"
"$bin/chora-tiling" --launch look light || fail "launch look light"
sleep 1
[ "$(cat "$theme/scheme")" = paper ] || fail "Light theme does not give Paper"
echo "v u 1" >"$fake/scheme"
"$bin/chora-tiling" --launch look system || fail "launch look system"
sleep 1
[ "$(cat "$theme/scheme")" = ink ] || fail "System theme does not follow the system again"
! grep -qE 'dark: (true|false)' "$XDG_CONFIG_HOME/chora/settings.yaml" || fail "System theme leaves dark mode in the settings"
ok "Light theme, Dark theme and System theme set the theme at once and go back to the default"
echo "v u 2" >"$fake/scheme"

rm -rf "$fake/out"
"$bin/chora-tiling" --apply-theme --theme-dir "$fake/out" || fail "--apply-theme"
[ "$(cat "$fake/out/scheme")" = paper ] || fail "--apply-theme did not write the scheme of the system"
ok "chora-tiling --apply-theme writes the files"
for program in foot fuzzel; do
    command -v "$program" >/dev/null || continue
    said=$(LC_ALL=C.UTF-8 "$program" --check-config --config "$fake/out/$program.ini" 2>&1) || fail "$program refuses its settings: $said"
    ! grep -q deprecated <<<"$said" || fail "a setting of $program is about to go: $said"
done
ok "foot and fuzzel take the settings that chora-tiling writes"
stop
