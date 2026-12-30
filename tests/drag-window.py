#!/usr/bin/python3 -I
"""A GTK window that gives a file away, or one that takes files.

Usage: drag-window.py give FILE      the whole window drags FILE
       drag-window.py take FOLDER    a file dropped on it is copied to FOLDER
"""

import shutil
import sys
from pathlib import Path

import gi

gi.require_version("Gdk", "3.0")
gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GLib, Gtk  # noqa: E402


def main():
    mode, path = sys.argv[1], Path(sys.argv[2])
    GLib.set_prgname(f"drag-{mode}")
    window = Gtk.Window(title=f"drag-{mode}")
    window.set_default_size(300, 200)
    box = Gtk.EventBox()
    window.add(box)
    if mode == "give":
        box.drag_source_set(Gdk.ModifierType.BUTTON1_MASK, [], Gdk.DragAction.COPY)
        box.drag_source_add_uri_targets()
        box.connect("drag-data-get", lambda _w, _c, data, *_: data.set_uris([path.as_uri()]))
    else:

        def dropped(_widget, _context, _x, _y, data, *_):
            for uri in data.get_uris():
                shutil.copy(GLib.filename_from_uri(uri)[0], path)

        box.drag_dest_set(Gtk.DestDefaults.ALL, [], Gdk.DragAction.COPY)
        box.drag_dest_add_uri_targets()
        box.connect("drag-data-received", dropped)
    window.connect("destroy", Gtk.main_quit)
    window.show_all()
    Gtk.main()


main()
