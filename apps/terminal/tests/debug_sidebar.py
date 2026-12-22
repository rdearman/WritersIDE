#!/usr/bin/env python3
"""Production event-loop checks for the shell sidebar, using existing PTY snapshots."""
import fcntl
import gzip
import json
import os
import pathlib
import pty
import select
import signal
import struct
import sys
import termios
import time

from pty_smoke import terminal_snapshot

ROWS, COLUMNS = 69, 180


def run(binary, project, home, debug, restore=False, crash=False):
    env = os.environ.copy()
    env.update(
        HOME=str(home), XDG_CONFIG_HOME=str(home / "config"),
        XDG_DATA_HOME=str(home / "data"), TERM="xterm-256color",
    )
    for name in ("WIDE_DEBUG_LOG", "WIDE_PANE_NAV_DIAGNOSTIC_LOG", "WIDE_DEBUG_RAW_FD",
                 "WIDE_DEBUG_LOG_DIR", "WIDE_DEBUG_SEGMENT_BYTES", "WIDE_DEBUG_BUDGET_BYTES",
                 "WIDE_DEBUG_RETENTION_DAYS", "WIDE_DEBUG_FLUSH_MS"):
        env.pop(name, None)
    directory = home / ("crash-logs" if crash else "restore-logs" if restore else "debug-logs")
    env["WIDE_DEBUG_LOG_DIR"] = str(directory)
    pid, master = pty.fork()
    if pid == 0:
        if crash:
            env["WIDE_DEBUG_LOG_DIR"] = str(directory)
            os.execve(str(binary), [str(binary), "--debug", str(project)], env)
        if debug:
            # Exercise the sidebar and pane commands directly in the production
            # terminal process. The separate package smoke test covers the
            # --debug input-capture relay's launch and clean exit; nesting a PTY
            # relay here can block on its diagnostic socket and is not a pane UI
            # regression test.
            os.execve(str(binary), [str(binary), "--debug", str(project)], env)
        os.execve(str(binary), [str(binary), str(project)], env)
    fcntl.ioctl(master, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLUMNS, 0, 0))
    output = bytearray()
    finished = False

    def pump(seconds=0.15):
        until = time.monotonic() + seconds
        while time.monotonic() < until:
            # The loop condition and timeout calculation are separate clock
            # reads. If the deadline passes between them, select() rejects a
            # negative timeout with ValueError and aborts this production PTY
            # journey even though the application is healthy.
            remaining = max(0.0, until - time.monotonic())
            ready, _, _ = select.select([master], [], [], min(0.05, remaining))
            if ready:
                try:
                    data = os.read(master, 65536)
                except OSError:
                    return
                if data:
                    output.extend(data)

    def records():
        result = []
        for path in sorted(directory.glob("debug-*.jsonl*")):
            text = gzip.open(path, "rt").read() if path.suffix == ".gz" else path.read_text()
            result.extend(json.loads(line) for line in text.splitlines(keepends=True) if line.endswith("\n"))
        return sorted(result, key=lambda event: event["sequence"])

    def state():
        states = [item["after"] for item in records() if item["event"] == "state_transition"]
        return states[-1] if states else None

    def wait(predicate, explanation):
        deadline = time.monotonic() + 8
        while time.monotonic() < deadline:
            pump()
            if predicate():
                return
        raise AssertionError(f"{explanation}; state={state()}; screen={terminal_snapshot(output, ROWS, COLUMNS)}")

    def visible_debug():
        screen = terminal_snapshot(output, ROWS, COLUMNS)
        return any("DEBUG ACTIVE" in line[COLUMNS - 52:] for line in screen)

    def send(data):
        os.write(master, data)
        pump(0.3)

    def chord(key):
        # Ctrl+Backslash is verified as the conventional single byte 0x1C.
        # Do not make package acceptance depend on the optional enhanced
        # keyboard protocol, which ordinary terminals need not transmit.
        send(b"\x1c")
        wait(lambda: state()["prefix_active"], "prefix did not activate")
        send(key)
        wait(lambda: not state()["prefix_active"], "prefix did not complete")
        assert visible_debug(), "sidebar disappeared after pane command"

    try:
        pump(2)
        if not debug:
            assert b"DEBUG ACTIVE" not in output
            send(b"\x11")
        else:
            wait(lambda: state() is not None and visible_debug(), "debug not active immediately")
            if crash:
                wait(lambda: any(event["event"] == "operation_entry" for event in records()), "operation entry was not flushed")
                os.kill(pid, signal.SIGKILL)
                _, status = os.waitpid(pid, 0)
                finished = True
                assert os.waitstatus_to_exitcode(status) == -signal.SIGKILL
                assert list(directory.glob("*.active")), "forced termination lost its session marker"
                assert any(event["event"] == "operation_entry" for event in records())
                print("Forced-termination production diagnostic log retained flushed entries")
                return
            send(b"\x1b")  # dismiss onboarding/help only if present
            initial = state()
            if not restore:
                # Printable editing and bracketed paste must never enter diagnostics.
                send(b"PRIVATE-TYPED-TEXT")
                send(b"\x1b[200~PRIVATE-PASTE-\x1c\t\x1b[201~")
                pump(1.2)
                send(b"\x13")
                wait(lambda: any(event["event"] == "persistence" and event["operation"] == "explicit-save" for event in records()), "explicit save was not diagnosed")
            while len(state()["panes"]) < 4:
                previous_count = len(state()["panes"])
                chord(b"h")
                wait(lambda: len(state()["panes"]) == previous_count + 1, "split did not create a workspace pane")
            ids = [pane["pane_id"] for pane in state()["panes"]]
            numbered = {pane["number"]: pane["pane_id"] for pane in state()["panes"]}
            assert len(ids) == 4
            chord(b"v")
            assert len(state()["panes"]) == 4, "sidebar affected four-pane limit"
            chord(b"1")
            for number in range(2, 5):
                chord(str(number).encode())
                assert state()["focus"]["pane_id"] == numbered[number]
            previous = state()["focus"]["pane_id"]
            visited = []
            for _ in range(4):
                chord(b"\t")
                visited.append(state()["focus"]["pane_id"])
            assert set(visited) == set(ids) and visited[-1] == previous
            chord(b"\x1b[Z")
            assert state()["focus"]["pane_id"] == visited[-2]
            before_mouse = state()["focus"]
            send(b"\x1b[<0;170;20M\x1b[<0;170;20m")
            assert state()["focus"] == before_mouse, "sidebar received mouse focus"
            chord(b"m")
            chord(b"m")
            chord(b"x")
            wait(lambda: len(state()["panes"]) == 3, "pane did not close")
            assert visible_debug()
            # Shell diagnostics remain outside menu and editor preference dialogues.
            send(b"\x1b[21~")  # F10 main menu
            wait(lambda: "menu" in state()["modal"] and visible_debug(), "menu covered sidebar")
            send(b"\x1b")
            wait(lambda: "menu" not in state()["modal"], "menu did not close before command palette")
            send(b"\x10")  # Ctrl+P command palette
            wait(lambda: "command_palette" in state()["modal"], "command palette did not open")
            send(b"edit.preferences\r")
            wait(lambda: "editor-preferences" in state()["modal"] and visible_debug(), "dialogue covered sidebar")
            send(b"\x1b")
            send(b"\x10view.research\r")
            wait(lambda: state()["workspace"] == "Research" and visible_debug(), "sidebar disappeared in Research")
            send(b"\x10view.editor\r")
            wait(lambda: state()["workspace"] == "Editor" and visible_debug(), "Editor was not restored")
            send(b"\x13")
            wait(lambda: not state()["project_dirty"] and not state()["project_save_failed"],
                 "project-wide explicit save did not clear current persistence state")
            send(b"\x11")
        deadline = time.monotonic() + 8
        while time.monotonic() < deadline:
            pump()
            waited, status = os.waitpid(pid, os.WNOHANG)
            if waited:
                finished = True
                assert os.waitstatus_to_exitcode(status) == 0
                break
        if not finished:
            proc = pathlib.Path("/proc") / str(pid)
            process_evidence = {}
            for name in ("status", "wchan", "cmdline"):
                try:
                    value = (proc / name).read_text(errors="replace").strip()
                    process_evidence[name] = value.replace("\0", " ")
                except OSError as error:
                    process_evidence[name] = str(error)
            try:
                process_evidence["children"] = (proc / "task" / str(pid) / "children").read_text().strip()
            except OSError as error:
                process_evidence["children"] = str(error)
            shutdown_events = []
            if debug:
                shutdown_events = [
                    {key: event.get(key) for key in ("event", "operation", "result", "sequence")}
                    for event in records()
                    if event.get("event") in ("shutdown_initiated", "shutdown_authoring_completed", "shutdown")
                ]
            raise AssertionError(
                "application did not quit cleanly within 8 seconds; "
                f"process={process_evidence}; shutdown_events={shutdown_events}"
            )
        if debug:
            events = records()
            text = json.dumps(events)
            for secret in ("PRIVATE-TYPED-TEXT", "PRIVATE-PASTE", "PRIVATE-MANUSCRIPT-CONTENT",
                           "Private project title", "Private chapter title", "Private document title"):
                assert secret not in text, f"diagnostics leaked {secret}"
            assert len({event["session_id"] for event in events}) == 1
            sequences = [event["sequence"] for event in events]
            assert sequences == sorted(set(sequences))
            assert any(event["event"] == "shutdown" and event["result"] == "ok" for event in events)
            assert any(event["event"] == "shutdown_initiated" for event in events)
            assert any(event["event"] == "shutdown_authoring_completed" for event in events)
            resources = [event["sample"] for event in events if event["event"] == "resources"]
            assert resources and all("loaded_buffers" in sample and "source_cache_hits" in sample
                                     and "event_queue_ready" in sample for sample in resources)
            assert any(event["event"] == "render_sample" and event["duration_us"] >= 0 for event in events)
            assert not any(event["event"] == "timings" for event in events), "stale timing snapshots returned"
            if not restore:
                assert any(event["event"] == "database_transaction_entry" for event in events)
                assert any(event["event"] == "database_commit_completed" and event["outcome"] == "ok" for event in events)
            for event in events:
                if event["event"] == "key_received" and event["decoded"]["code"].startswith("Char("):
                    assert event["decoded"]["modifiers"] == "KeyModifiers(CONTROL)" or event["prefix_before"], "printable private key was recorded"
            assert list(directory.glob("*.complete"))
            assert list(directory.glob("*.jsonl.gz"))
            assert not list(directory.glob("*.active"))
            # Crossterm decodes the conventional 0x1C control byte as Ctrl+4;
            # the application normalizes that event to the approved prefix.
            assert any(
                event["event"] == "key_received"
                and event["decoded"]["code"] in ("Char('4')", "Char('\\\\')")
                and event["decoded"]["modifiers"] == "KeyModifiers(CONTROL)"
                for event in events
            )
            assert any(event["event"] == "dispatch_completed" and event["route"] == "global-window-prefix-handler" for event in events)
            assert all(path.stat().st_mode & 0o777 == 0o600 for path in directory.glob("*.jsonl.gz"))
            assert "Key Debug" not in "\n".join(terminal_snapshot(output, ROWS, COLUMNS))
            # Debug is never persisted as a workspace pane or session option.
            session = project / ".writers-ide/session.json"
            assert session.exists()
            session_text = session.read_text().lower()
            assert "diagnostic" not in session_text and "debug" not in session_text
            print(f"Debug sidebar {'restored' if restore else 'initial'} production journey passed")
    finally:
        if not finished:
            os.kill(pid, signal.SIGTERM)
            os.waitpid(pid, 0)
        os.close(master)


def main():
    binary, project, home = map(pathlib.Path, sys.argv[1:])
    home.mkdir(parents=True, exist_ok=True)
    run(binary.resolve(), project.resolve(), home.resolve(), False)
    run(binary.resolve(), project.resolve(), home.resolve(), True)
    run(binary.resolve(), project.resolve(), home.resolve(), True, restore=True)
    run(binary.resolve(), project.resolve(), home.resolve(), True, crash=True)


if __name__ == "__main__":
    main()
