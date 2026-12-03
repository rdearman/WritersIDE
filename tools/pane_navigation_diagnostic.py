#!/usr/bin/env python3
"""Relay WIDE through a PTY while recording only pane-navigation input bytes."""

import fcntl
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
import tty


def write_all(fd: int, data: bytes) -> None:
    view = memoryview(data)
    while view:
        written = os.write(fd, view)
        view = view[written:]


def record(fd: int, event: dict[str, object]) -> None:
    event["timestamp_unix_ns"] = time.time_ns()
    event["source"] = "terminal"
    write_all(fd, json.dumps(event, separators=(",", ":")).encode("utf-8") + b"\n")


def relevant_followup(byte: int) -> bool:
    return (
        byte in (0x09, 0x1B)
        or 0x31 <= byte <= 0x34
        or byte in b"hHvVxXmMpP?"
    )


def capture_relevant_input(log_fd: int, data: bytes, pending: bool) -> bool:
    for byte in data:
        if byte == 0x1C:
            record(
                log_fd,
                {
                    "event": "raw_input_bytes",
                    "bytes_hex": "1c",
                    "meaning": "Ctrl+Backslash candidate",
                },
            )
            pending = True
        elif pending and relevant_followup(byte):
            record(
                log_fd,
                {
                    "event": "raw_input_bytes",
                    "bytes_hex": f"{byte:02x}",
                    "meaning": {
                        0x09: "Tab follow-up",
                        0x1B: "Escape follow-up",
                    }.get(byte, "pane-command follow-up"),
                },
            )
            pending = False
        elif pending:
            pending = False
    return pending


def main() -> int:
    if len(sys.argv) < 3:
        raise SystemExit(
            "usage: pane_navigation_diagnostic.py TERMINAL_BINARY LOG_FILE [PROJECT]"
        )
    binary = pathlib.Path(sys.argv[1]).resolve()
    log_path = pathlib.Path(sys.argv[2]).expanduser().resolve()
    if not binary.is_file():
        raise SystemExit(f"WIDE terminal executable not found: {binary}")
    try:
        log_fd = os.open(
            log_path,
            os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_APPEND | os.O_CLOEXEC,
            0o600,
        )
    except FileExistsError as error:
        raise SystemExit(f"Refusing to overwrite diagnostic log: {log_path}") from error
    except OSError as error:
        raise SystemExit(f"Could not create diagnostic log {log_path}: {error}") from error

    original_terminal = termios.tcgetattr(sys.stdin.fileno())
    child_pid = 0
    master_fd = -1
    pending_prefix_followup = False
    child_status = 1

    def forward_signal(signum: int, _frame: object) -> None:
        if child_pid:
            try:
                os.kill(child_pid, signum)
            except ProcessLookupError:
                pass

    def resize_child() -> None:
        if master_fd >= 0:
            size = fcntl.ioctl(sys.stdin.fileno(), termios.TIOCGWINSZ, b"\0" * 8)
            fcntl.ioctl(master_fd, termios.TIOCSWINSZ, size)

    try:
        tty.setraw(sys.stdin.fileno(), termios.TCSANOW)
        size = fcntl.ioctl(sys.stdin.fileno(), termios.TIOCGWINSZ, b"\0" * 8)
        rows, columns, _, _ = struct.unpack("HHHH", size)
        record(
            log_fd,
            {
                "event": "diagnostic_started",
                "scope": "pane-navigation-only",
                "terminal": {
                    "term": os.environ.get("TERM"),
                    "colorterm": os.environ.get("COLORTERM"),
                    "term_program": os.environ.get("TERM_PROGRAM"),
                    "vte_version": os.environ.get("VTE_VERSION"),
                    "konsole_version": os.environ.get("KONSOLE_VERSION"),
                    "lang": os.environ.get("LANG"),
                    "rows": rows,
                    "columns": columns,
                    "ssh_session": bool(os.environ.get("SSH_CONNECTION") or os.environ.get("SSH_TTY")),
                    "tmux": bool(os.environ.get("TMUX")),
                    "screen": bool(os.environ.get("STY")),
                    "windows_terminal": bool(os.environ.get("WT_SESSION")),
                },
                "raw_capture_scope": "Ctrl+Backslash candidate and immediate pane-command input only",
            },
        )
        child_pid, master_fd = pty.fork()
        if child_pid == 0:
            environment = os.environ.copy()
            environment["WIDE_PANE_NAV_DIAGNOSTIC_LOG"] = str(log_path)
            os.execve(str(binary), [str(binary), *sys.argv[3:]], environment)
        signal.signal(signal.SIGINT, forward_signal)
        signal.signal(signal.SIGTERM, forward_signal)
        signal.signal(signal.SIGWINCH, lambda _signum, _frame: resize_child())
        resize_child()

        while True:
            ready, _, _ = select.select(
                [sys.stdin.fileno(), master_fd], [], [], 0.1
            )
            if sys.stdin.fileno() in ready:
                data = os.read(sys.stdin.fileno(), 4096)
                if not data:
                    break
                pending_prefix_followup = capture_relevant_input(
                    log_fd, data, pending_prefix_followup
                )
                write_all(master_fd, data)
            if master_fd in ready:
                try:
                    output = os.read(master_fd, 65536)
                except OSError:
                    output = b""
                if output:
                    write_all(sys.stdout.fileno(), output)
            waited, status = os.waitpid(child_pid, os.WNOHANG)
            if waited == child_pid:
                child_status = os.waitstatus_to_exitcode(status)
                break
    finally:
        if child_pid:
            try:
                waited, status = os.waitpid(child_pid, os.WNOHANG)
                if waited == child_pid:
                    child_status = os.waitstatus_to_exitcode(status)
                else:
                    os.kill(child_pid, signal.SIGTERM)
                    _, status = os.waitpid(child_pid, 0)
                    child_status = os.waitstatus_to_exitcode(status)
            except ChildProcessError:
                pass
        if master_fd >= 0:
            os.close(master_fd)
        termios.tcsetattr(sys.stdin.fileno(), termios.TCSADRAIN, original_terminal)
        os.close(log_fd)
    print(f"\nPane-navigation diagnostic log: {log_path}", file=sys.stderr)
    return child_status


if __name__ == "__main__":
    raise SystemExit(main())
