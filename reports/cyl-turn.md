# cyl-turn

## panel-env

Lane panel-env, branch claude/panel-env, base eccf0b2d2 (sh-83).

- Cause: the cells of the launcher gates (launcher-click, launcher-mc,
  construct-keys-persona, settings-dark-paths) export
  `XDG_DATA_DIRS=$dir/none` so that the launcher lists only their test
  programs. tests/persona/session.sh passed that variable to the
  companions too. Under `dbus-run-session` waybar starts
  xdg-desktop-portal; with no data dir that holds the GSettings schemas,
  GLib aborts in the portal and in xdg-desktop-portal-gtk ("No GSettings
  schemas are installed", signal 5), waybar ends with 1: no bar, no door,
  no fuzzel. The gate shell has no such variable, so waybar lived there.
  Not the product: the core hands companions nothing; harness only.
- Precheck (red first, 8384eb3f8): the persona session waits until the bar
  holds its place in the work area and fails with "panel died: <tail of
  companions.log>" when panel.pid or waybar.pid is gone; companion stderr
  goes to $dir/companions.log. Red with the cell env on eccf0b2d2, the log
  shows the portal abort.
- Fix (fbf74522e): the companions on their own bus get
  `XDG_DATA_DIRS=/usr/local/share:/usr/share`. 528542c82: the panel wait
  and the socket wait share one `wait_for`, so the sleep ratchet stays
  776/926.
- Checks: precheck red without the fix, green with it (4 runs, cell env);
  tests/persona-selftest.sh ok. This box has fuzzel 1.9.2, so
  `gate-launcher-click.sh` is SKIP here (need_fuzzel 1.11): launcher-click
  3/3 alone was NOT run on this box; the panel precheck is the stand-in.
  Run launcher-click on a box with fuzzel 1.11.
- Full gate on 528542c82: all steps before `pull` PASS (red-first,
  identity, ratchets, pre-commit, gate-lib, selftests, ci-check, build,
  test, clippy, 2d-guard, package-*, acts-construct). `pull` FAIL twice
  (full gate runs 1 and 2), same line: "a pane dropped over the front face
  did not go back to xp: s1 construct HEADLESS-1 540 300"
  (/tmp/merge-gate.4GIw02/pull.log, /tmp/merge-gate.bk60jF/pull.log).
  `--only pull` alone: PASS (514 s). Outside scope (construct, no panel),
  not touched; looks load dependent on this 4 core box. Nothing pushed to
  the session branch; t184 NOT landed.
