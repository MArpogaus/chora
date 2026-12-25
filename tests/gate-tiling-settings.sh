#!/bin/bash
# The settings of every view in tiling: Super+S and Super+comma open the
# card, its keys and the pointer change the settings of the system, and the
# look follows at once. Its last line, and the entry Edit settings of the
# launcher, open chora-tiling.yaml in the terminal editor (persona round 5,
# L2): $EDITOR, else vi, in foot. The key list shows the card above
# MOD+Ctrl+r, which reads the file again.
#
# Usage: tests/gate-tiling-settings.sh   BIN: directory with the binaries
# SHOTS: folder for the pictures of the card, light and dark
set -u
. "$(dirname "$0")/gate-lib.sh"
need foot
need_bins chora choractl chora-tiling
export PATH=$bin:$PATH
export CHORA_FLAVOR_DIR=$repo/flavors/tiling
temp_config

entry=$repo/flavors/tiling/applications/chora-settings.desktop
grep -qx 'Name=Edit settings' "$entry" || fail "$entry has no Name=Edit settings"
grep -qx 'Exec=chora-tiling --launch settings' "$entry" || fail "$entry has no Exec=chora-tiling --launch settings"
ok "the launcher entry names Edit settings and its command line"

fakes=$XDG_CONFIG_HOME/fakes
mkdir -p "$fakes"
for editor in editor vi; do
    cat >"$fakes/$editor" <<SH
#!/bin/sh
echo "$editor \$*" >>"$XDG_CONFIG_HOME/edited"
exec sleep 600
SH
    chmod +x "$fakes/$editor"
done
cat >"$fakes/wpctl" <<SH
#!/bin/sh
level=$XDG_CONFIG_HOME/level
case \$1 in
get-volume) echo "Volume: \$(cat "\$level")" ;;
set-volume) for share; do :; done; awk -v p="\${share%\%}" 'BEGIN { printf "%.2f\n", p / 100 }' >"\$level" ;;
esac
SH
chmod +x "$fakes/wpctl"
echo 0.40 >"$XDG_CONFIG_HOME/level"
export PATH=$fakes:$PATH
file=$XDG_CONFIG_HOME/chora/chora-tiling.yaml
mkdir -p "${file%/*}"
echo 'test_accept_injected_keys: true' >"$file"
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
grant input.inject screen.capture
edited() { cat "$XDG_CONFIG_HOME/edited" 2>/dev/null; }
card() { ctl query id:tiling-settings | grep -q '"id"'; }
system_has() { [ "$(ctl get "$1")" = "$2" ]; }
point_at_share() {
    ctl query "id:$1" | python3 -I -c '
import json, sys
x, y, w, h = next(iter(json.load(sys.stdin)[0]["rects"].values()))
print(round(x + w * float(sys.argv[1])), round(y + h / 2))' "${2:-0.5}"
}
shot() { [ -z "${SHOTS:-}" ] || ctl capture "$SHOTS/tiling-settings-$1.png" >/dev/null; }

key Super+comma
until_ok card 60 || fail "Super+comma opens no card"
until_ok "ctl query id:tiling-settings-sound-level | grep -q '40%'" 60 || fail "the card does not say 40%"
key Left
until_ok "system_has appearance.dark false" 60 || fail "the arrow did not make the look light: $(ctl get appearance.dark)"
key Right
until_ok "system_has appearance.dark true" 60 || fail "the arrow did not make the look dark: $(ctl get appearance.dark)"
settle
shot dark
key space
until_ok "system_has appearance.dark false" 60 || fail "the space bar did not make the look light"
ok "Super+comma opens the card, and its arrows switch between light and dark"

read -r x y < <(point_at_share tiling-settings-clock-track 0.75)
click_xy "$x" "$y"
until_ok "system_has clock.hours 12" 60 || fail "a click on 12 hours: $(ctl get clock.hours)"
read -r x y < <(point_at_share tiling-settings-sound-track 0.7)
click_xy "$x" "$y"
until_ok "ctl query id:tiling-settings-sound-level | grep -q '70%'" 60 || fail "a click on the track gave no 70%"
until_ok "grep -qx 0.70 '$XDG_CONFIG_HOME/level'" 60 || fail "the sound server has $(cat "$XDG_CONFIG_HOME/level")"
settle
shot light
ok "a click takes the word 12 hours, and one on the track the volume"

key Escape
until_ok "! card" 60 || fail "Escape leaves the card open"
key Super+s
until_ok card 60 || fail "Super+s opens no card"
key e
until_ok "grep -q '^vi ' '$XDG_CONFIG_HOME/edited' 2>/dev/null" 60 || fail "the last line started no vi: $(edited)"
[ "$(edited)" = "vi $file" ] || fail "the editor was started as '$(edited)', not 'vi $file'"
card && fail "the card stays over the editor"
ok "the last line of the card opens $file in vi when EDITOR is not set"

: >"$XDG_CONFIG_HOME/edited"
rm "$file"
EDITOR=$fakes/editor sh "$repo/flavors/tiling/settings.sh" &
run_pid $!
until_ok "grep -q '^editor ' '$XDG_CONFIG_HOME/edited' 2>/dev/null" 60 || fail "settings.sh started no \$EDITOR: $(edited)"
[ "$(edited)" = "editor $file" ] || fail "\$EDITOR was started as '$(edited)', not 'editor $file'"
[ -s "$file" ] || fail "the editor was started before $file existed"
ok "the script writes $file and opens it in \$EDITOR when it is set"

key Super+slash
until_ok "ctl query id:tiling-keys | grep -q '\"id\"'" 60 || fail "Super+slash shows no key list"
python3 -I -c '
import json, sys
words = {n["id"]: n["text"] for n in json.load(sys.stdin) if n["id"].startswith("tiling-keys") and n.get("text")}
labels = {i: t for i, t in words.items() if i.endswith("-l")}
def key_of(label):
    return words["tiling-keys-body-%d-k" % (int(label.split("-")[-2]) - 1)]
card = next((i for i, t in labels.items() if t == "Settings"), None)
if card is None:
    sys.exit("no row Settings: %r" % sorted(labels.values()))
if key_of(card) != "Super+, / Super+S":
    sys.exit("Settings has the keys %r" % key_of(card))
after = "tiling-keys-body-%d-l" % (int(card.split("-")[-2]) + 2)
if labels.get(after) != "Read the settings again" or key_of(after) != "Super+Ctrl+R":
    sys.exit("the row after Settings is %r" % labels.get(after))
' <<<"$(ctl query 'kind:text' 2>/dev/null)" || fail "the key list does not show Settings beside the reload key"
ok "the key list shows Settings and then Read the settings again (Super+Ctrl+R)"
