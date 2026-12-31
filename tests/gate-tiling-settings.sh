#!/bin/bash
# The doors to the settings of tiling: the entry Settings of the launcher
# opens the card, as Super+S does, so the mouse reaches it. The last line
# of the card (tests/gate-settings-rows.sh has the rows above it) opens
# chora-tiling.yaml in the terminal editor: $EDITOR, else nano, in foot. The key list shows the
# settings above MOD+Ctrl+r, which reads the file again. The card is in the
# scene, unseen, before it has the keyboard: a key waits for the keyboard.
# A new window closes the key list, so the list waits for the windows of both
# editors, which map after the editors start.
#
# Usage: tests/gate-tiling-settings.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need foot jq
need_bins chora choractl chora-tiling
export PATH=$bin:$PATH
export CHORA_FLAVOR_DIR=$repo/flavors/tiling
temp_config

entry=$repo/flavors/tiling/applications/chora-settings.desktop
grep -qx 'Name=Settings' "$entry" || fail "$entry has no Name=Settings"

fakes=$XDG_CONFIG_HOME/fakes
mkdir -p "$fakes"
for editor in editor nano; do
    cat >"$fakes/$editor" <<SH
#!/bin/sh
echo "$editor \$*" >>"$XDG_CONFIG_HOME/edited"
exec sleep 600
SH
    chmod +x "$fakes/$editor"
done
export PATH=$fakes:$PATH
file=$XDG_CONFIG_HOME/chora/chora-tiling.yaml
mkdir -p "${file%/*}"
echo 'test_accept_injected_keys: true' >"$file"
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
grant input.inject
edited() { cat "$XDG_CONFIG_HOME/edited" 2>/dev/null; }
card() { ctl query id:tiling-settings | jq -e '.[0].focused' >/dev/null; }
line=$(sed -n 's/^Exec=//p' "$entry")
PATH=$bin:$PATH timeout 10 sh -c "$line" >/dev/null || fail "the entry Settings ends with an error: $line"
until_ok card 60 || fail "the entry Settings opens no card"
key Escape
until_ok '! card' 60 || fail "Escape leaves the card open"
ok "the entry Settings of the launcher opens the card of the settings"
key Super+s
until_ok card 60 || fail "Super+s opens no card"
key e
until_ok "grep -q '^nano ' '$XDG_CONFIG_HOME/edited' 2>/dev/null" 60 || fail "the last line started no nano: $(edited)"
[ "$(edited)" = "nano $file" ] || fail "the editor was started as '$(edited)', not 'nano $file'"
card && fail "the card stays over the editor"
ok "the last line of the card opens $file in nano when EDITOR is not set"

: >"$XDG_CONFIG_HOME/edited"
rm "$file"
EDITOR=$fakes/editor sh "$repo/flavors/tiling/settings.sh" &
run_pid $!
until_ok "grep -q '^editor ' '$XDG_CONFIG_HOME/edited' 2>/dev/null" 60 || fail "settings.sh started no \$EDITOR: $(edited)"
[ "$(edited)" = "editor $file" ] || fail "\$EDITOR was started as '$(edited)', not 'editor $file'"
[ -s "$file" ] || fail "the editor was started before $file existed"
ok "the script writes $file and opens it in \$EDITOR when it is set"

until_ok "ctl query kind:surface | jq -e 'length == 2' >/dev/null" 60 || fail "the two editors have not two windows"
key Super+slash
until_ok "ctl query id:tiling-keys | jq -e '.[0] | .visible and .opacity == 1' >/dev/null" 60 || fail "Super+slash shows no key list"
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
if labels.get(after) != "Reload the settings file" or key_of(after) != "Super+Ctrl+R":
    sys.exit("the row after Settings is %r" % labels.get(after))
' <<<"$(ctl query 'kind:text' 2>/dev/null)" || fail "the key list does not show Settings beside the reload key"
ok "the key list shows Settings and then Reload the settings file (Super+Ctrl+R)"
