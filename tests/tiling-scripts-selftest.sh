#!/bin/bash
# Self-test of the tiling flavor scripts waybar.sh and wallpaper.sh: each
# makes chora-tiling of the runtime directory with mode 0700 under the
# usual umask 022. A 0755 one would be refused by chora (a directory that
# others can write), and with it the shaders, the theme files and the
# pids of the plugin. Fake choractl, chora-tiling and waybar stand in for
# the programs. helper.sh leaves out the name of the helper when the word is long.
#
# It also runs the selftest of the clock bound (tests/clock-width.py, ti-37).
#
# Usage: tests/tiling-scripts-selftest.sh
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
flavor=$repo/flavors/tiling
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

fail() {
    echo "FAIL: $*"
    failures=$((failures + 1))
}

mkdir -p "$work/bin"
cat >"$work/bin/choractl" <<'FAKE'
#!/bin/sh
case $1 in
call) echo '{"outputs":[{"name":"A"}]}' ;;
outputs) echo '[{"name":"A"}]' ;;
esac
FAKE
printf '#!/bin/sh\nexit 0\n' >"$work/bin/chora-tiling"
printf '#!/bin/sh\nexit 0\n' >"$work/bin/waybar"
chmod +x "$work/bin/"*

mode_of() { stat -c %a "$1"; }

fresh_runtime() {
    rm -rf "${work:?}/$1"
    mkdir -m 700 "$work/$1"
}

fresh_runtime run-waybar
(
    umask 022
    PATH=$work/bin:$PATH XDG_RUNTIME_DIR=$work/run-waybar HOME=$work/home \
        timeout 20 sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >"$work/waybar.out" 2>&1
)
[ -d "$work/run-waybar/chora-tiling" ] || fail "waybar.sh made no chora-tiling: $(cat "$work/waybar.out")"
got=$(mode_of "$work/run-waybar/chora-tiling")
[ "$got" = 700 ] || fail "waybar.sh made chora-tiling with mode $got, not 700"

fresh_runtime run-own
mkdir -p "$work/own/chora/tiling"
echo '{"modules-center": ["custom/clock"], "custom/clock": {"exec": "date"}, "output": ["X"]}' >"$work/own/chora/tiling/waybar.json"
(
    PATH=$work/bin:$PATH XDG_RUNTIME_DIR=$work/run-own HOME=$work/home XDG_CONFIG_HOME=$work/own \
        timeout 20 sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >"$work/own.out" 2>&1
)
own=$(jq -c '[.["modules-center"], .["custom/clock"].exec, .output]' "$work/run-own/chora-tiling-waybar.json" 2>&1)
[ "$own" = '[["custom/clock"],"date",["*"]]' ] || fail "waybar.json of the config folder is not merged over the flavor, nor does it keep include and output: $own"

fresh_runtime run-copy
mkdir -p "$work/copy/chora/flavors"
cp -r "$flavor" "$work/copy/chora/flavors/tiling"
copy=$work/copy/chora/flavors/tiling
for script in waybar/waybar.sh wallpaper.sh; do
    PATH=$work/bin:$PATH XDG_RUNTIME_DIR=$work/run-copy HOME=$work/home CHORA_SHARED_DIR=$repo/flavors/shared WAYLAND_DISPLAY=gone \
        timeout 20 sh "$copy/$script" "$copy/waybar" >"$work/copy.out" 2>&1 || fail "$script of a copy of the flavor does not start: $(cat "$work/copy.out")"
done
mkdir "$work/flavors-shared"
# shellcheck disable=SC2016
echo 'echo mic >"$(dirname "$0")/ran"' >"$work/flavors-shared/mic.sh"
CHORA_FLAVOR_DIR=$copy CHORA_SHARED_DIR=$work/flavors-shared sh -c "$(sed -n 's|^ *"on-click-right": "\(.*mic\.sh.*\)"$|\1|p' "$copy/waybar/config.jsonc" | sed 's/\\"/"/g')"
[ -e "$work/flavors-shared/ran" ] || fail "a right click on the helper of a copy of the flavor finds no mic.sh"

helper_word() {
    printf "#!/bin/sh\necho '%s'\n" "$1" >"$work/bin/chora-chat"
    chmod +x "$work/bin/chora-chat"
    shift
    PATH=$work/bin:$PATH sh "$flavor/waybar/helper.sh" "$@" | jq -r .text
}
got="$(helper_word "atlas · question for you")/$(helper_word "atlas · question for you" short)"
[ "$got" = "atlas · question for you/question for you" ] || fail "helper.sh: the short bar says only the long state of the helper: $got"
got="$(helper_word "researcher · question for you")/$(helper_word "atlas · listening" short)/$(helper_word "No helper" short)"
[ "$got" = "question for you/atlas · listening/No helper" ] || fail "helper.sh: a long name pushes the last doors of the bar off the screen: $got"

fresh_runtime run-german
cat >"$work/bin/waybar" <<'FAKE'
#!/bin/sh
cp "$2" "$SEEN"
FAKE
for hours in 24 12; do
    sed "s/^call)/get) echo $hours ;;\n&/" "$work/bin/choractl" >"$work/clock-choractl"
    mkdir -p "$work/clock"
    install -m 755 "$work/clock-choractl" "$work/clock/choractl"
    SEEN=$work/seen.json PATH=$work/clock:$work/bin:$PATH XDG_RUNTIME_DIR=$work/run-german HOME=$work/home \
        timeout 20 sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >"$work/german.out" 2>&1
    format=$(jq -r '.clock.format // empty' "$work/seen.json")
    [ -n "$format" ] || format=$(sed -n 's/^ *"format": "\({:.*%H:%M}\)".*/\1/p' "$flavor/waybar/config.jsonc")
    case $format in
    "{:L%a "* | "{0:L%a %d %b} {0:%I:%M %p}") ;;
    *) fail "the clock of $hours hours has the English names of the days in every language: $format" ;;
    esac
done
printf '#!/bin/sh\nexit 0\n' >"$work/bin/waybar"

fresh_runtime run-share
printf '#!/bin/sh\necho "$@"; cat\n' >"$work/bin/fuzzel"
chmod +x "$work/bin/fuzzel"
chooser=$(sed -n 's/^chooser_cmd=//p' "$repo/dist/portal/xdg-desktop-portal-wlr" | sed "s|/usr/share/chora/flavors|$repo/flavors|")
shares() {
    printf 'Monitor: A\n' | env -u CHORA_SHARED_DIR PATH="$work/bin:$PATH" XDG_RUNTIME_DIR="$work/run-share" \
        CHORA_FLAVOR_DIR="$repo/flavors/$1" LC_ALL="$2" sh -c "$chooser" 2>&1
}
for look in tiling:fuzzel.ini xp:theme/fuzzel.ini; do
    asked=$(shares "${look%%:*}" C)
    case $asked in
    *"--config $repo/flavors/${look%%:*}/${look#*:} "*"--width 80"*"Monitor: A") ;;
    *) fail "the list of what to share has not the look of ${look%%:*}: $asked" ;;
    esac
done
mkdir -p "$work/run-share/chora-mc"
touch "$work/run-share/chora-mc/fuzzel.ini"
asked=$(shares mc de_DE.UTF-8)
case $asked in
*"--config $work/run-share/chora-mc/fuzzel.ini "*"--prompt Teilen "*) ;;
*) fail "the list of what to share has not the look that mc wrote, in German: $asked" ;;
esac

fresh_runtime run-nested
# shellcheck disable=SC2016
printf '#!/bin/sh\necho "$CHORA_FLAVOR_DIR" >"%s/flavor-dir"\n' "$work" >"$work/bin/waybar"
env -u CHORA_FLAVOR_DIR PATH="$work/bin:$PATH" XDG_RUNTIME_DIR="$work/run-nested" HOME="$work/home" \
    timeout 20 sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >"$work/nested.out" 2>&1
[ "$(cat "$work/flavor-dir")" = "$flavor" ] || fail "without CHORA_FLAVOR_DIR the commands of the bar find no scripts: '$(cat "$work/flavor-dir")'"

fresh_runtime run-wallpaper
(
    umask 022
    PATH=$work/bin:$PATH XDG_RUNTIME_DIR=$work/run-wallpaper \
        sh "$flavor/wallpaper.sh" >"$work/wallpaper.out" 2>&1 &
    script=$!
    for _ in 1 2 3 4 5 6 7 8 9 10; do
        [ -f "$work/run-wallpaper/chora-tiling/wallpaper.pid" ] && break
        sleep 0.2
    done
    kill -TERM "$script" 2>/dev/null
    wait "$script" 2>/dev/null
)
[ -d "$work/run-wallpaper/chora-tiling" ] || fail "wallpaper.sh made no chora-tiling: $(cat "$work/wallpaper.out")"
got=$(mode_of "$work/run-wallpaper/chora-tiling")
[ "$got" = 700 ] || fail "wallpaper.sh made chora-tiling with mode $got, not 700"

mkdir -p "$work/tmp"
touch "$work/stamp"
(
    umask 022
    env -u XDG_RUNTIME_DIR PATH="$work/bin:$PATH" HOME="$work/home" TMPDIR="$work/tmp" \
        timeout 20 sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >"$work/nofallback-waybar.out" 2>&1
    env -u XDG_RUNTIME_DIR PATH="$work/bin:$PATH" TMPDIR="$work/tmp" \
        sh "$flavor/wallpaper.sh" >"$work/nofallback-wallpaper.out" 2>&1 &
    script=$!
    sleep 1
    kill -TERM "$script" 2>/dev/null
    wait "$script" 2>/dev/null
)
fixed=$(find /tmp -maxdepth 1 -name 'chora-tiling*' -newer "$work/stamp" 2>/dev/null)
[ -z "$fixed" ] || fail "without XDG_RUNTIME_DIR the scripts used a fixed name in /tmp: $fixed"
unset fixed
made=$(find "$work/tmp" -mindepth 2 -maxdepth 2 -name chora-tiling -type d)
[ -n "$made" ] || fail "without XDG_RUNTIME_DIR the scripts made no chora-tiling in a mktemp dir"
for dir in $made; do
    got=$(mode_of "$(dirname "$dir")")
    [ "$got" = 700 ] || fail "the mktemp dir has mode $got, not 700"
done
find /tmp -maxdepth 1 -name 'chora-tiling*' -newer "$work/stamp" -exec rm -rf {} + 2>/dev/null

inter=${SELFTEST_INTER:-/usr/share/fonts/opentype/inter/Inter-Medium.otf}
if [ ! -f "$inter" ]; then
    echo "skip: clock selftest, the font Inter is missing ($inter)"
elif ! command -v python3 >/dev/null; then
    echo "skip: clock selftest, python3 is missing"
elif ! python3 -I -c 'import PIL' 2>/dev/null; then
    echo "skip: clock selftest, the Python module PIL is missing"
else
    python3 -I "$repo/tests/clock-width.py" --selftest >"$work/cw.log" 2>&1 || fail "clock-width selftest: $(tail -3 "$work/cw.log")"
fi

if [ -z "${SELFTEST_INNER:-}" ]; then
    skipped=$(SELFTEST_INNER=1 SELFTEST_INTER=/nonexistent/Inter-Medium.otf bash "$0" 2>&1)
    case $skipped in
    *"skip: clock selftest"*Inter*) ;;
    *) fail "without Inter the clock selftest did not print a skip line naming Inter (TF-1)" ;;
    esac
    unset skipped
fi

if [ "$failures" -gt 0 ]; then
    exit 1
fi
echo "tiling-scripts-selftest: ok"
