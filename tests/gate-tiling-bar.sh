#!/bin/bash
# The bar of the tiling flavor in Ink (tiling-v2, item 1): three floating
# islands, 32 px high, 8 px from the top, 12 px from the sides, radius 10.
# A 1280x800 capture is measured: the islands, their margins and a rounded
# corner. Every label keeps 4.5:1 on the surface, the empty tags too: they
# are doors that a person clicks, so they are not dimmed below it (P7).
#
# Usage: tests/gate-tiling-bar.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need waybar
need jq
need_bins chora choractl chora-tiling
flavor=$repo/flavors/tiling

python3 -I - "$flavor/waybar/colors.css" "$flavor/waybar/style.css" <<'PY' || fail "contrast"
import re, sys
c = dict(re.findall(r"@define-color\s+([\w-]+)\s+(#[0-9a-fA-F]{6})", open(sys.argv[1]).read()))
def lum(h):
    v = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    v = [x / 12.92 if x <= 0.03928 else ((x + 0.055) / 1.055) ** 2.4 for x in v]
    return 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]
def ratio(a, b):
    x, y = sorted((lum(c[a]), lum(c[b])), reverse=True)
    return (x + 0.05) / (y + 0.05)
for fg, bg in [("text", "surface"), ("muted", "surface"), ("accent", "surface"),
               ("urgent", "surface"), ("on-accent", "accent"), ("text", "surface-2")]:
    r = ratio(fg, bg)
    assert r >= 4.5, f"{fg} on {bg}: {r:.2f}"
css = open(sys.argv[2]).read()
blocks = [(sel, body) for sel, body in re.findall(r"([^{}]+)\{([^{}]*)\}", re.sub(r"/\*.*?\*/", "", css, flags=re.S))]
def colour(selector):
    """The text colour that a rule gives to a selector, over the surface."""
    found = None
    for sel, body in blocks:
        if selector in [x.strip() for x in sel.split(",")]:
            m = re.search(r"(?<![-\w])color:\s*([^;]+);", body)
            found = m.group(1).strip() if m else found
    assert found, f"no colour for {selector}"
    m = re.fullmatch(r"alpha\(@([\w-]+),\s*([\d.]+)\)", found)
    if m:
        top, a = c[m.group(1)], float(m.group(2))
        base = c["surface"]
        mix = lambda i: round(int(top[i:i + 2], 16) * a + int(base[i:i + 2], 16) * (1 - a))
        return "#%02x%02x%02x" % (mix(1), mix(3), mix(5))
    return c[found.lstrip("@")]
for sel in ["#custom-tag1.empty", "#custom-tag3.empty", "#custom-tag1.urgent", "#custom-tag1",
            "#custom-layout", "#custom-keys", "#custom-power", "#clock", "#custom-apps", "#battery"]:
    fg = colour(sel)
    c["probe"] = fg
    r = ratio("probe", "surface")
    assert r >= 4.5, f"{sel} is {fg} on the surface: {r:.2f}"
marked = [body for sel, body in blocks
          if {"#custom-tag1.current.urgent", "#custom-tag1.current.away.urgent:hover"} <= {x.strip() for x in sel.split(",")}]
assert marked and "background: @urgent" in marked[-1] and "color: @on-accent" in marked[-1], \
    "the number of a shown tag with the urgent mark is red on the accent"
r = ratio("on-accent", "urgent")
assert r >= 4.5, f"on-accent on urgent: {r:.2f}"
PY
ok "every label of the bar, empty tags included, passes 4.5:1"

temp_config
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
PATH=$bin:$PATH CHORA_FLAVOR_DIR=$flavor setsid dbus-run-session -- sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >"$XDG_CONFIG_HOME/waybar.log" 2>&1 &
run_pid $!
shot=$(mktemp "${TMPDIR:-/tmp}/gate-bar.XXXXXX.png")
tmp_dirs+=("$shot")
grant screen.capture
for _ in $(seq 40); do
    sleep 0.5
    ctl capture --output HEADLESS-1 "$shot" >/dev/null 2>&1 || continue
    [ "$(pixel "$shot" 640 24)" != "$(pixel "$shot" 640 300)" ] && break
done
bg=$(pixel "$shot" 640 300)
isbar() { [ "$(pixel "$shot" "$1" "$2")" != "$bg" ]; }
isbar 20 24 || fail "no bar island at 20,24 ($(pixel "$shot" 20 24)), background $bg"
isbar 11 24 && fail "the left island starts before 12"
isbar 12 24 || fail "the left island does not start at 12"
isbar 1267 24 || fail "the right island does not end at 1268"
isbar 1268 24 && fail "the right island ends after 1268"
isbar 20 7 && fail "the island starts above 8"
isbar 20 8 || fail "the island does not start at 8"
isbar 20 39 || fail "the island does not reach 39"
isbar 20 40 && fail "the island is higher than 32"
isbar 12 8 && fail "no rounded corner at 12,8"
isbar 640 24 || fail "no centre island"
isbar 545 24 && isbar 557 24 && fail "the gap between the left and the centre island is filled"
ok "three islands, 32 high, 8 from the top, 12 from the sides, corner radius"

sep=$(for x in $(seq 60 170); do [ "$(pixel "$shot" "$x" 24)" = "46 51 68 255" ] && { echo "$x"; break; }; done)
[ -n "$sep" ] || fail "no separator after Apps"
[ "$(pixel "$shot" "$sep" 15)" != "46 51 68 255" ] || fail "the separator touches the top hairline"
[ "$(pixel "$shot" "$sep" 16)" = "46 51 68 255" ] && [ "$(pixel "$shot" "$sep" 31)" = "46 51 68 255" ] || fail "the separator is not 16 high from y 16"
[ "$(pixel "$shot" "$sep" 32)" != "46 51 68 255" ] || fail "the separator is higher than 16"
ok "the separator is 16 px high and clear of the island hairline"

chip=$(sed -n 's/^@define-color surface-2 #\(..\)\(..\)\(..\);.*/\1 \2 \3/p' "$flavor/waybar/colors.css")
# shellcheck disable=SC2207
chip=($(for h in $chip; do printf '%d ' "0x$h"; done))
chipw=""
chip_centred() {
    read -r gl gr gw < <(python3 -I "$repo/tests/chip-gaps.py" "$shot" "${chip[@]}")
    [ -n "$gw" ] || fail "no layout chip of colour ${chip[*]} in the capture of $1"
    echo "chip $1: left gap $gl, right gap $gr, width $gw"
    d=$((gl - gr))
    [ "${d#-}" -le 2 ] || fail "the word of $1 sits off centre in its chip: gaps $gl and $gr"
    [ -z "$chipw" ] && chipw=$gw
    [ "$gw" = "$chipw" ] || fail "the layout chip is $gw wide with $1, $chipw with tile"
}
chip_shows() {
    ctl capture --output HEADLESS-1 "$shot" >/dev/null 2>&1 || return 1
    python3 -I "$repo/tests/chip-gaps.py" "$shot" "${chip[@]}" >/dev/null 2>&1
}
bar=$(date +%s%N)
until_ok chip_shows 40 || fail "the bar stands and has no layout chip $((($(date +%s%N) - bar) / 1000000)) ms later"
echo "the layout chip $((($(date +%s%N) - bar) / 1000000)) ms after the check of the islands"
chip_centred tile
isend=$(for x in $(seq 160 600); do [ "$(pixel "$shot" "$x" 24)" = "$bg" ] && { echo "$x"; break; }; done)
for layout in tile_left fair spiral max; do
    ctl call tiling set_layout "{\"layout\": \"$layout\"}" >/dev/null || fail "set_layout $layout"
    sleep 2.5
    ctl capture --output HEADLESS-1 "$shot" >/dev/null || fail "the capture"
    now=$(for x in $(seq 160 600); do [ "$(pixel "$shot" "$x" 24)" = "$bg" ] && { echo "$x"; break; }; done)
    [ "$now" = "$isend" ] || fail "the left island ends at $now with $layout, at $isend with tile"
    chip_centred "$layout"
done
ok "the left island keeps its width through four layout words"
ok "the layout word sits in the middle of its chip, which keeps its width"
