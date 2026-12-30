# Awkward and hostile clients, and the tools of other compositors
WLCS if it can be built against chora or run beside it (`wlcs` needs an integration library; judge the effort first), else small clients of your own (Python with a
wire protocol of yours, or C with libwayland) below `$REPO/target/`: configure and ack in every wrong order, null buffers, popups without a grab, off
screen and nested ten deep, popup grabs across a click elsewhere, huge and negative sizes and regions, subsurface trees that change parents, a client
that stops reading its socket, one that dies while it is dragged, resized, locked, full screen or the source of a clipboard or a drag, ten thousand
requests, file descriptor exhaustion. Every global that `wayland-info` lists: does it do what its protocol says? Tools: grim, slurp, wl-copy and wl-paste,
wf-recorder, swaylock, swayidle, kanshi, wlr-randr, wtype, fuzzel, wofi, mako, waybar, cliphist, wev. A client must never crash or hang the core,
nor read what belongs to another.
