#!/usr/bin/python3
import os, time, gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
out = open(os.environ["TYPED_OUT"], "a", buffering=1)
w = Gtk.Window(title="typed"); v = Gtk.TextView(); w.add(v); b = v.get_buffer()
b.connect("insert-text", lambda _b, _i, t, _n: print("got", time.monotonic(), t, file=out))
first = []
def drawn(*_):
    if not first: first.append(1); print("up", time.monotonic(), file=out)
v.connect_after("draw", drawn)
w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()
