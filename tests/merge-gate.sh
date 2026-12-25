#!/bin/bash
# The one command that decides whether a merge into the session branch
# may be pushed. It runs the steps in order, each without a pipe and with
# its whole output in its own log, and stops at the first step that failed.
#
# One gate runs at a time: the gate and the gate scripts take the lock
# of tests/gate-lock.sh, and a second one prints a line and waits.
#
# Steps: red-first, identity, ratchets, pre-commit, gate-lib, selftests, ci-check, build, test, clippy, 2d-guard, package-deps, package-lists, xp, matrix, virtual, xp-faces, xp-paperclip, xp-fields, xp-question, hud,
# layout, tiling-audit, tiling-look, tiling-empty, chat-keys, doors, acts, last-words, cube, one-cube, cylinder, playbook-tiling, pull, placed, construct-hud, construct-extra, out, winit, wm-pane, pane-keys, walk, keys, pixels, mc-paths, mc-sofa, mc-column, mc-handover, launcher-click, launcher-mc, mc-remote, voice-acp, voice-events, voice-look, agent, e2e. `layout` audits
# the layout of the construct HUD in each state. `tiling-empty` shows that an output and a pane of tiling with no window have the bar and the wallpaper. `chat-keys` opens the
# chat in tiling with Super+a and types into its field. `doors` asks every
# look for the shared keys and one visible door per action. `acts` runs the act contracts of
# tests/acts with the invariants I1 to I14 (no I11 yet) on state.get and scene.boxes against tests/acts/known-red.toml. `matrix` runs tiling and xp on one output too (gate-handover-shared.sh), a look that joins and leaves the keyboard with the one there (gate-join-keys.sh), the Super tap of xp beside tiling on two outputs (gate-start-tap.sh) and ends with the click that
# chooses a window manager for a new window; `virtual` hands a window over between window
# managers on a screen and on virtual outputs, and a chord of the screen manager chooses it over a face window (gate-keys-route.sh); `xp-faces` runs one xp on
# four virtual outputs; `one-cube` shows that the cube of the construct is the one cube (DB12): the
# turn keys and a Super+drag turn it from inside an xp face, the turn keys from inside a tiling face, 20
# turns lose no window, beat 5 of the playbook steps out, turns and steps into an xp face that answers,
# and xp on a screen switches its desktops flat with no cube of its own; `playbook-tiling` runs beats 1 to 5 of the playbook and needs beats 3 and 5 green (the panes lie beside the cube clear of each other, sh-89); `cylinder` adds a
# cylinder of 8 seats beside a cube by key and fills it with a window and a fact (beats 7 and 8: drag, voice words, turn keys, despawn); `cube` shows that xp on the faces of a cube in the
# construct; `pull` drags a window out of a face of that cube and back; `out` turns the stood-back cube by a drag on a window, shows its keys and closes it.
# `live-check` runs the measuring script for the real machine in every look.
# `winit` runs a virtual output with xp in a chora nested on the winit
# backend; `wm-pane` runs xp and tiling each in a pane of the construct; `pane-keys` gives the keys to the pane that a click chose; `walk` taps the walk keys of the
# construct and reads the pose of the camera at exact times; `keys` types text
# into the space, starts the terminal and the launcher, closes panes and
# checks the grabs after a flight into a pane.  `pixels` reads the labels, a pane
# beside a cube and the 2x step-in from captures. `mc-paths` runs the cells of the main paths of chora-mc. `mc-sofa` runs the cells of the sofa and kitchen scenarios of chora-mc. `mc-column` runs the margin column of chora-mc at 1280x720 and 1920x1080. `mc-handover` runs the cells of a window that goes to mc. `launcher-click` clicks a row of the Apps launcher of tiling and of the Programs launcher of the construct with the hands of a persona (act.py) and asks for the program of that row. `launcher-mc` opens the launcher of mc by a click on Programs and by Super+Space, light and dark, with the fuzzel of the machine and with one that is 1.9.2 to the config of mc (rtr1-3). `mc-remote` runs the remote and mouse path of chora-mc with the hands of a persona (tests/gate-mc-remote.sh: a click on Programs at two scales, the keys of a remote on the page of a program, the chat and the doors of the column). `construct-extra` runs the construct gates K1 (a pane at 1:1), mcpane, nested, k2a, windows, 3d (K5, direct input on the 3D base), i3 (one focus holder after a click in the xp face of the cube), focus and close (co-75, co-76: Super+x in a face closes only the focused face window; a pane keeps its way out) and drop (co-drop r1: a window dropped onto a face lands at the drop point, also while xp starts, and a put back returns it there, at scale 1 and 2) and handover (co-majors r1: panes behind the front face go to the faces at a step in, none lost; Super+C steps back with a pane or a face focused). `e2e` runs the scripts of the e2e job of
# .github/workflows/ci.yaml in its order (tests/e2e-sequence.sh); a skip fails the step unless tests/e2e-skips.txt lists it.
# The long steps are cut into shards that run side by side: `acts-tiling` (with the selftests), `acts-xp`, `acts-construct`, `acts-mc`; `layout-THEME-s` and `-l` (1280x720, 2560x1440@2); `tiling-look-1` to `-3`; `construct-hud-light` and `-dark`; `doors-a` and `doors-b`; `e2e-1` and `e2e-2` (tests/e2e-sequence.sh --shard K/N). `--only acts` (the old name) runs all the shards of acts, and so for each alias: line below the steps; tests/shard-selftest.sh holds that the cells of all steps stay the list of tests/cells-all.txt. `acts-construct`, `pull` and `leak` (one script each, 8 to 17 minutes) start first, so that they do not end the run.
# `tiling-bar`, `tiling-keys-more`, `tiling-windows` and `tiling-system` run the tiling gates that the other tiling steps do not (bar look, spacing, screenshot and launch notices; key list, keycaps, bar Keys, chip, programs; focus, follow, doors, swallow, the swallowed chords of Super with every modifier, gaps, motion; reload, system), `tiling-theme` the theme gate (Ink, Paper, accent of the focus border); `handover` the handover between window managers (D55) and the keyboard after "Move window to the xp desktop" in tiling+xp (D119), `mc-scale` the 300-panel scene of mc, `mc-morning` the morning page of mc from plain files (beat 1 of the playbook), `watchdog-starved` the frame watchdog on a starved host, `leak` one core through rounds of look switches and window churn, with the RSS slope, fds, windows and clients per round (sh-33), `xp-run` the Run box of xp, `xp-drop` a window dropped on the taskbar of xp keeps its title bar above it (xp-50), `demo` the demo scenes, `effects` the burn effect (off by default, dry run, hide, close, captures, frame budget; hide, restore and close in tiling, xp, mc and construct leave no frame of the look), `settings-dark-paths` the paths to dark mode (voice with the fakes, a mouse path per look: the launcher rows of construct, mc and tiling, the Effects check box of xp), `playbook` the nine beats of design/demo-playbook.md in one session (demo/playbook.yaml: every beat that is not pending is green, the pending ones are listed). A step `known-red-NAME` is a gate script whose red is filed in findings/: --list shows it, a full run leaves it out, `--only known-red-NAME` runs it.
# `voice-acp` runs the ACP sub-agent smoke test (a question that edits a file is answered by a HUD button, not by a spoken yes), `voice-events` the voice.state events, `voice-look` the four spoken and typed utterances that switch the look (tests/gate-voice-look.sh), and `agent` the agent interface in a headless sway (tests/agent.sh).
# `selftests` runs gate-ratchets-selftest and gate-leak-selftest, `persona-selftest` the persona session selftest.
# `ratchets` runs tools/sleep-ratchet, tools/size-ratchet, tools/lint-ratchet and tools/style-ratchet in turn, each output in the log, and
# fails with one line `FAIL: <ratchet>: <its count line>` for each that is red; it also runs in --worker mode, so a lane gate refuses a breach.
# `identity` fails when any commit of BASE..HEAD, merges included, has an author or
# a committer other than the identity in `expected_identity` below (a lane hook has
# re-authored commits as another identity); it prints one FAIL line with the sha, the
# role and the identity found for each.
# `red-first` checks the range BASE..HEAD (commits that are not merges, oldest
# first, in topological order): each `fix` or `feat` commit needs a commit
# of the range that changes a test before it or in it, so a test may come in
# the same commit as the fix. A test is a Rust file under a tests/ directory,
# a Rust file with an added #[test] line, tests/gate-*.sh (not gate-lib.sh
# or gate-lock.sh), tests/*-selftest.sh or tests/test_*.py; helper scripts
# such as tests/gate-lib.sh and tests/ci-local.sh do not count (the rule
# lives in tests/red-first.sh, which the commit-msg hook runs). Else the step
# prints RED-FIRST MISSING with the subject and fails, unless the commit body
# has a line `No test: <reason>`. A `fix` commit that names finding ids (a
# word of its subject or body like sh-1, mc-55 or rtd-2) needs, for each id,
# a commit of the range before it, or itself, that names the same id and
# changes a test; the step prints one line with the sha and the id that
# misses. A fix committed before the cut time in tests/red-first.sh is
# checked by the any-test rule, not per id. With `--red-first-run` (the
# red-first step passes it) the Rust #[test] functions added by the test
# commits of each `fix` (the ones named above, after the previous fix of the
# same ids) are run at the fix's first parent, and at least one must fail
# there: else the step prints RED-FIRST NOT RED with the sha and the tests
# that pass. A test only in a tests/gate-*.sh, selftest or Python script, in
# the fix commit itself, or that did not run on the parent is named and not
# run (so are an edited test and a build error outside the test's file, and a
# gate cell beside a passing test); `No test: <reason>` opts out; the run
# covers the last 10 fix commits and ends with `N proven red, M not run`. `pre-commit` runs the hooks over all files (as CI does; ~2 min),
# with SKIP=cargo-clippy,lychee,vale as CI does, and fails when
# pre-commit is not installed.
# `ci-check` also runs tools/lint-ratchet (the allow, no-reason and eprintln counts may not grow),
# tools/sleep-ratchet (the count of waits in tests/*.sh may not grow),
# tools/size-ratchet (a file over 1,500 production lines may not grow),
# tools/style-ratchet (inline test modules over 150 lines, duplicate production windows and
# undocumented pub items may not grow), tools/clippy-ratchet (every member inherits the workspace
# lints; a lint with debt may not gain a site; docs/style-rust.md) and
# tools/cut-check (blocking: a plugin depending on a plugin or an extra workspace crate, an asset or
# link that leaves its crate, a name of another plugin beyond tools/cut-known.toml; it reports the
# new match arms on a kit enum since the merge base), each with its self-test.
# A step that passed but whose log has a line `SKIP: <reason>` did not check what it
# is for (a tool missing or too old, a cell that does not run): its line says SKIP, not
# PASS, and the summary after the steps lists each SKIP step with its reasons. A train
# stays honest: `--push` refuses while any step is SKIP unless the step is named by
# `--allow-skip` (a host gap the owner knows, e.g. `--allow-skip launcher-click`).
# Before the steps, tool_minimums (one table: tool|minimum|steps|source) is checked for the steps
# that will run: a tool in CHORA_TOOLS_BIN (default $HOME/.local/bin, where setup.sh puts the
# pinned fuzzel) that is new enough goes first on PATH for every step (the line `<tool> <found>
# from <dir>`); else a tool on PATH that is new enough is used; else the gate prints one line
# `merge-gate: <tool> <found> < <min> (<steps>)` and exits 1 before any step runs (no silent
# SKIP). A step named by --allow-skip (a host gap the owner knows) is not refused: it prints
# `SKIP: <tool> <found> < <min>`.
# A step fails when its exit code is not 0, when its log has a line that
# starts with `FAIL:` or `MISMATCH`, or when it has the line
# `test result: FAILED`. One line per step: name, PASS or FAIL, seconds,
# log path. A failed step prints the last 30 lines of its log.
# Every step runs with CHORA_GATE_RUN (the pid of the gate) and CHORA_GATE_STEP in its
# environment. A step that ends with a live chora* process of its tag, also one that left
# the group of the step with setsid, is FAIL: its log lists the pids, and they are ended.
# The stop of a red or interrupted gate ends the ones of the whole run. Never by name alone.
# With --jobs N, the steps after 2d-guard run up to N at once: each gate
# script has its own sockets and runtime directory and judges its
# programs by pid (the hook no-foreign-kill), and the steps mostly wait,
# so N=3 on 4 CPUs keeps their times. red-first to clippy and 2d-guard (a
# cold cargo build of its base) run one at a time, and gate-lib too (its self-test runs a gate that refuses while a compositor lives); pre-commit and docs wait for little CPU and run with the others. A line is printed when
# a step ends; after a failed step no further step starts and the running
# ones are stopped: each step runs in its own process group, and the gate ends
# the whole group of each running step on exit (TERM, KILL after 5 s) and waits.
#
# Usage: tests/merge-gate.sh [--only STEP,...] [--worker STEP,...] [--push BRANCH]
#                            [--tier fast] [--areas REF] [--cells STEP,...] [--keep-going]
#                            [--base REF] [--jobs N] [--allow-skip STEP,...] [--red-first-check]
#                            [--identity-check] [--list] [--commands]
#   --only STEP,...  run only these steps; never pushes
#   --worker STEP,...  the lane mode: ratchets, build, test, clippy and the steps
#                    named here (`--worker xp,hud`; `--worker ''` for none);
#                    never pushes
#   --base REF       the base of the merged range (default
#                    origin/ and the branch in tests/trunk)
#   --tier fast      run only the fast tier (the steps that every landing runs: red-first,
#                    identity, ratchets, gate-lib, ci-check, build, test, clippy, 2d-guard,
#                    package-deps, package-lists); never pushes
#   --areas REF      run the cells that tests/cells-for.sh picks for the paths changed from the
#                    merge base of REF and HEAD to HEAD (the one map of area cells: it always
#                    holds pre-commit, ci-check, build, test, clippy; a change of the core adds
#                    one smoke cell per look, a change of the harness picks every cell). With --tier the union runs. Never pushes; --list with
#                    it prints the steps that would run (tools/land.sh runs both)
#   --cells STEP,... run these steps too (with --tier or --areas, or alone); tools/land.sh uses it
#                    for the cells that the lane diff and the trunk delta both pick
#                    A known-red-* step runs only when --cells names it (or with --only): a tier or
#                    areas plan drops it, as the full gate does (sh-89)
#   --keep-going     a red step does not stop the gate: the steps after it run, the run ends
#                    with `red steps: A B` and exit 1 (a red build, red-first, identity or
#                    ratchets still stops it: no binary, or a verdict that no later step can
#                    change). The run of tools/trunk-watch.sh on a trunk head; never pushes
#   --push BRANCH    after every step passed, `git push origin HEAD:BRANCH`;
#                    refuses when the work tree has uncommitted changes
#   --allow-skip STEP,...  steps that may be SKIP when --push runs; a SKIP
#                    step not named here makes --push refuse
#   --jobs N         run up to N steps after 2d-guard at once (default 1)
#   --red-first-check  run only the red-first check, without the lock
#   --red-first-run  with --red-first-check: also run each fix's tests on its parent
#   --identity-check run only the identity check, without the lock
#   --list           print the step names, one per line
#   --commands       print `name|command` of each step, one per line
#   -h, --help       this text
#   MERGE_GATE_IDENTITY  the expected identity, instead of expected_identity
#   MERGE_GATE_NESTED  set by the self-test's own gate-lib run: the gate-lib
#                     step then skips merge-gate-selftest.sh (no recursion)
#   MERGE_GATE_STEPS  file with one `name|command` per line, instead of the
#                     steps above (the self-test uses it). A line `alias:OLD|A,B,C`
#                     is no step: `--only OLD` runs the steps A, B and C (the
#                     shards of a step that was cut into parts).
#   MERGE_GATE_CELLS_FOR  a script instead of tests/cells-for.sh for --areas (the self-test
#                     tests/merge-gate-tier-selftest.sh uses it)
#   MERGE_GATE_RUNS   directory for the run directories (default: /tmp)
#   CHORA_GATE_LOCK   the lock file of the gates (see tests/gate-lock.sh)
# A run that starts has at least 6 GB free on / (D90): under that the gate prints df and exits 1.
# A shallow clone fails at once (git fetch --unshallow first, R18).
# When the session branch of BASE exists here, the gate fetches it and warns when its head differs
# from the head on origin (a drift of the container).
# Exit status: 0 all steps passed, 1 a step failed or the push was
# refused, 2 a usage error.
set -u

expected_identity="Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com>"

repo=$(cd "$(dirname "$0")/.." && pwd)

usage() { sed -n '2,/^set -u/p' "$0" | sed '$d; s/^# \{0,1\}//'; }
die() {
    echo "merge-gate: $*" >&2
    exit 2
}

only=""
keep_going=""
tier=""
areas_ref=""
cells_list=""
worker=""
worker_mode=""
push_branch=""
base=origin/$(head -n 1 "$repo/tests/trunk")
red_check=""
red_run=""
id_check=""
list_steps=""
list_commands=""
jobs_max=1
allow_skip=""
while [ $# -gt 0 ]; do
    case $1 in
    -h | --help)
        usage
        exit 0
        ;;
    --only)
        [ $# -ge 2 ] || die "--only needs a list of steps"
        only=$2
        shift 2
        ;;
    --worker)
        [ $# -ge 2 ] || die "--worker needs a list of steps (may be empty)"
        worker=$2
        worker_mode=1
        shift 2
        ;;
    --base)
        [ $# -ge 2 ] || die "--base needs a ref"
        base=$2
        shift 2
        ;;
    --keep-going)
        keep_going=1
        shift
        ;;
    --tier)
        [ $# -ge 2 ] || die "--tier needs a tier name (fast)"
        tier=$2
        shift 2
        ;;
    --areas)
        [ $# -ge 2 ] || die "--areas needs a ref"
        areas_ref=$2
        shift 2
        ;;
    --cells)
        [ $# -ge 2 ] || die "--cells needs a list of steps"
        cells_list=$2
        shift 2
        ;;
    --red-first-check)
        red_check=1
        shift
        ;;
    --red-first-run)
        red_run=1
        shift
        ;;
    --identity-check)
        id_check=1
        shift
        ;;
    --list)
        list_steps=1
        shift
        ;;
    --commands)
        list_commands=1
        shift
        ;;
    --jobs)
        [[ ${2:-} =~ ^[1-9][0-9]*$ ]] || die "--jobs needs a number above 0"
        jobs_max=$2
        shift 2
        ;;
    --allow-skip)
        [ $# -ge 2 ] || die "--allow-skip needs a list of steps"
        allow_skip=$2
        shift 2
        ;;
    --push)
        [ $# -ge 2 ] || die "--push needs a branch"
        push_branch=$2
        shift 2
        ;;
    *) die "unknown argument $1" ;;
    esac
done

. "$repo/tests/red-first.sh"

red_first() {
    local missing=0 seen=0 sha subject body ids test_ids="" notes
    git -C "$repo" rev-parse --verify -q "$base" >/dev/null || die "no base ref $base"
    while read -r sha; do
        [ -n "$sha" ] || continue
        subject=$(git -C "$repo" log -1 --format=%s "$sha")
        if (cd "$repo" && commit_changes_test "$sha"); then
            seen=1
            ids=$(cd "$repo" && commit_ids "$sha")
            test_ids+="$ids"$'\n'
            continue
        fi
        needs_test "$subject" || continue
        body=$(git -C "$repo" log -1 --format=%b "$sha")
        grep -Eq '^No test: .+' <<<"$body" && continue
        ids=""
        ! is_fix "$subject" || ids=$(cd "$repo" && fix_ids "$sha")
        if [ -n "$ids" ]; then
            notes=$(id_verdict "$ids" "$test_ids" "$(git -C "$repo" log -1 --format=%h "$sha")") && continue
            echo "RED-FIRST MISSING: $(git -C "$repo" log -1 --format='%h %s' "$sha")"
            echo "$notes"
            missing=1
            continue
        fi
        [ "$seen" = 0 ] || continue
        echo "RED-FIRST MISSING: $(git -C "$repo" log -1 --format='%h %s' "$sha")"
        missing=1
    done < <(git -C "$repo" rev-list --reverse --no-merges --topo-order "$base..HEAD")
    [ "$missing" = 0 ] && echo "red-first: every fix and feat commit has a test before it or in it (a fix that names a finding id: a test commit that names it)"
    [ -z "$red_run" ] || (cd "$repo" && red_first_run "$base") || missing=1
    return "$missing"
}

identity() {
    local want=${MERGE_GATE_IDENTITY:-$expected_identity} bad=0 sha author committer
    git -C "$repo" rev-parse --verify -q "$base" >/dev/null || die "no base ref $base"
    [ -z "${MERGE_GATE_IDENTITY:-}" ] || echo "identity: MERGE_GATE_IDENTITY overrides the expected identity: $want"
    while IFS=$'\t' read -r sha author committer; do
        [ -n "$sha" ] || continue
        if [ "$author" != "$want" ]; then
            echo "FAIL: $sha author is $author, want $want"
            bad=1
        fi
        if [ "$committer" != "$want" ]; then
            echo "FAIL: $sha committer is $committer, want $want"
            bad=1
        fi
    done < <(git -C "$repo" log --format='%h%x09%an <%ae>%x09%cn <%ce>' "$base..HEAD")
    [ "$bad" = 0 ] && echo "identity: every commit of $base..HEAD has the identity $want"
    return "$bad"
}

if [ -n "$red_check" ]; then
    red_first
    exit $?
fi
if [ -n "$id_check" ]; then
    identity
    exit $?
fi

default_steps() {
    cat <<STEPS
red-first|tests/merge-gate.sh --red-first-check --red-first-run --base "$base"
identity|tests/merge-gate.sh --identity-check --base "$base"
ratchets|bad=0; for r in sleep-ratchet "size-ratchet --base $(git merge-base "$base" HEAD)" lint-ratchet style-ratchet; do n=\${r%% *}; tools/\$r >"\${TMPDIR:-/tmp}/ratchets.\$\$" 2>&1 || { bad=1; echo "FAIL: \$n: \$(tail -1 "\${TMPDIR:-/tmp}/ratchets.\$\$")"; }; cat "\${TMPDIR:-/tmp}/ratchets.\$\$"; rm -f "\${TMPDIR:-/tmp}/ratchets.\$\$"; done; exit \$bad
gate-lib|{ tests/gate-lib-selftest.sh && tests/under-load-selftest.sh && tests/cells-for-selftest.sh && tests/trunk-selftest.sh && tests/known-red-selftest.sh && tests/nested-diag-selftest.sh && tests/matrix-cap-selftest.sh && tests/red-first-selftest.sh && tests/shard-selftest.sh && tests/merge-gate-tier-selftest.sh && tests/land-selftest.sh && tests/trunk-watch-selftest.sh; } & a=\$!; [ x\${MERGE_GATE_NESTED:-} != x ] || tests/merge-gate-selftest.sh; b=\$?; wait \$a && [ \$b = 0 ]
selftests|tests/gate-ratchets-selftest.sh && tests/gate-leak-selftest.sh
ci-check|tools/cut-check --base "$(git merge-base "$base" HEAD)" && tests/ci-local.sh machete && tests/cut-check-selftest.sh && tests/grab-gap-check.py && tests/grab-gap-check-selftest.sh && tests/agent-sandbox.sh && tests/gate-0.7-9.sh && tests/gate-0.8-5.sh && tests/gate-0.8-8.sh && tests/gate-0.8-plugin-runtime.sh && tests/packaging-files.py && tests/flavor-units.py && tests/screenshot-notice.sh && tests/tiling-scripts-selftest.sh && tests/runtime-dir-selftest.sh && tests/packaging-files-selftest.sh && tools/size-ratchet --base "$(git merge-base "$base" HEAD)" && tests/size-ratchet-selftest.sh && tools/lint-ratchet && tests/lint-ratchet-selftest.sh && tools/sleep-ratchet && tests/sleep-ratchet-selftest.sh && tools/style-ratchet && tests/style-ratchet-selftest.sh && tools/clippy-ratchet && tests/clippy-ratchet-selftest.sh && tests/ratchet-raise-selftest.sh
build|cargo build --workspace --locked
test|cargo test --workspace --locked --no-fail-fast
clippy|cargo clippy --workspace --all-targets --locked -- -D warnings
2d-guard|tests/2d-guard.sh 8742dee
package-deps|tests/gate-package-deps.sh
package-lists|tests/gate-package-lists.sh
acts-construct|BIN=$repo/target/debug tests/gate-acts.sh --no-unit --no-selftest construct
pull|BIN=$repo/target/debug tests/gate-construct-pull.sh
leak|tests/leak-verdict-selftest.sh && BIN=$repo/target/debug tests/gate-leak.sh
pre-commit|command -v pre-commit >/dev/null || { echo "FAIL: pre-commit is not installed"; exit 1; }; SKIP=cargo-clippy,lychee,vale pre-commit run --all-files
docs|command -v mkdocs >/dev/null || { if git diff --quiet "\$(git merge-base "$base" HEAD)" -- docs mkdocs.yml; then echo "SKIP: mkdocs is not installed (docs unchanged)"; exit 0; fi; echo "FAIL: mkdocs is not installed and docs changed"; exit 1; }; site=\$(mktemp -d /tmp/chora-docs.XXXXXX) && mkdocs build --strict --quiet --site-dir "\$site"; rc=\$?; rm -rf "\$site"; exit \$rc
matrix|tests/gate-handover-matrix.sh && tests/gate-give-holders.sh && tests/gate-handover-shared.sh && BIN=$repo/target/debug tests/gate-join-keys.sh && BIN=$repo/target/debug tests/gate-click-routes.sh && BIN=$repo/target/debug tests/gate-injected-presses.sh && BIN=$repo/target/debug tests/gate-start-tap.sh
xp|tests/xp.sh "$repo/target/debug"
virtual|BIN=$repo/target/debug tests/gate-handover-virtual.sh && BIN=$repo/target/debug tests/gate-keys-route.sh
xp-faces|BIN=$repo/target/debug tests/gate-xp-faces.sh
xp-paperclip|BIN=$repo/target/debug tests/gate-xp-paperclip.sh
xp-fields|BIN=$repo/target/debug tests/gate-xp-fields.sh
xp-readable|BIN=$repo/target/debug tests/gate-xp-readable.sh && BIN=$repo/target/debug tests/gate-xp-popup-bubble.sh && BIN=$repo/target/debug tests/gate-xp-border.sh && BIN=$repo/target/debug tests/gate-xp-dialog-drag.sh && BIN=$repo/target/debug tests/gate-xp-dialog-keys.sh && BIN=$repo/target/debug tests/gate-xp-volume.sh && BIN=$repo/target/debug tests/gate-xp-customize.sh
xp-question|BIN=$repo/target/debug tests/gate-xp-question.sh
xp-chat-idle|BIN=$repo/target/debug tests/gate-xp-chat-idle.sh
xp-helper|BIN=$repo/target/debug tests/gate-xp-helper.sh
xp-notepad|BIN=$repo/target/debug tests/gate-xp-notepad.sh && BIN=$repo/target/debug tests/gate-xp-notepad-fallback.sh && BIN=$repo/target/debug tests/gate-xp-notepad-gui-only.sh
hud|BIN=$repo/target/debug tests/gate-hud.sh
layout-light-s|THEMES=light SIZES=1280x720 BIN=$repo/target/debug tests/gate-construct-layout.sh
layout-light-l|THEMES=light SIZES=2560x1440@2 BIN=$repo/target/debug tests/gate-construct-layout.sh
layout-dark-s|THEMES=dark SIZES=1280x720 BIN=$repo/target/debug tests/gate-construct-layout.sh
layout-dark-l|THEMES=dark SIZES=2560x1440@2 BIN=$repo/target/debug tests/gate-construct-layout.sh
tiling-audit|BIN=$repo/target/debug tests/gate-tiling-audit.sh
tiling-look-1|BIN=$repo/target/debug tests/gate-tiling-wobbly.sh && BIN=$repo/target/debug tests/gate-tiling-bar-palette.sh
tiling-look-2|BIN=$repo/target/debug tests/gate-tiling-bar-spec.sh && BIN=$repo/target/debug tests/gate-tiling-look-r2.sh
tiling-look-3|BIN=$repo/target/debug tests/gate-tiling-power.sh && BIN=$repo/target/debug tests/gate-tiling-print-notice.sh
tiling-empty|BIN=$repo/target/debug tests/gate-tiling-empty-output.sh
chat-keys|BIN=$repo/target/debug tests/gate-chat-keys.sh
acts-tiling|BIN=$repo/target/debug tests/gate-acts.sh tiling
acts-xp|BIN=$repo/target/debug tests/gate-acts.sh --no-unit --no-selftest xp
acts-mc|BIN=$repo/target/debug tests/gate-acts.sh --no-unit --no-selftest mc
doors-a|BIN=$repo/target/debug tests/gate-doors.sh xp tiling
doors-b|BIN=$repo/target/debug tests/gate-doors.sh mc construct
last-words|CHORA_BIN=$repo/target/debug tests/last-words.sh
cube|BIN=$repo/target/debug tests/gate-construct-cube.sh
one-cube|BIN=$repo/target/debug tests/gate-one-cube.sh
cylinder|BIN=$repo/target/debug tests/gate-cylinder.sh
placed|BIN=$repo/target/debug tests/gate-construct-placed.sh
construct-hud-light|THEMES=light BIN=$repo/target/debug tests/gate-construct-hud.sh
construct-hud-dark|THEMES=dark BIN=$repo/target/debug tests/gate-construct-hud.sh
construct-extra|BIN=$repo/target/debug tests/gate-construct-k1.sh && BIN=$repo/target/debug tests/gate-construct-mcpane.sh && BIN=$repo/target/debug tests/gate-construct-nested.sh && BIN=$repo/target/debug tests/gate-construct-k2a.sh && BIN=$repo/target/debug tests/gate-construct-windows.sh && BIN=$repo/target/debug tests/gate-construct-3d.sh && BIN=$repo/target/debug tests/gate-construct-i3.sh && BIN=$repo/target/debug tests/gate-construct-focus.sh && BIN=$repo/target/debug tests/gate-construct-close.sh && BIN=$repo/target/debug tests/gate-construct-drop.sh && BIN=$repo/target/debug tests/gate-construct-handover.sh
out|BIN=$repo/target/debug tests/gate-construct-out.sh
winit|BIN=$repo/target/debug tests/gate-virtual-winit.sh
wm-pane|BIN=$repo/target/debug tests/gate-construct-wm-pane.sh
pane-keys|BIN=$repo/target/debug tests/gate-construct-pane-keys.sh
walk|BIN=$repo/target/debug tests/gate-construct-walk.sh
keys|BIN=$repo/target/debug tests/gate-construct-keys.sh && BIN=$repo/target/debug tests/gate-construct-keys-persona.sh && BIN=$repo/target/debug tests/gate-probe-hangup.sh
pixels|tests/gate-construct-pixels.sh
mc-paths|BIN=$repo/target/debug tests/gate-mc-paths.sh
mc-sofa|BIN=$repo/target/debug tests/gate-mc-sofa.sh
screencast|BIN=$repo/target/debug tests/gate-screencast.sh && BIN=$repo/target/debug tests/gate-screencast.sh tiling && BIN=$repo/target/debug tests/gate-screencast.sh xp && BIN=$repo/target/debug tests/gate-screencast.sh construct
mc-column|BIN=$repo/target/debug tests/gate-mc-column.sh
mc-handover|BIN=$repo/target/debug tests/gate-mc-handover.sh
launcher-click|BIN=$repo/target/debug tests/gate-launcher-click.sh
launcher-mc|BIN=$repo/target/debug tests/gate-launcher-mc.sh
mc-remote|BIN=$repo/target/debug tests/gate-mc-remote.sh
voice-acp|BIN=$repo/target/debug tests/voice-acp.sh
voice-events|BIN=$repo/target/debug tests/voice-events.sh
voice-look|BIN=$repo/target/debug tests/gate-voice-look.sh
agent|out=\$(mktemp -d /tmp/chora-agent-gate.XXXXXX) && tests/agent.sh "$repo/target/debug" "\$out" && rm -rf "\$out"
tiling-keys-more|BIN=$repo/target/debug tests/gate-tiling-keys.sh && BIN=$repo/target/debug tests/gate-tiling-keycaps.sh && BIN=$repo/target/debug tests/gate-tiling-bar-keys.sh && BIN=$repo/target/debug tests/gate-tiling-chip.sh && BIN=$repo/target/debug tests/gate-tiling-programs.sh
tiling-windows|BIN=$repo/target/debug tests/gate-tiling-focus.sh && BIN=$repo/target/debug tests/gate-tiling-close.sh && BIN=$repo/target/debug tests/gate-tiling-close-full.sh && BIN=$repo/target/debug tests/gate-tiling-drag.sh && BIN=$repo/target/debug tests/gate-tiling-picker.sh && BIN=$repo/target/debug tests/gate-tiling-follow.sh && BIN=$repo/target/debug tests/gate-tiling-doors.sh && BIN=$repo/target/debug tests/gate-tiling-bar-programs.sh && BIN=$repo/target/debug tests/gate-tiling-launcher-leaves.sh && BIN=$repo/target/debug tests/gate-tiling-calendar-keys.sh && BIN=$repo/target/debug tests/gate-tiling-swallow.sh && BIN=$repo/target/debug tests/gate-swallow-chords.sh && BIN=$repo/target/debug tests/gate-tiling-gaps.sh && BIN=$repo/target/debug tests/gate-tiling-motion.sh
tiling-system|BIN=$repo/target/debug tests/gate-tiling-reload.sh && BIN=$repo/target/debug tests/gate-tiling-reload-notice.sh && BIN=$repo/target/debug tests/gate-tiling-system.sh
handover|BIN=$repo/target/debug tests/gate-handover.sh && BIN=$repo/target/debug tests/gate-looks-move.sh
mc-scale|BIN=$repo/target/debug tests/gate-mc-scale.sh
mc-morning|BIN=$repo/target/debug tests/gate-mc-morning.sh
watchdog-starved|BIN=$repo/target/debug tests/gate-watchdog-starved.sh
xp-run|BIN=$repo/target/debug tests/gate-xp-run.sh
xp-drop|BIN=$repo/target/debug tests/gate-xp-drop.sh
demo|BIN=$repo/target/debug tests/gate-demo.sh
effects|BIN=$repo/target/debug tests/gate-effects.sh && BIN=$repo/target/debug tests/gate-effects-fire.sh && BIN=$repo/target/debug tests/gate-effects-looks.sh xp && BIN=$repo/target/debug tests/gate-effects-looks.sh mc && BIN=$repo/target/debug tests/gate-effects-looks.sh construct && BIN=$repo/target/debug tests/gate-effects-construct-panes.sh
known-red-playbook|BIN=$repo/target/debug tests/gate-playbook.sh
playbook-tiling|BIN=$repo/target/debug tests/gate-playbook-tiling.sh
tiling-bar|BIN=$repo/target/debug tests/gate-tiling-bar.sh && BIN=$repo/target/debug tests/gate-tiling-spacing.sh && BIN=$repo/target/debug tests/gate-tiling-notice.sh && BIN=$repo/target/debug tests/gate-tiling-one-bar.sh
tiling-theme|BIN=$repo/target/debug tests/gate-tiling-theme.sh
settings-dark|BIN=$repo/target/debug tests/gate-settings-dark.sh && BIN=$repo/target/debug tests/gate-settings-rows.sh
settings-dark-paths|BIN=$repo/target/debug tests/gate-settings-dark-paths.sh && BIN=$repo/target/debug tests/gate-settings-dark-paths-selftest.sh
live-check|BIN=$repo/target/debug tests/gate-live-check.sh
tiling-disc|BIN=$repo/target/debug tests/gate-tiling-focus-key.sh && BIN=$repo/target/debug tests/gate-tiling-settings.sh && BIN=$repo/target/debug tests/gate-persona-keep.sh
mc-host|BIN=$repo/target/debug tests/gate-mc-host.sh
persona-selftest|BIN=$repo/target/debug tests/persona-selftest.sh
alias:acts|acts-tiling,acts-xp,acts-mc,acts-construct
alias:layout|layout-light-s,layout-light-l,layout-dark-s,layout-dark-l
alias:construct-hud|construct-hud-light,construct-hud-dark
alias:doors|doors-a,doors-b
alias:tiling-look|tiling-look-1,tiling-look-2,tiling-look-3
alias:e2e|e2e-1,e2e-2
e2e-1|tests/e2e-sequence.sh --shard 1/2 "$repo/target/debug"
e2e-2|tests/e2e-sequence.sh --shard 2/2 "$repo/target/debug"
STEPS
}

if [ -n "${MERGE_GATE_STEPS:-}" ]; then
    steps=$(cat "$MERGE_GATE_STEPS") || die "cannot read $MERGE_GATE_STEPS"
else
    steps=$(default_steps)
fi

aliases=$(grep '^alias:' <<<"$steps")
steps=$(grep -v '^alias:' <<<"$steps")

step_names=()
step_commands=()
while IFS='|' read -r name command; do
    [ -n "$name" ] || continue
    step_names+=("$name")
    step_commands+=("$command")
done <<<"$steps"

fast_tier="red-first,identity,ratchets,gate-lib,ci-check,build,test,clippy,2d-guard,package-deps,package-lists"
tier_mode=""
if [ -n "$tier$areas_ref$cells_list" ]; then
    [ -z "$only" ] && [ -z "$worker_mode" ] || die "--tier, --areas and --cells exclude --only and --worker"
    [ -z "$push_branch" ] || die "--tier, --areas and --cells never push"
    case $tier in "" | fast) ;; *) die "unknown tier $tier (the tiers: fast)" ;; esac
    tier_mode=1
    want=""
    [ "$tier" != fast ] || want=$fast_tier
    if [ -n "$areas_ref" ]; then
        cells_script=${MERGE_GATE_CELLS_FOR:-$repo/tests/cells-for.sh}
        area_base=$areas_ref
        [ -n "${MERGE_GATE_CELLS_FOR:-}" ] || area_base=$(git -C "$repo" merge-base "$areas_ref" HEAD) || die "no merge base of $areas_ref and HEAD"
        areas_plan=$("$cells_script" --base "$area_base" --head HEAD) || die "tests/cells-for.sh failed for $areas_ref"
        want="${want:+$want,}$areas_plan"
    fi
    want="${want:+$want,}$cells_list"
    expanded=""
    IFS=',' read -ra wanted_steps <<<"$want"
    for w in "${wanted_steps[@]}"; do
        [ -n "$w" ] || continue
        expanded+=",$(sed -n "s/^alias:$w|//p" <<<"$aliases" | grep . || echo "$w")"
    done
    want=${expanded#,}
    IFS=',' read -ra wanted_steps <<<"$want"
    for w in "${wanted_steps[@]}"; do
        [ -n "$w" ] || continue
        found=0
        for name in "${step_names[@]}"; do
            [ "$name" != "$w" ] || found=1
        done
        [ "$found" = 1 ] || [ -n "${MERGE_GATE_STEPS:-}" ] || die "the tier names the unknown step $w"
    done
    picked_steps=()
    for name in "${step_names[@]}"; do
        case ",$want," in *",$name,"*) ;; *) continue ;; esac
        case $name in known-red-*) case ",$cells_list," in *",$name,"*) ;; *) continue ;; esac ;; esac
        picked_steps+=("$name")
    done
    only=$(IFS=,; echo "${picked_steps[*]-}")
fi

if [ -n "$list_commands" ]; then
    printf '%s\n' "$steps"
    exit 0
fi


if [ -n "$list_steps" ]; then
    if [ -n "$tier_mode" ]; then
        [ -z "$only" ] || tr ',' '\n' <<<"$only"
    else
        printf '%s\n' "${step_names[@]}"
    fi
    exit 0
fi

if [ -n "$tier_mode" ] && [ -z "$only" ]; then
    echo "merge-gate: the tier and the changed paths pick no step"
    exit 0
fi

if [ -z "$only" ] && [ -z "${worker_mode:-}" ]; then
    kept_names=()
    kept_commands=()
    for i in "${!step_names[@]}"; do
        case ${step_names[$i]} in known-red-*) continue ;; esac
        kept_names+=("${step_names[$i]}")
        kept_commands+=("${step_commands[$i]}")
    done
    step_names=("${kept_names[@]}")
    step_commands=("${kept_commands[@]}")
fi

selected() {
    [ -z "$only" ] && return 0
    case ",$only," in *",$1,"*) return 0 ;; esac
    return 1
}

if [ -n "$worker_mode" ]; then
    [ -z "$only" ] || die "--worker and --only exclude each other"
    [ -z "$push_branch" ] || die "--worker never pushes"
    only="ratchets,build,test,clippy${worker:+,$worker}"
fi

if [ -n "$only" ]; then
    expanded=""
    IFS=',' read -ra wanted <<<"$only"
    for want in "${wanted[@]}"; do
        expanded+=",$(sed -n "s/^alias:$want|//p" <<<"$aliases" | grep . || echo "$want")"
    done
    only=${expanded#,}
    IFS=',' read -ra wanted <<<"$only"
    for want in "${wanted[@]}"; do
        found=0
        for name in "${step_names[@]}"; do
            [ "$name" != "$want" ] || found=1
        done
        [ "$found" = 1 ] || die "unknown step $want"
    done
fi

[ -z "$keep_going" ] || [ -z "$push_branch" ] || die "--keep-going never pushes"
if [ -n "$push_branch" ] && [ -z "$only" ]; then
    dirty=$(cd "$repo" && git status --porcelain) || die "git status failed"
    if [ -n "$dirty" ]; then
        echo "merge-gate: the work tree has uncommitted changes; nothing runs" >&2
        exit 1
    fi
fi

min_free_gb=6
check_free_space() {
    local free_kb
    free_kb=$(df -Pk / | awk 'NR == 2 {print $4}')
    [ "${free_kb:-0}" -ge $((min_free_gb * 1024 * 1024)) ] && return 0
    df -h /
    echo "merge-gate: only $((${free_kb:-0} / 1024 / 1024)) GB free on /, $min_free_gb GB are needed (D90); free space and run again" >&2
    return 1
}

warn_on_drift() {
    local branch=${base#origin/} local_sha origin_sha
    local_sha=$(git -C "$repo" rev-parse --verify -q "refs/heads/$branch") || return 0
    [ -n "$local_sha" ] || return 0
    timeout 30 git -C "$repo" fetch -q origin "$branch" 2>/dev/null ||
        echo "merge-gate: WARNING: cannot fetch origin $branch, so the drift check uses the last fetch"
    origin_sha=$(git -C "$repo" rev-parse --verify -q "$base") || return 0
    [ "$local_sha" = "$origin_sha" ] ||
        echo "merge-gate: WARNING: drift: $branch is at ${local_sha:0:8}, $base at ${origin_sha:0:8} (D90)"
}

check_full_history() {
    [ "$(git -C "$repo" rev-parse --is-shallow-repository)" != true ] && return 0
    echo "merge-gate: this is a shallow clone; run git fetch --unshallow and start again (R18)" >&2
    return 1
}

tool_minimums() {
    cat <<TOOLS
fuzzel|1.11|launcher-click,launcher-mc,mc-remote,keys|findings/mc.md mc-47 (1.9.2 ignores clicks, 1.11.1 works), tests/gate-package-deps.sh (fuzzel >= 1.11)
TOOLS
}

tools_bin=${CHORA_TOOLS_BIN:-${HOME:-/root}/.local/bin}

version_at_least() {
    [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | head -n 1)" = "$1" ]
}

preflight_tools() {
    local tool min need _source found i name wanted bad=0
    while IFS='|' read -r tool min need _source; do
        [ -n "$tool" ] || continue
        wanted=()
        for i in "${!step_names[@]}"; do
            name=${step_names[$i]}
            case ",$need," in *",$name,"*) ! selected "$name" || wanted+=("$name") ;; esac
        done
        [ "${#wanted[@]}" -gt 0 ] || continue
        if [ -x "$tools_bin/$tool" ]; then
            found=$("$repo/tests/tool-version.sh" "$tools_bin/$tool")
            if [ -n "$found" ] && version_at_least "$min" "$found"; then
                PATH="$tools_bin:$PATH"
                export PATH
                echo "merge-gate: $tool $found from $tools_bin"
                continue
            fi
        fi
        found=missing
        command -v "$tool" >/dev/null 2>&1 && found=$("$repo/tests/tool-version.sh" "$tool")
        [ -n "$found" ] || found=unknown
        case $found in
        missing | unknown) ;;
        *) version_at_least "$min" "$found" && continue ;;
        esac
        local blocked=()
        for name in "${wanted[@]}"; do
            case ",$allow_skip," in
            *",$name,"*)
                for i in "${!step_names[@]}"; do
                    [ "${step_names[$i]}" != "$name" ] || step_commands[i]="echo 'SKIP: $tool $found < $min'"
                done
                ;;
            *) blocked+=("$name") ;;
            esac
        done
        [ "${#blocked[@]}" -gt 0 ] || continue
        echo "merge-gate: $tool $found < $min ($(IFS=,; echo "${blocked[*]}")): put $tool $min or newer in $tools_bin (setup.sh does), or pass --allow-skip $(IFS=,; echo "${blocked[*]}") for a host gap you know" >&2
        bad=1
    done < <(tool_minimums)
    [ "$bad" = 0 ] || exit 1
}

check_free_space || exit 1
check_full_history || exit 1
warn_on_drift
preflight_tools

. "$repo/tests/gate-lock.sh"
gate_lock merge-gate || die "cannot take the gate lock"

refuse_leftover_compositors() {
    local cmdline pid left=
    [ -z "${MERGE_GATE_NESTED:-}" ] || return 0
    for cmdline in /proc/[0-9]*/cmdline; do
        pid=${cmdline#/proc/}
        pid=${pid%/cmdline}
        [ "$pid" != "$$" ] || continue
        if tr '\0' ' ' <"$cmdline" 2>/dev/null | grep -Eq '(^|/)chora --headless '; then
            left+="  pid $pid: $(tr '\0' ' ' <"$cmdline")"$'\n'
        fi
    done
    [ -n "$left" ] || return 0
    echo "merge-gate: a chora --headless of an earlier run lives and takes CPU from the cells; end it, then run again:" >&2
    printf '%s' "$left" >&2
    exit 1
}
refuse_leftover_compositors

runs=${MERGE_GATE_RUNS:-/tmp}
mkdir -p "$runs" || die "no run directory"
run_dir=$(mktemp -d "$runs/merge-gate.XXXXXX") || die "no run directory"
echo "run directory: $run_dir"
plan=""
for name in "${step_names[@]}"; do
    ! selected "$name" || plan+="${plan:+,}$name"
done
echo "plan: $plan"

declare -A running=()
declare -A started=()
skipped_steps=()
skipped_reasons=()
red_steps=()
group_alive() {
    kill -0 -- "-$1" 2>/dev/null
}
export CHORA_GATE_RUN=$$
stray_pids() {
    local dir pid comm state env
    for dir in /proc/[0-9]*; do
        pid=${dir#/proc/}
        [ "$pid" != "$$" ] || continue
        comm=$(cat "$dir/comm" 2>/dev/null) || continue
        case $comm in chora*) ;; *) continue ;; esac
        state=$(sed -n 's/^State:[[:space:]]*\(.\).*/\1/p' "$dir/status" 2>/dev/null)
        [ -n "$state" ] && [ "$state" != Z ] || continue
        env=$(tr '\0' '\n' <"$dir/environ" 2>/dev/null) || continue
        grep -qx "CHORA_GATE_RUN=$$" <<<"$env" || continue
        [ -z "${1:-}" ] || grep -qx "CHORA_GATE_STEP=$1" <<<"$env" || continue
        echo "$pid $comm"
    done
}
poll() {
    local tries=$1 n
    shift
    for ((n = 0; n < tries; n++)); do
        "$@" && return 0
        sleep 0.1
    done
    return 1
}
no_strays() { [ -z "$(stray_pids "$@")" ]; }
none_alive() {
    local pid
    for pid in "${!running[@]}"; do
        ! group_alive "$pid" || return 1
    done
}
end_strays() {
    local pids
    mapfile -t pids < <(stray_pids "$@" | cut -d' ' -f1)
    [ "${#pids[@]}" -gt 0 ] || return 0
    kill -TERM "${pids[@]}" 2>/dev/null
    poll 30 no_strays "$@" || kill -KILL "${pids[@]}" 2>/dev/null
}
stop_children() {
    local pid
    for pid in "${!running[@]}"; do
        kill -TERM -- "-$pid" 2>/dev/null
    done
    poll 50 none_alive
    for pid in "${!running[@]}"; do
        ! group_alive "$pid" || kill -KILL -- "-$pid" 2>/dev/null
    done
    for pid in "${!running[@]}"; do
        wait "$pid" 2>/dev/null
    done
    running=()
    end_strays
}
on_signal() {
    stop_children
    echo "merge-gate: interrupted" >&2
    exit 1
}
trap on_signal INT TERM
trap stop_children EXIT

log_reasons() {
    sed -n 's/^SKIP: //p' "$1" | paste -sd ';' - | sed 's/;/; /g'
}

log_failed() {
    grep -Eq '^(FAIL:|MISMATCH|test result: FAILED)' "$1"
}

known_red_unfired() {
    local file=${CHORA_KNOWN_RED:-$repo/tests/known-red.txt} step text id _date out=""
    [ -r "$file" ] || return 0
    while IFS='|' read -r step text id _date; do
        case $step in "" | "#"*) continue ;; esac
        [ "$step" = "$1" ] || continue
        grep -qxF "KNOWN-RED: $text" "$2" || out+="$text ($id); "
    done <"$file"
    printf '%s' "${out%; }"
}

start_step() {
    local log=$run_dir/${step_names[$1]}.log
    (cd "$repo" && CHORA_GATE_STEP=${step_names[$1]} exec setsid bash -c "${step_commands[$1]}") >"$log" 2>&1 &
    running[$!]=$1
    started[$!]=$SECONDS
}

wait_step() {
    local pid code i name log left result=PASS
    wait -n -p pid "${!running[@]}"
    code=$?
    i=${running[$pid]}
    unset "running[$pid]"
    name=${step_names[$i]}
    log=$run_dir/$name.log
    if [ "$code" != 0 ] || log_failed "$log"; then
        result=FAIL
    fi
    poll 30 no_strays "$name"
    left=$(stray_pids "$name")
    if [ -n "$left" ]; then
        {
            echo "FAIL: the step left chora processes behind (pid, name):"
            echo "$left"
        } >>"$log"
        end_strays "$name"
        result=FAIL
    fi
    if [ "$result" != FAIL ]; then
        unfired=$(known_red_unfired "$name" "$log")
        if [ -n "$unfired" ]; then
            echo "FAIL: a known-red entry did not fire, remove the entry from tests/known-red.txt: $unfired" >>"$log"
            result=FAIL
        fi
    fi
    if [ "$result" = PASS ] && grep -q '^SKIP: ' "$log"; then
        result=SKIP
        skipped_steps+=("$name")
        skipped_reasons+=("$(log_reasons "$log")")
    fi
    printf '%-10s %-4s %5ss %s\n' "$name" "$result" "$((SECONDS - started[$pid]))" "$log"
    if [ "$result" = FAIL ]; then
        if [ -n "$keep_going" ] && ! [[ ",build,red-first,identity,ratchets," == *",$name,"* ]]; then
            echo "exit code $code; last 30 lines of $log:"
            tail -n 30 "$log"
            red_steps+=("$name")
            return 0
        fi
        stop_children
        echo "exit code $code; last 30 lines of $log:"
        tail -n 30 "$log"
        red_steps+=("$name")
        [ -z "$keep_going" ] || echo "red steps: ${red_steps[*]}"
        exit 1
    fi
}

serial_steps=",red-first,identity,ratchets,gate-lib,build,test,clippy,2d-guard,"
for i in "${!step_names[@]}"; do
    selected "${step_names[$i]}" || continue
    if [ "$jobs_max" = 1 ] || [[ $serial_steps == *",${step_names[$i]},"* ]]; then
        while [ "${#running[@]}" -gt 0 ]; do wait_step; done
        start_step "$i"
        wait_step
        continue
    fi
    while [ "${#running[@]}" -ge "$jobs_max" ]; do wait_step; done
    start_step "$i"
done
while [ "${#running[@]}" -gt 0 ]; do wait_step; done

for i in "${!skipped_steps[@]}"; do
    echo "skipped: ${skipped_steps[$i]} (${skipped_reasons[$i]})"
done

echo "gate wall: $SECONDS s"
if [ "${#red_steps[@]}" -gt 0 ]; then
    echo "red steps: ${red_steps[*]}"
    exit 1
fi
if [ -n "$only" ]; then
    echo "partial run: nothing is pushed"
    exit 0
fi
if [ -z "$push_branch" ]; then
    echo "all steps passed; no --push, nothing is pushed"
    exit 0
fi
refused=()
for name in "${skipped_steps[@]}"; do
    case ",$allow_skip," in *",$name,"*) ;; *) refused+=("$name") ;; esac
done
if [ "${#refused[@]}" -gt 0 ]; then
    refused_list=$(IFS=,; echo "${refused[*]}")
    echo "merge-gate: refusing to push: ${refused[*]} skipped; pass --allow-skip $refused_list to push with a host gap you know" >&2
    exit 1
fi
cd "$repo" && git push origin "HEAD:$push_branch"
