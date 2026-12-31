#!/usr/bin/python3 -I
"""A GTK window that comes to the front as a browser does for a link.

Usage: link-window.py < TOKENS     each line is an activation token, with
which the window asks for the person; an empty line asks without one.
"""

import ctypes
import sys

import gi

gi.require_version("Gdk", "3.0")
gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GLib, Gtk  # noqa: E402


def main():
    gdk = ctypes.CDLL("libgdk-3.so.0")
    GLib.set_prgname("link-window")
    window = Gtk.Window(title="link-window")
    window.set_default_size(400, 300)
    window.connect("destroy", Gtk.main_quit)
    window.show_all()

    def line(source, _condition):
        token = source.readline().strip()
        if token:
            display = ctypes.c_void_p(hash(Gdk.Display.get_default()))
            gdk.gdk_wayland_display_set_startup_notification_id(display, token.encode())
        window.present()
        return True

    GLib.io_add_watch(sys.stdin, GLib.PRIORITY_DEFAULT, GLib.IO_IN, line)
    Gtk.main()


main()
