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
pid = 0
master = -1
output = bytearray()
query_offset = 0


def launch():
    global pid, master, output, query_offset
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


def wait_absent(fragment, timeout=5):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if all(fragment not in row for row in screen()):
            return
        read_for(0.1)
    raise AssertionError(f"still showing {fragment!r}; screen: {screen()!r}; tail: {bytes(output[-1600:])!r}")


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


def character_menu():
    send(b"\x1bc")  # Characters exposes its contextual Alt+C mnemonic.
    wait("Characters · actions", "New Character")


def choose_character_menu(label):
    character_menu()
    for _ in range(20):
        if any(f"▸ {label}" in row for row in screen()):
            send(b"\r")
            return
        send(b"\x1b[B")
    raise AssertionError(f"Characters menu item was not selectable: {label!r}; {screen()!r}")


def create_character(name):
    character_menu()
    send(b"\r")  # New Character
    wait("Create a character record")
    send(name.encode() + b"\r")
    wait(name)
    wait("Gender: —")  # blank is the optional first-class default


def save_and_quit():
    send(b"\x13", pause=0.3)  # Ctrl+S
    send(b"\x11", pause=0.2)  # Ctrl+Q
    if any("Save and Quit" in row for row in screen()):
        send(b"s\r")
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        read_for(0.1)
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            return status
    raise AssertionError(f"terminal did not exit cleanly: {screen()!r}")


launch()
try:
    wait("File", timeout=18)
    send(b"\x1b")  # dismiss a first-run chooser when present
    send(b"\x1bn")  # Alt+N opens the author-facing Navigate menu.
    wait("Manuscript", "Outline", "Reference", "Characters")
    send(b"\x1b[B" * 3)
    send(b"\r")
    wait("No characters yet", "Characters")
    # Empty-cast guidance is the visible entry point now; standard optional
    # dossier fields are prepared when the workspace opens and appear after a
    # character is created. Do not wait for the superseded inline Gender hint.

    # Provide an existing plotline, then verify the actual author workflow
    # starts with an empty cast and uses the visible contextual Characters menu.
    palette("New Plotline", "The Main Thread", "Create a plotline")
    wait("Created plotline")
    send(b"\x1bn")
    wait("Characters")
    send(b"\x1b[B" * 3 + b"\r")
    wait("No characters yet")

    create_character("Ilyra Sen")
    # Gender is a first-class dossier field with the agreed fixed choices.
    # Start blank, choose Female through the visible keyboard picker, and
    # retain the value for save/reopen assertions later in this journey.
    send(b"\t\x1b[B\x1b[B\r")
    wait("Character gender", "Male", "Female", "Other", "Clear value")
    send(b"\x1b[A\x1b[A\r")  # Clear value → Female.
    wait("Character gender set to Female", "Gender: Female")
    # The choice dialogue returns to the focused inspector. Move to Role,
    # edit it, then edit the long-text Goals field.
    send(b"\x1b[B\r")
    wait("Character role")
    send(b"\r")  # Major
    send(b"\x1b[B" * 4 + b"\r")  # Goals
    wait("Goals")
    goal = "Find the lost atlas " + "across the moonlit harbour " * 3
    send(goal.encode())
    read_for(6)  # Let the production event loop consume the long key sequence.
    # Move back into the wrapped text and insert at the caret. This exercises
    # the actual editing path and confirms the wrapped content remains visible
    # in the production terminal overlay.
    send(b"\x1b[D" * 6)
    send(b"MARKER")
    wait("MARKER", timeout=8)
    if not any("MARKER" in row for row in screen()):
        raise AssertionError(f"caret insertion in wrapped dossier text was not rendered: {screen()!r}")
    send(b"\x13")  # Save multiline field without submitting internal syntax.
    wait("Find the lost atlas", "MARKER")
    send(b"\x1b[B" * 4 + b"\r")  # Primary plotline
    wait("Primary plotline")
    send(b"\x1b[B\r")  # The Main Thread
    wait("primary plotline set")
    send(b"\t")

    create_character("Orin Hale")
    # Edit the second character's dossier through the same Tab/arrow/Enter UI.
    send(b"\t")
    send(b"\x1b[B" * 17 + b"\r")  # Notes
    wait("Notes")
    send(b"Keeps the harbour")
    send(b"\r")
    send(b"records")
    send(b"\x13")
    wait("Keeps the harbour", "records")
    # Reopen an already populated field on the second character, delete its
    # prior value and replace it. This catches selection being clamped against
    # manuscript-scene count after the first save in an empty manuscript.
    send(b"\r")  # Re-edit the same inspector field without leaving its context.
    wait("Notes · Enter adds paragraph")
    wait("Keeps the harbour", "records")
    send(b"\x01")  # Select the entire multiline field.
    send(b"\x03")  # Copy selection without changing it.
    send(b"\x18")  # Cut; Ctrl+Z must restore both paragraphs.
    wait("Selected character detail text cut to WIDE's clipboard")
    send(b"\x1a")  # Undo cut in this field, not manuscript history.
    wait("Field edit undone · Ctrl+Y redoes")
    send(b"\x19")  # Redo the field-local cut.
    wait("Field edit redone · Ctrl+Z undoes")
    send(b"Rewritten harbour notes")
    send(b"\x13")
    wait("Rewritten harbour notes")
    wait_absent("Keeps the harbour", timeout=3)
    wait_absent("records", timeout=3)
    send(b"\t")

    character_menu()
    send(b"\x1b[B" * 4 + b"\r")  # Character Relationship Matrix
    wait("Relationship Matrix", "Ilyra Sen", "Orin Hale", "N/A")
    send(b"\r")  # Focus relationship inspector.
    wait("Direction:")
    send(b"\r")  # Edit Ilyra -> Orin public relationship.
    wait("Public relationship")
    send(b"Protective mentor")
    send(b"\x13")
    wait("Protective mentor")
    send(b"\t\x1b[B\x1b[D\t\x1b[B\r")  # Reverse pair, private attitude.
    wait("Private attitude")
    send(b"Quietly suspicious")
    send(b"\x13")
    wait("Quietly suspicious", "Reciprocal perspective")
    send(b"\x1b")
    wait("Relationship matrix focused")
    # Keep the matrix visible in an author pane while another pane owns input.
    # This exercises production workspace rendering after focus transfer, not
    # only the TestBackend projection of an inactive pane.
    send(b"\x1cV")  # Ctrl+Backslash, V: split side-by-side.
    wait("Pane 2 opened with an empty scratch buffer")
    send(b"\x1c\t")  # Focus the other author pane.
    wait("Pane 2 · Scratch buffer", "Pane 1 · Relationship Matrix")
    wait("Ilyra Sen", "Orin Hale")
    send(b"\x1c1")  # Return to the matrix before changing its view.
    wait("Relationship Matrix", "Ilyra Sen", "Orin Hale")
    send(b"\x1c2\x1cx")  # Close the temporary scratch pane used by this check.
    wait("Pane 1 · Relationship Matrix")
    character_menu()
    send(b"\x1b[B" * 7 + b"\r")  # Characters → Character Profiles.
    wait("Ilyra Sen", "Orin Hale")
    send(b"\x1b[A\t")  # Select Ilyra and focus her profile for persistence.
    wait("Find the lost atlas", "The Main Thread")

    status = save_and_quit()
    if not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
        raise AssertionError(f"terminal exited with status {status}")
    os.close(master)
    pid = 0

    # Reopen the same project and verify persisted dossiers and both directions.
    launch()
    # Reopening can render the cast list before the selected dossier pane has
    # finished projecting its persisted fields. Wait for the same exact source
    # values asserted below so a fast first list frame cannot look like loss.
    wait("Ilyra Sen", "Orin Hale", "Find the lost atlas", "Gender: Female", timeout=18)
    if not any("Find the lost atlas" in row for row in screen()):
        raise AssertionError(f"profile text did not persist: {screen()!r}")
    if not any("Gender: Female" in row for row in screen()):
        raise AssertionError(f"first-class Gender value did not persist: {screen()!r}")
    character_menu()
    send(b"\x1b[B" * 4 + b"\r")
    wait("Relationship Matrix", "Ilyra Sen", "Orin Hale")
    send(b"\r")
    wait("Protective mentor", "Reciprocal perspective")
    send(b"\t\x1b[B\x1b[D\t\x1b[B\r")
    wait("Quietly suspicious")

    # Grouping and search are author-facing Characters menu operations. Grouping
    # preserves the selected dossier; Insert creates in its current role group.
    send(b"\x1b")
    wait("Relationship Matrix", "Ilyra Sen", "Orin Hale")
    character_menu()
    send(b"\x1b[B" * 7 + b"\r")  # Characters → Character Profiles.
    wait("Ilyra Sen", "Orin Hale")
    send(b"\x1b[A\t")
    wait("Find the lost atlas", "The Main Thread")
    choose_character_menu("Group by Role")
    wait("Supporting (2)", "Find the lost atlas")
    choose_character_menu("Group by Character Category")
    wait("Group Characters By", "Gender")
    # Category choices are alphabetical and must visibly select Gender instead
    # of relying on whichever custom field happens to be first in storage.
    for _ in range(20):
        if any("› Gender" in row for row in screen()):
            break
        send(b"\x1b[B")
    else:
        raise AssertionError(f"Gender was not reachable in the grouping chooser: {screen()!r}")
    send(b"\r")
    wait("Female (1)", "Unassigned (1)", "Find the lost atlas")
    choose_character_menu("Group by Role")
    wait("Supporting (2)", "Find the lost atlas")
    send(b"\x1b[2~")  # Insert in the selected Supporting role group.
    wait("Create a character record")
    send(b"Mara Vale\r")
    wait("Mara Vale", "Supporting (3)")
    choose_character_menu("Find Characters")
    wait("Find Characters")
    for character in "Ilyra":
        send(character.encode(), pause=0.12)
    wait("/ Ilyra_")
    send(b"\r")
    wait("Ilyra Sen")
    if any("Orin Hale" in row or "Mara Vale" in row for row in screen()):
        raise AssertionError(f"character search did not filter the cast: {screen()!r}")
    character_menu()
    send(b"\x1b[B" * 13 + b"\r")  # Clear Character Search.
    wait("Ilyra Sen", "Orin Hale", "Mara Vale")
    send(b"\x1b[A\t")  # Restore Ilyra's profile after the new cast member.
    wait("Find the lost atlas", "The Main Thread")

    # A Preferred Name edit must not replace the stable canonical Character
    # Name. The list uses the preferred display name; persistence keeps both.
    send(b"\t\x1b[B\t")  # Return to cast list, select Mara, focus dossier.
    wait("Mara Vale")
    send(b"\r")  # Full name is independently editable from the preferred name.
    wait("Full name")
    send(b"\x01Mara Vale (canonical)\x13")
    wait("Mara Vale (canonical)")
    send(b"\x1b[B\r")
    wait("Preferred name")
    send(b"\x01Mara\x13")  # Replace the preferred display name and save.
    wait("Mara · Supporting")
    send(b"\x1b[B" * 4 + b"\r")  # Aliases / nicknames.
    wait("Aliases / nicknames")
    send(b"\x01The Mapmaker\x13")
    wait("The Mapmaker")
    send(b"\x1b[B" * 7 + b"\r")  # Physical description.
    wait("Physical description")
    send(b"\x01Grey eyes and a sea-worn coat\x13")
    wait("Grey eyes and a sea-worn coat")
    send(b"\x1b[B\r")  # Background.
    wait("Background")
    send(b"\x01Raised in the tidal gardens\x13")
    wait("Raised in the tidal gardens")

    status = save_and_quit()
    if not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
        raise AssertionError(f"reopened terminal exited with status {status}")
    pid = 0
    print("Character author workflow passed: contextual creation, repeat dossier editing, role grouping and Insert creation, name/alias search, plotline choice, directional relationships, return, save and reopen.")
finally:
    if pid:
        os.kill(pid, signal.SIGTERM)
        os.waitpid(pid, 0)
    os.close(master)
