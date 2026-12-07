#!/usr/bin/env python3
"""Relay WIDE through a PTY while recording only pane-navigation input bytes."""

import fcntl
import os
import pathlib
import pty
import re
import select
import signal
import socket
import sys
import termios
import time
import tty


def write_all(fd: int, data: bytes) -> None:
    view = memoryview(data)
    while view:
        written = os.write(fd, view)
        view = view[written:]


def relevant_followup(byte: int) -> bool:
    return (
        byte in (0x09, 0x1B)
        or 0x31 <= byte <= 0x34
        or byte in b"hHvVxXmMpP?"
    )


def relevant_structural_key(sequence: bytes) -> bool:
    """Capture common Insert encodings without recording ordinary terminal text."""
    return sequence in (
        b"\x1b[2~",       # Insert
        b"\x1b[2;2~",     # Shift+Insert (xterm modifier 2)
        b"\x1b[2;6~",     # Ctrl+Shift+Insert (xterm modifier 6)
        b"\x1b[57349;2u", # Insert with Shift (CSI-u enhanced keyboard mode)
        b"\x1b[57349;6u", # Insert with Ctrl+Shift (CSI-u enhanced keyboard mode)
        b"\x1b[57349;2:1u",
        b"\x1b[57349;6:1u",
    )


class RawCapture:
    """Allowlist navigation bytes; discard paste and unrelated CSI/text input."""

    def __init__(self, raw_socket: socket.socket) -> None:
        self.raw_socket = raw_socket
        self.pending_until = 0.0
        self.escape = bytearray()
        self.pasting = False
        self.dropped = 0
        self.reported_drops = 0

    def emit(self, data: bytes) -> None:
        try:
            if self.dropped != self.reported_drops:
                self.raw_socket.send(b"D" + self.dropped.to_bytes(8, "big"))
                self.reported_drops = self.dropped
            self.raw_socket.send(b"K" + time.time_ns().to_bytes(8, "big") + data)
        except (BlockingIOError, BrokenPipeError):
            self.dropped += 1

    def feed(self, data: bytes) -> None:
        for byte in data:
            if self.escape:
                self.escape.append(byte)
                if len(self.escape) == 2 and byte != ord("["):
                    self.escape.clear()
                    self.pending_until = 0.0
                    continue
                if len(self.escape) > 64:
                    self.escape.clear()
                    self.pending_until = 0.0
                    continue
                if len(self.escape) >= 3 and 0x40 <= byte <= 0x7E:
                    sequence = bytes(self.escape)
                    self.escape.clear()
                    if sequence == b"\x1b[200~":
                        self.pasting = True
                        self.pending_until = 0.0
                    elif sequence == b"\x1b[201~":
                        self.pasting = False
                    elif not self.pasting and relevant_structural_key(sequence):
                        self.emit(sequence)
                        self.pending_until = 0.0
                    elif not self.pasting:
                        if re.fullmatch(rb"\x1b\[92;5(?::1)?u", sequence):
                            self.emit(sequence)
                            self.pending_until = time.monotonic() + 3
                        elif self.pending_until > time.monotonic() and sequence in (
                            b"\x1b[Z", b"\x1b[9u", b"\x1b[9;1u", b"\x1b[9;2u",
                        ):
                            self.emit(sequence)
                            self.pending_until = 0.0
                        else:
                            self.pending_until = 0.0
                continue
            if byte == 0x1B:
                self.escape.append(byte)
                continue
            if self.pasting:
                continue
            if byte == 0x1C:
                self.emit(bytes([byte]))
                self.pending_until = time.monotonic() + 3
            elif self.pending_until > time.monotonic() and relevant_followup(byte):
                # Only WIDE can decide whether a printable followup is a command
                # or private modal text. Its decoded event stream makes that decision.
                if byte < 0x20:
                    self.emit(bytes([byte]))
                self.pending_until = 0.0
            else:
                self.pending_until = 0.0

    def close(self) -> None:
        if self.dropped:
            print(f"Raw diagnostic datagrams dropped: {self.dropped}", file=sys.stderr)


def main() -> int:
    if len(sys.argv) < 3:
        raise SystemExit(
            "usage: pane_navigation_diagnostic.py TERMINAL_BINARY LOG_FILE [PROJECT]"
        )
    binary = pathlib.Path(sys.argv[1]).resolve()
    log_path = pathlib.Path(sys.argv[2]).expanduser().resolve()
    if not binary.is_file():
        raise SystemExit(f"WIDE terminal executable not found: {binary}")
    original_terminal = termios.tcgetattr(sys.stdin.fileno())
    child_pid = 0
    master_fd = -1
    capture = None
    child_status = 1
    raw_sender, raw_receiver = socket.socketpair(type=socket.SOCK_DGRAM)
    raw_sender.setblocking(False)
    raw_receiver.set_inheritable(True)

    def forward_signal(signum: int, _frame: object) -> None:
        if child_pid:
            try:
                os.kill(child_pid, signum)
            except ProcessLookupError:
                pass

    def resize_child() -> None:
        if master_fd >= 0:
            fcntl.ioctl(master_fd, termios.TIOCSWINSZ, size)

    try:
        tty.setraw(sys.stdin.fileno(), termios.TCSANOW)
        size = fcntl.ioctl(sys.stdin.fileno(), termios.TIOCGWINSZ, b"\0" * 8)
        child_pid, master_fd = pty.fork()
        if child_pid == 0:
            environment = os.environ.copy()
            environment["WIDE_DEBUG_LOG_DIR"] = str(log_path.parent)
            raw_sender.close()
            environment["WIDE_DEBUG_RAW_FD"] = str(raw_receiver.fileno())
            os.execve(str(binary), [str(binary), "--debug", *sys.argv[3:]], environment)
        raw_receiver.close()
        capture = RawCapture(raw_sender)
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
                capture.feed(data)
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
        if capture is not None:
            capture.close()
        raw_sender.close()
        raw_receiver.close()
    print(f"\nDiagnostic session directory: {log_path.parent}", file=sys.stderr)
    return child_status


if __name__ == "__main__":
    raise SystemExit(main())
