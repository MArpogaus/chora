#!/bin/bash
# Part of gate check 8 of 0.9: the units of the session and of every
# flavor pass `systemd-analyze --user verify`, and the session entries
# pass `desktop-file-validate`. The units name their programs in /usr; a
# copy of each unit takes them from this tree instead, so the check needs
# no installed package. The programs of other packages (waybar,
# swaybg, swayidle, kanshi) must be installed. The layout of the keyboard
# comes from a stand-in of localectl, once as a new system without a layout
# says it, and chora starts whatever name it gets.
#
# Usage: tests/gate-0.9-session-units.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need systemd-analyze
need desktop-file-validate
need_bins chora choractl chora-tiling chora-xp chora-notify chora-assistant

desktop-file-validate "$repo"/dist/session/*.desktop || fail "a session entry is not valid"
ok "the session entries are valid"

units=$(mktemp -d "${TMPDIR:-/tmp}/gate-units.XXXXXX")
trap 'rm -rf "$units"' EXIT
# A template is verified as one instance.
cp "$repo/dist/session/chora@.service" "$units/chora@tiling.service"
cp "$repo"/dist/session/*.target "$repo"/flavors/*/*.service "$repo"/flavors/*/*.target "$units/"
sed -i -e "s|/usr/bin/chora|$bin/chora|g" \
    -e "s|/usr/share/chora/mc/collectors|$repo/plugins/chora-mc/collectors|" \
    -e "s|/usr/libexec/chora/chora-xwayland|$repo/dist/session/chora-xwayland|" "$units"/*
# The flavor units find each other in the copy; the trailing colon keeps
# the units of systemd and of the other packages. verify only warns about
# an unknown key, so any message fails.
log=$(SYSTEMD_UNIT_PATH=$units: XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-$units} \
    systemd-analyze --user verify "$units"/* 2>&1) && [ -z "$log" ] ||
    fail "a unit is not valid: $log"
ok "the units of the session and of the flavors are valid"

mkdir "$units/bin"
cat - "$repo/dist/session/env-chora" >"$units/bin/told" <<'END'
trap 'echo "${XKB_DEFAULT_LAYOUT-none} ${XKB_DEFAULT_VARIANT-none} ${XKB_DEFAULT_OPTIONS-none}"' EXIT
END
layout_of() {
    printf '#!/bin/sh\ncat <<END\n%s\nEND\n' "$1" >"$units/bin/localectl"
    chmod +x "$units/bin/localectl"
    env -u XKB_DEFAULT_LAYOUT -u XKB_DEFAULT_VARIANT -u XKB_DEFAULT_OPTIONS PATH="$units/bin:$PATH" \
        sh "$units/bin/told"
}
for none in '(unset)' 'n/a'; do
    got=$(layout_of "   X11 Layout: $none")
    [ "$got" = "none none none" ] || fail "a system whose layout is $none gives chora: $got"
done
got=$(layout_of "   X11 Layout: de,us
  X11 Variant: nodeadkeys,
  X11 Options: grp:alt_shift_toggle,compose:ralt")
[ "$got" = "de,us nodeadkeys, grp:alt_shift_toggle,compose:ralt" ] || fail "the layout of the system arrives as: $got"
ok "the session takes the layout of the system, and none where it has none"

XDG_RUNTIME_DIR=$units XKB_DEFAULT_LAYOUT='(unset)' timeout 20 "$bin/chora" --headless 320x200 -- "$bin/choractl" quit >"$units/chora.log" 2>&1 ||
    fail "chora does not start with an unknown keyboard layout: $(tail -3 "$units/chora.log")"
ok "chora starts with an unknown keyboard layout"
