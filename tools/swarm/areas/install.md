# From nothing to a working session
Follow the documents for installing literally, on a fresh Fedora 44 container with systemd (see `tests/gate-0.9-session-units.sh`, `tests/gate-package-starts.sh`, `dist/build-rpm.sh`) and as far
as possible on Arch (`dist/build-arch.sh`): package from source, install as root, log in as an ordinary user (not root), first start of each look with an empty home, second
login, both logins at once, log out and in, switch the look, upgrade over the older package, remove. Units, their order, their logs, what stays alive after log out; portals (file
chooser, screenshot, screen cast, settings), polkit agent, keyring, lock and idle, sound and brightness keys, XDG folders, a home with spaces and umlauts,
German locale, a home from another desktop with its own configs of waybar, foot, fuzzel. Wrong or missing words in the instructions count as findings:
the owner will follow them on 3 January. Read `reports/handover-01-03.md` as the owner and try its steps where they work without the laptop.
