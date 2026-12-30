#!/usr/bin/env python3
"""Insert a managed illustration through the production terminal UI."""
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

binary, project, home, config = sys.argv[1:]
home, config = pathlib.Path(home), pathlib.Path(config)
config_dir = config / "writers-ide"
config_dir.mkdir(parents=True, exist_ok=True)
(config_dir / "tutorial-state.json").write_text(
    '{"version":1,"welcome_seen":true,"tutorial_dismissed":true,'
    '"tutorial_completed":false,"active_tutorial":null}'
)
environment = os.environ.copy()
environment.update(
    TERM="xterm-256color",
    HOME=str(home),
    XDG_CONFIG_HOME=str(config),
    XDG_DATA_HOME=str(config / "data"),
    TMPDIR=str(config / "tmp"),
)
pathlib.Path(environment["TMPDIR"]).mkdir(parents=True, exist_ok=True)
pid, master = pty.fork()
if pid == 0:
    os.execvpe(binary, [binary, project], environment)
fcntl.ioctl(master, 0x5414, struct.pack("HHHH", 30, 100, 0, 0))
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
            chunk = os.read(master, 65536)
        except OSError:
            break
        if not chunk:
            break
        output.extend(chunk)
        while True:
            pos = output.find(b"\x1b[6n", query_offset)
            if pos < 0:
                break
            query_offset = pos + 4
            os.write(master, b"\x1b[1;1R")


def rows():
    return terminal_snapshot(output, 30, 100)


def wait(fragment, timeout=8):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if any(fragment in row for row in rows()):
            return
        read_for(0.1)
    raise AssertionError(f"missing {fragment!r}; screen={rows()!r}; tail={bytes(output[-1200:])!r}")


def wait_absent(fragment, timeout=5):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if not any(fragment in row for row in rows()):
            return
        read_for(0.1)
    raise AssertionError(f"still showing {fragment!r}; screen={rows()!r}; tail={bytes(output[-1200:])!r}")


def wait_region_border(title, expected, timeout=8):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        for row in rows():
            position = row.find(title)
            if position >= 2 and row[position - 2] == expected:
                return
        read_for(0.1)
    raise AssertionError(
        f"{title!r} did not show border {expected!r}; screen={rows()!r}; "
        f"tail={bytes(output[-1200:])!r}"
    )


def send(data, pause=0.2):
    os.write(master, data)
    read_for(pause)


try:
    finished = False
    read_for(0.5)
    send(b"\x10")  # Ctrl+P
    wait("Command Palette")
    send(b"Insert Picture")
    send(b"\r")
    wait("Insert Picture")
    # Navigate to a non-default folder and cancel. The shared chooser must
    # keep this location for the next invocation, not reset to HOME.
    send(b"\x1b[13~")  # F3: path entry
    wait("Enter an absolute path")
    send(b"\x15" + str(home / "pictures").encode("utf-8") + b"\r")
    wait("pictures")
    send(b"\x1b")
    wait_absent("Insert Picture")
    send(b"\x10")  # Ctrl+P
    wait("Command Palette")
    send(b"Insert Picture")
    send(b"\r")
    wait("Insert Picture")
    wait("pictures")  # retained across cancel and command re-entry
    send(b"\t")  # folder contents
    wait_region_border("Folder contents", "╔")
    send(b"\x1b[Z")  # Shift+Tab returns focus to the directory tree.
    wait_region_border("Directory tree", "╔")
    send(b"\t")
    wait_region_border("Folder contents", "╔")
    send(b"\r")  # select the only image in isolated HOME
    wait("Alternative text")
    send(b"\x01")  # Ctrl+A
    send(b"A red sail against the dawn")
    send(b"\r")
    wait("[Image: A red sail against the dawn]")
    send(b"\x10")  # Search All Commands.
    wait("Command Palette")
    send(b"Edit Picture Alternative Text")
    send(b"\r")
    wait("Picture alternative text")
    send(b"\x01")  # Ctrl+A in the focused description field.
    send(b"A red sail under storm clouds")
    send(b"\r")
    wait("[Image: A red sail under storm clouds]")
    send(b"\x1a")  # Undo changes only the semantic alternative text.
    wait("[Image: A red sail against the dawn]")
    send(b"\x19")  # Redo.
    wait("[Image: A red sail under storm clouds]")
    send(b"\x10")  # Search All Commands.
    wait("Command Palette")
    send(b"Replace Picture")
    send(b"\r")
    wait("Replace picture")
    send(b"\t")  # Folder contents; retained at the prior picture directory.
    wait_region_border("Folder contents", "╔")
    send(b"\r")  # Select the same image as a replacement.
    wait("Alternative text")
    send(b"\r")  # Keep the existing alternative text and title.
    wait("Picture replaced")
    wait("[Image: A red sail under storm clouds]")
    # Select the rendered image placeholder through ordinary keyboard
    # navigation, remove the semantic object, then verify Undo restores it.
    send(b"\x1b[1;5H")  # Ctrl+Home
    send(b"\x1b[1;2C" * len("[Image: A red sail under storm clouds]"), pause=0.4)
    send(b"\x1b[3~")  # Delete the selected object.
    wait_absent("[Image: A red sail under storm clouds]")
    send(b"\x13")  # Save the deletion through the normal manuscript command.
    wait("[SAVED]")
    send(b"\x1a")  # Undo removes the deletion and restores the image.
    wait("[Image: A red sail under storm clouds]")
    send(b"\x1b[1;5H")  # Ctrl+Home
    send(b"\x1b[3~")  # Delete immediately before the semantic object.
    wait_absent("[Image: A red sail under storm clouds]")
    send(b"\x13")
    wait("[SAVED]")
    send(b"\x1a")
    wait("[Image: A red sail under storm clouds]")
    send(b"\x13")  # Ctrl+S
    read_for(0.4)
    send(b"\x11")  # Ctrl+Q
    read_for(0.4)
    deadline = time.monotonic() + 5
    status = None
    while time.monotonic() < deadline:
        try:
            waited, status = os.waitpid(pid, os.WNOHANG)
        except ChildProcessError:
            waited = pid
        if waited == pid:
            finished = True
            break
        read_for(0.1)
    if status is None or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
        raise AssertionError(f"terminal did not exit cleanly: status={status}; screen={rows()!r}")
    print("Production PTY Insert Picture journey passed: shared folder retained across cancel/re-entry, then import, render/delete/undo, save and quit.")
finally:
    if not locals().get("finished", False):
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            os.waitpid(pid, os.WNOHANG)
        except ChildProcessError:
            pass
    os.close(master)
