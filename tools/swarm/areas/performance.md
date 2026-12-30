# Waste and waiting, all looks
Alone on the machine, release build. Absolute frame times mean nothing without a graphics card; counts and ratios do. For each look, at rest with six windows for five minutes: wakeups, processor
time, frames drawn, requests on the socket per program of chora (strace -c, perf, `render.stats`, `/proc`). At rest nothing should happen: name each thing that does. Then for each act of a person (key to
window focus, key to list, drag, switch of workspace, page, flight, theme change, open and close with 1, 10 and 50 windows): how many frames, transactions, bytes and
milliseconds of the core and of the look; what grows faster than the number of windows? Start of the session until the first window can be typed into, per
look, and what is waited for one after the other. Profile the three worst with perf and name the lines. Read `docs/` for the measuring tools that exist; `tests/live-check.py`.
