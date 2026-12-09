#!/bin/bash
# Gate of the morning page of chora-mc (playbook beat 1, "Morning"): the scene
# `morning` filled by the shipped collector collectors/morning.py from sources
# that are plain files (demo/morning: an org agenda of today, a Maildir, a reading
# list), no network (MC_WEATHER=off), no emacs, no notmuch. The weather shows
# nothing, as it does offline. The page is checked at 1920x1080, the size of the
# demo: at 1280 pixels the sheet is one column that scrolls, and only the lead
# is on the first screen (SIZE=1280x720 shows it).
#
#   agenda   the day shows the entries with a time of today
#   mail     the mail panel shows the unread mails and not the one that is read
#   lead     the lead is the task due today, "Record a chora screencast"
#   card     the task card of the screencast stands beside it with its door
#            Start, so the lead leads to it
#   heading  the panels the demo sets, "Overnight" among them, show their
#            headings whole, as high as the heading of the mail, in the dark
#            and in the light look: the panel above never cuts one (dj1-12)
#
# Usage: tests/gate-mc-morning.sh   BIN: directory with the binaries
#   SHOTS  a directory that keeps a capture of the page as mc-morning.png
# shellcheck disable=SC2016 # until_ok evaluates its first argument
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-mc
need jq
need python3
python3 -I "$repo/tests/test_morning.py" || fail "the selftest of the plain-file readers of morning.py"
ok "selftest: the org and mail readers of morning.py"
export PATH=$bin:$PATH
export CHORA_BIN=$bin
export LANG=C.UTF-8 LC_ALL=C.UTF-8
unset DBUS_SESSION_BUS_ADDRESS HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
temp_config
work=$XDG_CONFIG_HOME
mkdir -p "$work/chora"

shown='select(.visible and (.rects | length) > 0)'
texts() { ctl query "owner:mc kind:text" | jq -r ".[] | $shown | .text"; }
has_text() { texts | grep -qF -- "$1"; }
has_line() { texts | grep -qxF -- "$1"; }
current() { ctl call mc scene.list '{}' | jq -r '.current'; }

"$repo/demo/morning/seed.sh" "$work/sources"
export HOME=$work/home XDG_CACHE_HOME=$work/cache
export MC_WEATHER=off MC_MAIL=$work/sources/Maildir MC_READING=$work/sources/reading.md
mkdir -p "$HOME"
printf 'theme: light\n' >"$work/chora/chora-mc.yaml"
session_start "${SIZE:-1920x1080}" -- "$bin/chora-mc" --manage-windows
grant screen.capture methods.call methods.privileged
ctl wait owner:mc --timeout 20 >/dev/null || fail "mc does not start"
until_ok 'ctl call mc scene.list "{}" >/dev/null 2>&1' 80 || fail "mc does not answer"

python3 -I "$repo/plugins/chora-mc/collectors/morning.py" "$work/sources/agenda.org" ||
    fail "the collector morning.py fails on files alone"
ctl call mc scene.show '{"name": "morning"}' >/dev/null || fail "no morning scene"
until_ok '[ "$(current)" = morning ]' 40 || fail "the page is not morning: $(current)"
ctl call mc region.put '{"content": "screencast", "region": "right", "slot": -3}' >/dev/null ||
    fail "the task card cannot be put into the column"
until_ok 'has_line "RECORD A CHORA SCREENCAST"' 40 || fail "card: the card does not appear: $(texts | tr '\n' '|')"
if [ -n "${SHOTS:-}" ]; then
    mkdir -p "$SHOTS"
    settle
    ctl capture "$SHOTS/mc-morning.png" >/dev/null || fail "capture"
fi

until_ok 'has_text "Standup with the team"' 40 ||
    fail "agenda: no Standup entry on the page: $(texts | tr '\n' '|')"
has_text "Review the release notes with Anna" || fail "agenda: no Review entry: $(texts | tr '\n' '|')"
has_text "09:30" || fail "agenda: no start time 09:30: $(texts | tr '\n' '|')"
ok "agenda: the entries of today with their start"

has_text "Notes for the demo" || fail "mail: no unread mail from Anna: $(texts | tr '\n' '|')"
has_text "Lunch on Friday?" || fail "mail: no unread mail from Ben: $(texts | tr '\n' '|')"
has_text "Already read" && fail "mail: a mail that is read is on the page"
has_text "3 new" || fail "mail: the title does not count 3 new mails: $(texts | tr '\n' '|')"
ok "mail: the three unread mails and not the one that is read"

has_line "Record a chora screencast" || fail "lead: the lead is not the task due today: $(texts | tr '\n' '|')"
has_text "Water the plants" || fail "lead: the other task of today is not in the page: $(texts | tr '\n' '|')"
ok "lead: Record a chora screencast, the task due today"

has_line "RECORD A CHORA SCREENCAST" || fail "card: no task card beside the lead: $(texts | tr '\n' '|')"
has_line "Start" || fail "card: the card has no Start: $(texts | tr '\n' '|')"
has_text "Not recording" || fail "card: the card does not say Not recording"
ok "card: the task card of the screencast offers Start beside the lead"

overnight='{"scene": "morning", "panel": "overnight", "title": "Overnight", "lines": ["Coder: tidied the notes for Friday.", "Coder: nothing needs you before the standup."]}'
ctl call mc panel.set "$overnight" >/dev/null || fail "heading: no Overnight panel"
text_height() { ctl query "owner:mc kind:text" | jq -r "[.[] | $shown | select(.text == \"$1\") | .rects[][3]] | first // 0"; }
for look in dark light; do
    write_dark "$work/chora" "$look"
    until_ok 'has_text "Overnight"' 40 || fail "heading ($look): no Overnight on the page: $(texts | tr '\n' '|')"
    settle
    mail=$(text_height "Mail, 3 new")
    over=$(text_height "Overnight")
    [ "$mail" != 0 ] && [ "$over" = "$mail" ] ||
        fail "heading ($look): Overnight is $over px high and the mail heading $mail px: the panel above cuts it"
done
ok "heading: Overnight shows whole beside the mail heading, in the dark and the light look"
