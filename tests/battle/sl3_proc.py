#!/usr/bin/env python3
"""sl3_proc.py PID...: one line per process of the RSS split and the open fds
by kind, for the settle marks of sim-long (sl-1, sl-2, sl-11..13).

A kind is the fd target with its number cut: socket:<unix path> (the path of
the listening socket that accepted it, from /proc/net/unix; `anon` for a
socketpair or a connected client end), pipe, anon_inode:<what> (eventfd,
timerfd, dmabuf, sync_file, ...), memfd:<name>, /dev/..., or file.
"""
import os
import re
import sys
from collections import Counter


def unix_paths():
    paths = {}
    try:
        with open("/proc/net/unix") as f:
            next(f)
            for line in f:
                parts = line.split()
                if len(parts) >= 7:
                    paths[parts[6]] = parts[7] if len(parts) > 7 else "anon"
    except OSError:
        pass
    return paths


def kind(target, paths):
    m = re.match(r"socket:\[(\d+)\]", target)
    if m:
        return "socket:" + os.path.basename(paths.get(m.group(1), "anon"))
    if target.startswith("pipe:"):
        return "pipe"
    if target.startswith("anon_inode:"):
        return "anon_inode:" + target[11:].strip("[]")
    if target.startswith("/memfd:"):
        return "memfd:" + re.sub(r" \(deleted\)$", "", target[7:]).replace(" ", "_")
    if target.startswith("/dev/shm/"):
        return "shm" + (":deleted" if target.endswith(" (deleted)") else "")
    if target.startswith("/dev/"):
        return target
    return "file"


def status(pid):
    out = {}
    with open(f"/proc/{pid}/status") as f:
        for line in f:
            k, _, v = line.partition(":")
            if k in ("Name", "VmRSS", "RssAnon", "RssFile", "RssShmem", "VmHWM", "Threads"):
                out[k] = v.split()[0]
    return out


def main():
    paths = unix_paths()
    for pid in sys.argv[1:]:
        try:
            st = status(pid)
            fds = Counter()
            for fd in os.listdir(f"/proc/{pid}/fd"):
                try:
                    fds[kind(os.readlink(f"/proc/{pid}/fd/{fd}"), paths)] += 1
                except OSError:
                    pass
        except OSError:
            continue
        rss = " ".join(f"{k}={st.get(k, '?')}" for k in ("VmRSS", "RssAnon", "RssFile", "RssShmem", "VmHWM", "Threads"))
        fd = " ".join(f"{k}={v}" for k, v in sorted(fds.items()))
        print(f"{st.get('Name', '?')} pid={pid} {rss} fds={sum(fds.values())} {fd}")


if __name__ == "__main__":
    main()
