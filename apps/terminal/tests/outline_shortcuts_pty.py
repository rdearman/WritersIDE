#!/usr/bin/env python3
"""Exercise Outline shortcuts in a non-primary pane through the real event loop."""

import fcntl
import os
import pathlib
import pty
import select
import signal
import struct
import sys
import time

from pty_smoke import terminal_snapshot


binary, project, home = sys.argv[1:]
config = pathlib.Path(home) / "config" / "writers-ide"
config.mkdir(parents=True, exist_ok=True)
(config / "tutorial-state.json").write_text(
    '{"version":1,"welcome_seen":true,"tutorial_dismissed":true,'
    '"tutorial_completed":false,"active_tutorial":null}'
)
env = os.environ.copy()
env.update(TERM="xterm-256color", HOME=home, XDG_CONFIG_HOME=str(config.parent),
           XDG_DATA_HOME=str(pathlib.Path(home) / "data"), TMPDIR=home)
pid, master = pty.fork()
if pid == 0:
    os.execvpe(binary, [binary, project], env)

fcntl.ioctl(master, 0x5414, struct.pack("HHHH", 35, 140, 0, 0))
output = bytearray()
query_offset = 0


def read_for(seconds):
    global query_offset
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        ready, _, _ = select.select([master], [], [], max(0, deadline - time.monotonic()))
        if not ready:
            break
        try:
            data = os.read(master, 65536)
        except OSError:
            break
        if not data:
            break
        output.extend(data)
        while True:
            query = output.find(b"\x1b[6n", query_offset)
            if query < 0:
                break
            query_offset = query + 4
            os.write(master, b"\x1b[1;1R")


def screen():
    return terminal_snapshot(output, 35, 140)


def wait(*fragments, timeout=8):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        rows = screen()
        if all(any(fragment in row for row in rows) for fragment in fragments):
            return rows
        read_for(0.1)
    raise AssertionError(f"missing {fragments!r}; screen: {screen()!r}; tail: {bytes(output[-1200:])!r}")


def send(data):
    os.write(master, data)
    read_for(0.35)


def selected(title):
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        rows = screen()
        if any("▸" in row and title in row for row in rows):
            return
        read_for(0.1)
    raise AssertionError(f"{title} was not selected: {screen()!r}")


try:
    wait("File", timeout=15)
    send(b"\x1b")  # dismiss any welcome panel
    send(b"\x1bOS")  # F4: manuscript editor
    send(b"\x1c")
    send(b"v")       # split, leaving manuscript in pane 1
    wait("Pane 2")
    send(b"\x1c")
    send(b"2")
    wait("Pane 2 · focused")
    for attempt in range(3):
        send(b"\x1bOQ")  # F2: Outline in pane 2
        try:
            wait("Pane 2 · Outline · focused", timeout=5)
            break
        except AssertionError:
            if attempt == 2:
                raise
    for _ in range(5):
        if any("▸" in row and "Original" in row and "Chapter" not in row for row in screen()):
            break
        send(b"\x1b[B")
    selected("Original")
    send(b"\x1b[2~")
    wait("New scene")
    send(b"Inserted Scene")
    wait("Inserted Scene", timeout=30)
    send(b"\r")
    selected("Inserted Scene")
    send(b"\x1b[2;2~")
    wait("New chapter")
    send(b"Inserted Chapter")
    wait("Inserted Chapter", timeout=30)
    send(b"\r")
    selected("Inserted Chapter")
    send(b"\x1b[2;2~")
    wait("New chapter")
    send(b"Following Chapter")
    wait("Following Chapter", timeout=30)
    send(b"\r")
    selected("Following Chapter")
    send(b"\x1b[2;6~")
    wait("New section")
    send(b"Inserted Section")
    wait("Inserted Section", timeout=30)
    send(b"\r")
    selected("Inserted Section")
    send(b"\x11")
    deadline = time.monotonic() + 20
    save_requested = False
    while time.monotonic() < deadline:
        read_for(0.1)
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            if not os.WIFEXITED(status) or os.WEXITSTATUS(status):
                raise AssertionError(f"terminal exited with status {status}")
            pid = 0
            break
        if not save_requested and any("Save and Quit" in row for row in screen()):
            send(b"s")
            save_requested = True
    if pid:
        raise AssertionError(f"terminal did not exit: {screen()!r}")
finally:
    if pid:
        os.kill(pid, signal.SIGTERM)
        os.waitpid(pid, 0)
    os.close(master)
