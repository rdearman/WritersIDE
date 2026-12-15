#!/usr/bin/env python3
"""Exercise the author-facing cast workspace through a real terminal PTY."""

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
home = pathlib.Path(home)
config = home / "config" / "writers-ide"
config.mkdir(parents=True, exist_ok=True)
(config / "tutorial-state.json").write_text(
    '{"version":1,"welcome_seen":true,"tutorial_dismissed":true,'
    '"tutorial_completed":false,"active_tutorial":null}'
)
environment = os.environ.copy()
environment.update(
    TERM="xterm-256color",
    HOME=str(home),
    XDG_CONFIG_HOME=str(home / "config"),
    XDG_DATA_HOME=str(home / "data"),
    TMPDIR=str(home),
)
pid, master = pty.fork()
if pid == 0:
    os.execvpe(binary, [binary, project], environment)
fcntl.ioctl(master, 0x5414, struct.pack("HHHH", 36, 120, 0, 0))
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
            position = output.find(b"\x1b[6n", query_offset)
            if position < 0:
                break
            query_offset = position + 4
            os.write(master, b"\x1b[1;1R")


def screen():
    return terminal_snapshot(output, 36, 120)


def wait(*fragments, timeout=8):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        rows = screen()
        if all(any(fragment in row for row in rows) for fragment in fragments):
            return rows
        read_for(0.1)
    raise AssertionError(f"missing {fragments!r}; screen: {screen()!r}; tail: {bytes(output[-1600:])!r}")


def send(data, pause=0.2):
    os.write(master, data)
    read_for(pause)


def palette(command, arguments=None, expected=None):
    send(b"\x10")  # Ctrl+P
    wait("Command Palette")
    send(command.encode())
    send(b"\r")
    if arguments is not None:
        if expected:
            wait(expected)
        send(arguments.encode() + b"\r")


try:
    wait("File", timeout=18)
    send(b"\x1b")  # dismiss a first-run chooser when present
    send(b"\x1bn")  # Alt+N opens the author-facing Navigate menu.
    wait("Manuscript", "Outline", "Reference", "Characters")
    send(b"\x1b[B" * 3)
    send(b"\r")
    wait("Characters", "Mara Vale", "Orin Hale")

    # Create a cast member and edit dossier fields through the registered
    # author-facing commands, not direct storage calls.
    palette("New Character", "Ilyra Sen", "Create a character record")
    wait("Ilyra Sen")
    palette("Edit Selected Character Field", "role | major", "dossier field")
    wait("Ilyra Sen", "Major")
    palette("Edit Selected Character Field", "public_mask | A quiet archivist", "dossier field")
    wait("A quiet archivist")

    palette("Character Relationship Matrix")
    wait("Relationship Matrix", "Mara Vale", "Orin Hale", "N/A")
    # Matrix keys move on both axes. Select Mara -> Orin, create a relationship,
    # then select Orin -> Mara and verify the reverse is edited independently.
    palette("Edit Selected Directional Relationship", "public_relationship | Loyal allies", "one relationship field")
    wait("Loyal allies")
    send(b"\x1b[B\x1b[D")
    palette("Edit Selected Directional Relationship", "private_attitude | Quietly suspicious", "one relationship field")
    wait("Quietly suspicious", "Reciprocal perspective")

    palette("Manuscript")
    wait("Editor", timeout=5)
    palette("Character Reference")
    wait("Character Reference", "Mara Vale", "Orin Hale", timeout=8)
    if not any("Pane 1" in row and "Editor" in row for row in screen()):
        raise AssertionError(f"reference opening moved focus away from the manuscript: {screen()!r}")
    if not any("Pane 2" in row and "Character Reference" in row for row in screen()):
        raise AssertionError(f"reference did not open as an independent pane: {screen()!r}")

    send(b"\x13", pause=0.5)  # Ctrl+S: persist dossier and relationship edits.
    send(b"\x11", pause=0.3)  # Ctrl+Q
    if any("Save and Quit" in row for row in screen()):
        send(b"s")
    deadline = time.monotonic() + 6
    while time.monotonic() < deadline:
        read_for(0.1)
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            pid = 0
            if not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
                raise AssertionError(f"terminal exited with status {status}")
            break
    if pid:
        raise AssertionError(f"terminal did not exit cleanly: {screen()!r}")
    print("Character workspace PTY workflow passed: cast creation, dossier edits, directional matrix and linked reference pane.")
finally:
    if pid:
        os.kill(pid, signal.SIGTERM)
        os.waitpid(pid, 0)
    os.close(master)
