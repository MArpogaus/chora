# A row "Text size" in the shared settings (owner's word, 12-30: "yes, one row")
No findings file. Three or four steps (find sensible ones; today's size is the default and stays pixel for pixel), in all four looks: bars, menus, lists, key list, notices, dialogs, chat, and the terminal that the looks start (foot). Read
`/home/user/log/design/shared-settings.md`, `crates/chora-kit/src/shared.rs`, `settings.rs`, `terminal.rs`, the settings cards of the looks and how each look measures its text today. GTK and Qt programs follow through the settings
portal or GSettings (`text-scaling-factor`) if that exists in the session already; no new dependency. XP: the row fits into its Control Panel where Windows had "Font size" (Display Properties, Appearance), which is disabled there today; its default pixels do not change.
Send the main session a design of one page BEFORE you build: where the value lives, which code multiplies by it (one place, not each string), what cannot follow. Then build look by look, one commit each, with captures at each step that you look at yourself:
nothing cut, nothing overlapping, at 1920x1200 and 1366x768. Other sessions repair the same looks: keep hunks small.
