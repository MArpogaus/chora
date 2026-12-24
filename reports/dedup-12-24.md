# Dedup and the borders of chora-xp: what survived (2026-12-24)

Four searchers, then one sceptic per list. Line counts are estimates of the sceptic. On the code of 2cd6f9ea4.

## xp-borders

Order: X-gimmick-1

Overlooked: Nothing bigger. Below the bar: "the bar at this point, else the first" is written six times (items.rs:45, panels.rs:187, 317, 488, press.rs:104, 128). One bar_near(point) helper saves about 13 lines and could ride along with X-gimmick-1. docs/xp-split.md is out of date: its file table lists files and line counts from 2026-11-09, and it gives launch feedback to X4 although the desk needs it in X3.

### X-gimmick-1 Dialog stack as one type instead of a Vec that stack and panel search (-40 lines, risk low)

Places: plugins/chora-xp/src/wm.rs:378, plugins/chora-xp/src/wm/pointer.rs:182, plugins/chora-xp/src/wm/panels.rs:443, plugins/chora-xp/src/wm/windows.rs:582, plugins/chora-xp/src/wm/effects.rs:196, plugins/chora-xp/src/wm/panels.rs:528

Keep `panels: Vec<Panel>`. Add a small enum of the dialogs that have a task button (Display, Clock, Help) with one table for task id, title and icon, plus `of(surface)` and `is(&Panel)`. Replace the nine functions with `has_dialog(kind)`, `dialog_active(kind)` and `focus_dialog(kind)`. Build panel_tasks as a loop in the order Display, Clock, Help. Add one helper for the tail (focus(None), FocusNode of the top dialog's group, sync_tasks), used by focus_dialog, open_help and open_date_dialog. In press_taskbar drop the three dialog arms: is_active is false for these ids, so the general arm reaches activate, which dispatches. raise_panel must take `impl Fn(&Panel) -> bool`. Keep on purpose: Display counts as active with Effects on top and raises Effects after itself; focus_help sends FocusNode only when Help is the top panel (the test presses its button with no Help open); open_display_dialog takes no keys; Alt+F4 in keys.rs asks only Help and Clock; the switcher lists only Help. Keep the three id constants, since tests name them.

Reason: The core holds. In wm/windows.rs, has_*, *_active and focus_* exist three times, panel_tasks has three equal branches, and the dispatch from task id to dialog lives in both activate and press_taskbar. The tail (focus(None), FocusNode of the top dialog, sync_tasks) is repeated in open_help and open_date_dialog too. The full Dialogs type with press, drag, wobble_target and so on only wraps Vec calls that exist once, so leave it out.

Dropped:
- X-desk-1 Give desk one owner type for wallpaper and icons: A new owner type with no line saved. The wallpaper node already has one truth (create, update, id and owns in wallpaper.rs); the Remove command that lives twice in output_removed and leave_output is 4 lines. This is preparation for X3, which docs/xp-split.md puts after 1.0.
- X-desk-2 Cut the geometry that desk and stack read from each other: Nothing is duplicated: strip, release and placement each exist once. HELPER_COLUMN is used only by tooltip.rs, but it belongs to the geometry block in desktop_icons.rs that explains the paperclip column beside PAPERCLIP and BIN_FROM_RIGHT. Moving it would split one truth. The rest is an open question for X3.
- X-desk-3 One entry point between window focus and the desktop keyboard: The rule already lives once, in desktop_keys(); the other places call it. Tests rw-2, rcf-9, HT-rx-1 and co-50 pin the exact FocusNode order. It would be a zero-line reshuffle at medium risk.
- X-desk-4 Put the wallpaper choice and preview below desk, panel and gimmick: Zero lines, and there is no second copy: control.rs, display.rs and choices.rs all call the same wallpaper.rs. Moving it to chora-draw now would give the library a module with one user, against the rule that shared code arrives with the step that needs it.
- X-desk-5 Program start with feedback gets its own type, since desk needs it before the panel: Following a start is already shared in chora_kit::launch (D104), and launch.rs keeps only the xp fuzzel part. A Starter type removes no code. The X3/X4 order gap in docs/xp-split.md is real, but it is a one-line note in the document, not a refactoring commit.
- X-desk-6 Split the shared context menu state and Act enum before the widget moves to chora-draw: By its own count it adds 10 lines. The Act enum has one user and one dispatcher, so there is no duplicate. Generics only pay when the widget moves to chora-draw in X3.
- X-desk-7 Divide the item menu between desk and start menu: open_item_menu shares the area lookup, the menu creation and show_context between both branches. Splitting it by block duplicates that part, so the -5 is not realistic. It also depends on X-desk-6, which is dropped.
- X-panel-1 Stack should read screen areas, not the panel's Bar: A Vec<Screen> filled from the bars makes two truths out of one: area and usable change with resize, configure and auto-hide and would need syncing. Only three of the 1280x770 fallbacks (panels.rs:136, panels.rs:329, pointer.rs:432) equal work_area(); the others look up another bar first. Replacing those three saves about 0 lines.
- X-panel-2 Task list and pager: stack hands the panel a list: No duplicate behind it: sync_tasks is the only builder of the task list. It is a restructuring for X4 with intents and a new type at medium risk and no lines saved. The one real repetition, the three dialog arms in press_taskbar, is covered by X-gimmick-1.
- X-gimmick-2 The cube writes stack fields and desk visibility directly: The setters rename field writes inside one struct and save nothing. In the crate no code sets desktop_icons::GROUP invisible, so the visible(GROUP, true) line looks redundant, but it is one line and not a commit of its own.

## xp-shared

Order: F2, F1, F6

Overlooked: The helper fn at(..) -> PropsUpdate (a translate transform, rest default) is written six times in chora-xp: cascade.rs:331, context.rs:1155, dialog.rs:1176, session.rs:397, startmenu.rs:1292, taskbar.rs:881. One shared constructor saves about 30 lines at low risk. Also, the fallback work area [0,0,1280,770] with Bar::usable stands at eight places in wm/ (choices, items, panels twice, pointer twice, windows twice); one Wm method would hold it.

### F1 One panel interface for the five dialogs (-70 lines, risk medium)

Places: plugins/chora-xp/src/wm.rs:506, plugins/chora-xp/src/wm.rs:527, plugins/chora-xp/src/wm/panels.rs:247, plugins/chora-xp/src/wm/panels.rs:447, plugins/chora-xp/src/wm/panels.rs:528, plugins/chora-xp/src/wm/windows.rs:545, plugins/chora-xp/src/wm/windows.rs:581, plugins/chora-xp/src/wm/windows.rs:596, plugins/chora-xp/src/wm/windows.rs:626, plugins/chora-xp/src/wm/windows.rs:652

Commit after F2. (1) Add a small Copy enum for the three dialogs with a task button (Display, Clock, Help). It has of(&Panel), with Effects counting as Display, and surface/title/icon in one table, plus from_surface. Then one has(kind), one active(kind), one focus(kind); panel_tasks loops in the fixed order Display, Clock, Help; activate and press_taskbar use from_surface; open_help and open_date_dialog end in the shared focus tail. (2) Merge release_panel and click_display into one match over the panel, keep each dialog's own Click enum, and let redraw_panel draw Effects too. Keep these differences: has(Display) stays false when only Effects is open; focus(Display) raises Display and then Effects; open_display_dialog takes no focus; only Help is in the switcher; only Help and Clock answer Super+q and Escape. No trait and no page(ctx).

Reason: The core is real: panel_tasks has three identical blocks. has/active/focus exists three times (windows.rs:545-690). The surface-to-focus dispatch is written in both windows.rs:161-168 and pointer.rs:164-166. The ends of open_help and open_date_dialog repeat the focus code. The common Outcome enum is not worth it: Display Apply (style, scale), Taskbar Apply, Effects Take, Clock List and Help Helper all do different things, so the union only moves the match arms.

### F2 Drop-down list: one anchor and one opener (-22 lines, risk low)

Places: plugins/chora-xp/src/display.rs:604, plugins/chora-xp/src/datetime.rs:320, plugins/chora-xp/src/wm/panels.rs:304, plugins/chora-xp/src/wm/panels.rs:483

Move list_at to dialog::Dialog and add Wm::open_list(panel, rect, entries). Both dialogs return one Click::List(rect, entries).

Reason: Confirmed. DisplayDialog::list_at and DateDialog::list_at are identical, and both use only dialog.client(). open_display_list and the Months arm do the same steps with the same fallback [0,0,1280,800] and Bar::area. No test calls list_at. Slightly under 25 lines, but it is one rule living twice, and later dialogs with lists need it. Use one Wm::open_list(point, width, entries), or one that takes the panel index and rect; the variant names of the two Click enums need not merge.

### F6 One dialog footer: OK, Cancel, Apply (-10 lines, risk low)

Places: plugins/chora-xp/src/display.rs:231, plugins/chora-xp/src/taskbar_dialog.rs:70, plugins/chora-xp/src/datetime.rs:191, plugins/chora-xp/src/display.rs:868

In dialog.rs add footer(height, apply_enabled) -> [Control; 3] and use it in the three tabbed dialogs; Date passes false. In the same commit draw the time zone field with layers_of(combo([370, 21], &line, true), [13, 40]) and move WHITE and BLUE to dialog.rs. Leave Effects as it is (h-34, margin 11, two buttons) and leave both spin boxes. Control order and names must stay, since Content::show and tests/gate-xp-fields.sh use them.

Reason: True: Display, Taskbar and Date write the same three buttons at x 156/237/318 and y h-31 (285 = 316-31), all 398 wide. The footer alone saves almost nothing net. It counts only as a rule that lives three times and that the coming settings dialogs would copy again. The same three pages also open with the same two lines: face(SIZE).svg(tab_page(PAGE)) and tabs(theme, [PAGE[0], PAGE[1]], &TABS, tab). Low priority.

Dropped:
- F3 Use dialog::combo and add a spin box instead of hand-drawn fields: Not worth its own commit. Only the time zone field is truly equal to combo([370,21], line, true); that saves about 7 lines. The two spin boxes differ in arrow rect (17 wide at y 0, height h; 16 wide at y 1, height h-2), text inset (2 and 18) and veil, so spin(size, arrows, text, inset, enabled) has as many parameters as the code it replaces. month_box differs from combo by its selection. BLUE and WHITE save 2 lines. The time zone part is moved into F6.
- F4 One scroll bar control for the list and the help table: The proposed ScrollBar{height, view, total, top} with click -> new top does not fit. The display list needs its thumb in pixels (view 112 is not a multiple of ROW 17, so counting rows would change the thumb), but scrolls and clamps in rows. Help counts rows with variable heights and clamps with its own max_top. The struct would also need a page and a step. The shared rules (thumb, bar_click, scroll_bar) are already in dialog.rs. What remains is the grip computed twice inside each file, about 5 lines each, and the new type costs that much. A private grip() per file is an inline tidy, not a commit.
- F5 Volume popup and Control Panel Sound submenu build the same rows twice: About 10 lines per side. Order, separators, slider and row types (Entry and Node) differ on purpose. The words and the reason already come from one place (Reading::words and why). A model enum plus two mappings is no shorter than today. The owner put the tray popup with sliders next, which will change these rows anyway, so a shared model now would be a guess.
- F7 Session dialog keeps its own button state machine: The state machines look alike but differ. Session consumes a press on a disabled button, shows no control on Content's body node, and names nodes xp-session-button-N. Those ids are used by demo/tour/chapters/xp.py, demo/tour/intended.toml, tests/doors/xp.sh, tests/gate-xp-readable.sh, tests/test_acts.py and tests/acts/known-red.toml. Content would rename them, add a group and set input and meta differently. Three prepared pictures per button and a new Kind cost most of the roughly 50 saved lines. Medium risk for perhaps -15.
- F8 Dialog frame, title and close button reuse decoration.rs: dialog.rs already reuses decoration::area, button_rect, TITLE_SHADOW and theme.frame. What is left is about 5 lines per item. The title text rects differ (dialog [2,0,ow,TITLE], window width-left, with icon and inactive color), so sharing needs more parameters or can change where a long title is cut. docs/xp-split.md sends decoration.rs to chora-stack while the dialogs stay in the gimmick, so tighter coupling works against the split.
- F9 One point-in-rectangle helper: An idiom of one or two lines, not a rule that can drift. The sites mix f64 and i32 points, rects at the origin, tuples and an index loop, and several need conversions. Each replacement saves zero or one line, and the helper with docs and import takes them back; -18 is not realistic. A new public function in chora-draw for this is not worth a commit.

## looks

Order: F1, F2, F4, F7, F5

Overlooked: RpcError::new(RpcError::REJECTED, e.to_string()) is written about 40 times across mc, xp, tiling, construct, notify, effects, the assistant and voice, with several private `rejected` functions and closures. One RpcError::rejected(impl Display) in chora-scene plus a copies.toml row would shorten most sites and remove more than any finding here. Smaller: mc, construct and tiling each match `assistant.ready` from `assistant` and emit look_theme_event through the same call; one kit helper for both would do.

### F1 Dark mode of the system: each look must remember follow_system, and the change handler exists twice word for word (-14 lines, risk medium)

Places: crates/chora-kit/src/settings.rs:166, crates/chora-kit/src/settings.rs:275, crates/chora-kit/src/settings.rs:300, plugins/chora-mc/src/main.rs:497, plugins/chora-mc/src/main.rs:887, plugins/chora-mc/src/methods.rs:419, plugins/chora-construct/src/main.rs:964, plugins/chora-construct/src/plugin.rs:216, plugins/chora-construct/src/plugin.rs:232, plugins/chora-tiling/src/main.rs:597, plugins/chora-tiling/src/main.rs:935, plugins/chora-tiling/src/overlay.rs:83

In kit File::follow_system, check dark_mut() first and return before reading the system file; this stops the recursion for System. Then have load, set, reload and undo fill dark through it. Add one kit function beside reload_settings, runtime::system_changed(plugin, file changed) or an equivalent, that does follow_system, settings_changed and the warning. mc and construct keep their one-line event arm and call it, and delete their own system_changed. Remove the follow_system calls at start and in settings_changed/reconfigure of mc, construct and tiling (also apply_theme and adopt_system). Tiling keeps its own system_changed(now), and the assistant stays untouched. follow_system stays pub. The two mc and two construct tests that change settings.yaml call follow_system before settings_changed.

Reason: The duplicate is real: Mc::system_changed and Construct::system_changed are the same apart from the logger, and dark is serde(skip), so each look must remember follow_system in several places. The proposed fix has three faults. (1) File::load calling follow_system as written recurses without end: follow_system calls system::load_beside, which calls File::<System>::load, before it checks dark_mut. (2) A default hook in the runtime would swallow or double-handle setting.changed for tiling (its own handler needs the 'changed' answer and `now`) and for the assistant (it reads the event in look_event). It would also need follow_system on the dyn Store. (3) Two mc tests and two construct tests write settings.yaml and then call settings_changed directly, so they rely on the call inside it. -30 is too optimistic once the new kit code and docs are counted.

### F2 tiling has its own copy of the XDG_DATA_DIRS rule for launcher entries (-15 lines, risk low)

Places: plugins/chora-tiling/src/theme.rs:618, plugins/chora-tiling/src/main.rs:380, crates/chora-kit/src/shared.rs:108, crates/chora-kit/src/launcher.rs:436

Make one pub fn shared::data_dirs(folders, current) with tiling's rule (every folder with applications/, dedup). shared::launcher must still pass only the first shared folder (entries_in), otherwise the installed and the checkout folder would both be listed. tiling passes config_dirs() as today. Move only the data_dirs assertions of the tiling test to kit; the assertions about the .desktop files stay in tiling. Leave launcher::entry_dirs alone: it returns a path list for the kit's own list, not the variable.

Reason: Both functions build the same value with the same specification default. The only difference is which folders are put in front, and that can stay with the caller. The tiling branch (main.rs:380) is live for `--launch fuzzel` with arguments. The fix fits the layers, since tiling already uses chora_kit::shared::dirs.

### F4 Four identical shell-quote functions (-12 lines, risk low)

Places: crates/chora-kit/src/shared.rs:70, crates/chora-kit/src/launch.rs:827, plugins/chora-xp/src/launch.rs:30, plugins/chora-xp/src/desktop_icons.rs:974

Make shared::quote pub in kit and delete the other three. Add a copies.toml row at max 0 that allows crates/chora-kit/src/shared.rs. A commit of its own, since F3 is dropped. The existing quote test in shared.rs covers it.

Reason: Four private functions have the same body (kit shared.rs:70, kit launch.rs:827, xp launch.rs:30, xp desktop_icons.rs:974); r"'\''" and "'\\''" are the same string. This is one escaping rule for shell words, and a grep finds no fifth copy. Small, but it is a safety rule and carries no risk.

### F5 The construct key list writes the give keys and the look names by hand (-2 lines, risk low)

Places: plugins/chora-construct/src/config.rs:429, crates/chora-kit/src/give.rs:146

Build give_keys from chora_kit::give::KEYS (key, Action::System(System::Give(manager_name(to)))) and derive `gives` for the later group from the same table. Too small alone; put it in one commit with F7.

Reason: construct config.rs:429-434 writes the names and builds `Super+Alt+{i+1}` by hand, while the runtime grabs the keys from give::KEYS and construct's own hints.rs:242 already reads that table. A changed key would leave the help wrong. Hardly any lines, but it is a true second truth. The order and the values are the same today, so nothing visible changes.

### F7 The chat program 'chora-chat' and its start are spelled three times (-8 lines, risk low)

Places: crates/chora-kit/src/launcher.rs:83, plugins/chora-construct/src/keys.rs:80, plugins/chora-xp/src/control.rs:263, plugins/chora-xp/src/startmenu.rs:911, plugins/chora-tiling/src/main.rs:793

Give Host::chat the default body start(self, Some(HELPER_PROGRAM.to_owned()), HELPER_PROGRAM) with `where Self: Sized`, and correct the trait doc that says hooks with a body do nothing. Delete the overrides of construct and tiling. Replace xp control::CHAT with HELPER_PROGRAM, and use it in kit launch::DETACHED too. Leave the icon name `chora-chat` in startmenu.rs and the literals in tests. One commit with F5.

Reason: construct's chat() repeats perform::start (token, launch::start, NotStarted) line for line, and `chora-chat` is spelled again beside launcher::HELPER_PROGRAM. tiling's stub is unreachable, because acts_in_tiling excludes Chat and the settings drop such bindings. The gain is smaller than stated: xp keeps its override, because start_program adds the theme and the tracking, and mc keeps chat_with.

Dropped:
- F3 The themed-fuzzel rule lives in mc and in xp and has drifted: Not the same rule. mc turns exactly `fuzzel` into `chora-mc --launch fuzzel --config FILE` and handles power.sh. xp wraps with its exe, --run-box, the file and the terminal, respects --config/-c and checks that the file exists. A shared function needs the look's command as a parameter and leaves the power.sh case, the file check and both wrappers in place, so almost nothing is saved. The finding itself says that mc's boxes with arguments would change their look, which breaks the rule of no visible change. Both behaviours are fixed by tests.
- F6 xp starts the shared scripts two ways: keys through kit perform, menu and dialog through its own run_shared: No code goes away. run_shared, run_session and session::run stay for Log Off, Turn Off, Restart, Stand By and the person's own commands (D63), and a test calls run_shared directly. session::run is a thread on purpose, since polkit may ask and the loop must go on, and it logs a non-zero exit status. perform's start waits for `choractl run` and starts the script as an app unit. Routing only Lock through perform trades one line for another and makes the dialog's buttons differ from each other. It changes behaviour rather than removing a duplicate.

## tests-tools

Order: T1, T3, T4, T5, T2, T10, T7, T6, T8

Overlooked: Two of similar size. (1) The selftests: an identical 8-line check() in 7 files (land, shard, known-red, merge-gate, merge-gate-tier, trunk, trunk-watch) and an identical 4-line counting fail() in 9 others; a tests/selftest-lib.sh saves roughly 50 lines. (2) gate-xp-notepad-fallback.sh and gate-xp-notepad-gui-only.sh share most of their first 80 lines (fake PATH, click_notepad, wait_notice, notice, start); one common part saves roughly 45.

### T1 One persona-session helper (start, stop, admin, env_of, launcher_up) in tests/ (-55 lines, risk medium)

Places: tests/gate-launcher-click.sh:47, tests/gate-launcher-mc.sh:30, tests/gate-looks-move.sh:36, tests/gate-mc-remote.sh:71, tests/gate-construct-keys-persona.sh:30, tests/gate-settings-dark-paths.sh:183, tests/gate-tiling-one-bar.sh:180, tests/persona-selftest.sh:24

New tests/persona-lib.sh, sourced after gate-lib.sh. Do not put it in gate-lib.sh, or name it gate-lib*: cells-for.sh then picks every cell. It holds env_of, act, admin, launcher_up, persona_start LOOK [SIZE] (callers export extras in a subshell or a prefix) and stop_session with its trap. keys-persona keeps its failing act and its probe kill, settings-dark-paths keeps its own admin and cleanup, and one-bar stays as it is (it has no trap of this kind).

Reason: stop_session() is byte-identical in 5 files (8 lines each) and near-identical in keys-persona; admin() and launcher_up() are the same rule in two spellings; the subshell start and the PERSONA_ENV wait repeat in 6 to 7. Nothing depends on the differences, except: act() in keys-persona fails by itself and silences its output; admin() in settings-dark-paths adds XDG_CONFIG_HOME; that gate ends through pids and gate_cleanup, not --stop; looks-move waits 240 rounds and sets PERSONA_CHECK. Those stay with the callers.

### T2 One PNG loader for the checks instead of 30 importlib preambles (-55 lines, risk low)

Places: tests/gate-tiling-programs.sh:41, tests/gate-tiling-keys.sh:111, tests/gate-tiling-spacing.sh:40, tests/gate-tiling-look-r2.sh:57, tests/gate-tiling-power.sh:54, tests/gate-xp-run.sh:68, tests/png-ink.py:18, tests/acts/harness.py:56

tests/pnglib.py holds rows() and load(path) -> (rows, px), and png-pixel.py imports it and names tests/pnglib.py in its docstring (gate-lib.sh names png-pixel.py, so cells-for reaches it). The heredocs keep -I and pass "$repo/tests/pnglib.py" as the first argument, then sys.path.insert(0, its directory) and from pnglib import load. The .py tools use sys.path.insert(0, str(Path(__file__).resolve().parent)) with noqa E402, as tools/size-ratchet does. Include gate-0.8-9 and gate-0.8-10 (name pngpixel). Leave heredocs alone whose px differs.

Reason: Real: 17 heredocs carry the 3-line importlib load, and nearly all then repeat the same rows and px lines; about 15 .py tools carry the load too. The fix has two traps. python3 -I also drops the directory of the script, so the .py tools cannot 'import it directly'. cells-for.sh follows only names that end in .py or .sh, so 'from pnglib import load' alone would not pick the cells after a change of pnglib.

### T3 Drop the 4 identical pid_of() /proc walkers; gate-lib session_pids already does it (-52 lines, risk low)

Places: tests/gate-construct-cube.sh:177, tests/gate-construct-drop.sh:55, tests/gate-construct-handover.sh:93, tests/gate-construct-wm-pane.sh:48, tests/gate-lib.sh:298

pid_of() { session_pids -x "$1" | head -n 1; } in the tests/construct-lib.sh of T4, not in gate-lib.sh, so that a change does not pick every cell. end_cube_xp, identical in cube, drop and handover, moves with it.

Reason: The four 13-line walkers are the same (only the heredoc tag differs in wm-pane) and all four are used (drop uses it in end_cube_xp). session_pids does the same by XDG_RUNTIME_DIR, which session_start exports beside CHORA_SOCKET. pgrep lists ascending pids, so head -n 1 gives the same process. The names used (chora-xp, chora-tiling, fuzzel, chora-construct) fit the 15 characters of comm.

### T4 One probe-window lister for the construct gates (-35 lines, risk medium)

Places: tests/gate-construct-cube.sh:166, tests/gate-construct-drop.sh:44, tests/gate-construct-i3.sh:76, tests/gate-construct-pull.sh:86, tests/gate-virtual-winit.sh:58, tests/gate-one-cube.sh:60

tests/construct-lib.sh (new, sourced after gate-lib.sh) gets probe_windows with 'id owner out x y w h'. drop and i3 use it as probe; cube, pull and virtual-winit define probe() { probe_windows | cut -d' ' -f1-5; }. gate-one-cube stays. One commit with T3 and T5.

Reason: Five probe() are one parser in two widths. The width matters: gate-construct-pull does 'read -r surface _ _ x y' and gate-construct-cube 'read -r surface _ out x y', so w h would end up in y. windows() in gate-one-cube is not the same: it prints the sorted first output, without a place, and sorts the lines. Leave it.

### T5 Construct state readers (virtuals, quiet, mode, core_focus, focused, help_shown, call) into tests/construct-lib.sh (-20 lines, risk low)

Places: tests/gate-construct-close.sh:25, tests/gate-construct-focus.sh:21, tests/gate-construct-i3.sh:91, tests/gate-construct-k1.sh:56, tests/gate-construct-windows.sh:80, tests/gate-construct-handover.sh:79, tests/gate-construct-layout.sh:222, tests/gate-construct-walk.sh:30

Fold into the commit of T3 and T4: virtuals, quiet, mode, focused, core_focus (newline form), help_shown (the 1.0 form), box, center, prop and plain move to construct-lib.sh for the gates that source it. The comma form of core_focus in cube, box in 3d and cylinder, and help_shown in layout and walk stay local. No gate sources the lib only for call().

Reason: The helpers are one-liners, so a lib of its own gains little: the 17 call() lines would each become a source line, and focused differs in wm-pane (it adds id:). Not worth a commit alone. It pays only in the gates that already source the lib of T3 and T4. The two help_shown predicates (settled at 1.0, or visible above 0.9) are different checks and must stay two.

### T6 Shared preamble of the two demo scene scripts (-35 lines, risk low)

Places: demo/scene-cube.sh:33, demo/scene-cube.sh:48, demo/scene-cube.sh:83, demo/scene-construct.sh:26, demo/scene-construct.sh:41, demo/scene-construct.sh:101

demo/scene-lib.sh with scene_prepare and scene_start; the caller exports CHORA_TEST_FLAGS. Name the lib by its file name in both scripts. The managers block stays in scene-cube.sh, because tests/test_playbook.py reads the text of that file. Run gate-demo and playbook.

Reason: diff shows that the tool and Pillow checks, the config folder, cleanup and traps, the dark setting, the session start with its wait and its failure path are the same, about 48 lines in each. The differences are the YAML, one mkdir path, CHORA_TEST_FLAGS and that construct exports only CHORA_SOCKET; exporting the other two is harmless. The saving is smaller than stated because the lib holds the 48 lines once.

### T7 mc node readers (texts, has_text, text_rect, rect_of, bars, current, move_to) into tests/mc-lib.sh (-35 lines, risk low)

Places: tests/gate-mc-column.sh:40, tests/gate-mc-sofa.sh:130, tests/gate-mc-paths.sh:101, tests/gate-mc-paths.sh:105, tests/mc-capture.sh:51, tests/doors/mc.sh:53, tests/gate-mc-morning.sh:36

tests/mc-lib.sh over ctl only: shown, texts, has_text (whole line), text_rect, rect_of, bars, current, move_to. Used by column, paths, sofa, mc-capture, morning (keeps its own has_text), screencast and doors/mc.sh (with click_text, identical in both). hit_rect of paths becomes rect_of "$1-hit". mc-remote stays as it is; no client variable.

Reason: text_rect is identical in column, paths, sofa and mc-capture; rect_of in column, paths and sofa; texts and shown in six files (gate-screencast too); move_to in four; current in four; bars in two. But has_text is a whole-line match in column, paths and sofa and a substring in morning, and rect_of in mc-remote also wants visible, prints another format and goes through admin.

### T8 One key and one click helper in gate-lib instead of per-gate inject JSON (-20 lines, risk low)

Places: tests/gate-lib.sh:262, tests/gate-tiling-keys.sh:23, tests/gate-tiling-chip.sh:23, tests/gate-tiling-look-r2.sh:50, tests/gate-tiling-power.sh:48, tests/gate-tiling-print-notice.sh:45, tests/gate-tiling-swallow.sh:23, tests/gate-tiling-system.sh:29, tests/gate-xp-notepad.sh:60

The eight gates use key; click_xy X Y goes into gate-lib.sh and replaces those six clicks. doors/lib.sh and click_at in xp-helper keep their non-failing form, handover-shared and tiling-doors theirs with a pause. gate-copies.py matches the body under any function name and gets click_xy, else the copies return.

Reason: Eight copies of key() under other names (keys, chord) escaped the refactor 5eeec377b, because tests/gate-copies.py looks for a copy by its name. So a rule that exists already leaks. The positional click with a fail is there six more times (look-r2, power, print-notice and the three xp-notepad gates).

### T10 Identical door cells move to tests/doors/lib.sh (-30 lines, risk low)

Places: tests/doors/mc.sh:215, tests/doors/tiling.sh:202, tests/doors/mc.sh:173, tests/doors/tiling.sh:127, tests/doors/xp.sh:48, tests/doors/tiling.sh:68, tests/doors/construct.sh:51, tests/doors/construct.sh:94

doors/lib.sh gets check_launcher_key, check_power_key, check_lock_key and check_screenshot_key (the names construct uses already), plus shots() and the hud-chat form of chat_open(), which mc overrides. Each look still declares its own cell_*, as a one-line call where the body is the same (mc and tiling: power, launcher; tiling: lock, screenshot). The cells of xp with settle stay.

Reason: The bodies are the same, also with check_power_key and check_launcher_key of construct, so the row list of the power menu lives three times. But default cell_* functions in the lib defeat the design of the gate: doors_run reports a cell without a function as missing, and a default would hide that. volume_key of construct also tests lower and mute, so it stays.

Dropped:
- T9 gate-lib itself has two chora-notify starters and two notice readers: Not a plain copy: notify_start passes the assets and removes the session bus, start_notify starts as the unit does, and gate-tiling-print-notice runs it on a bus of its own on purpose (316191783). notices gives summaries that callers compare as whole lines, shown_notices adds the body that others grep for. A merged starter needs flags for all of this and saves about 12 lines at medium risk.
- T11 Node-rect one-liners of the xp gates into gate-lib: One-line helpers, each used within its own gate: six rect(), two centre(), two click_node(). With the shared versions the net is about 8 to 10 lines. The guarded and unguarded forms both print nothing for a missing node, so there is no rule that drifts. box() of the construct gates goes with T5.
- T12 One Super-drag event builder for the handover gates: The drags differ in the start (a node point, a position with or without an output) and in the waypoints, and these are the thing under test. A builder with JSON arguments replaces 7 readable lines by 3 or 4 plus a helper of about 9, so the real net is near 10 lines, below the bar, and the event lists get harder to read. owner_of is one line in three gates.
