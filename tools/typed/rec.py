#!/usr/bin/python3
import os, sys, termios, time, tty
out = open(os.environ["TYPED_OUT"], "a", buffering=1)
tty.setraw(0)
print("up", time.monotonic(), file=out)
while True:
    b = os.read(0, 64)
    if not b: break
    print("got", time.monotonic(), b.decode("latin1").encode("unicode_escape").decode(), file=out)
