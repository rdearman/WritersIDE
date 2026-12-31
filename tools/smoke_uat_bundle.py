#!/usr/bin/env python3
"""Launch an isolated UAT bundle, open its sample, and exit through the UI."""

import importlib.util
import pathlib
import pty
import select
import signal
import struct
import fcntl
import json
import os
import sys
import termios
import time


def configured_sample_projects(bundle: pathlib.Path, samples: dict) -> list[pathlib.Path]:
    """Select the two named fixtures, ignoring generated backup snapshots."""
    projects = [bundle / "data/projects" / sample["directory"] for sample in samples.values()]
    missing = [project.name for project in projects if not (project / "project.toml").is_file()]
    if missing:
        raise SystemExit(f"UAT smoke: configured sample project(s) missing: {', '.join(missing)}")
    return projects


def stop_child(pid: int) -> None:
    try:
        os.kill(pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        waited, _ = os.waitpid(pid, os.WNOHANG)
        if waited == pid:
            return
        time.sleep(0.05)
    os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: smoke_uat_bundle.py BUNDLE_DIRECTORY")
    bundle = pathlib.Path(sys.argv[1]).resolve()
    source_root = pathlib.Path(__file__).resolve().parents[1]
    smoke_path = source_root / "apps/terminal/tests/pty_smoke.py"
    spec = importlib.util.spec_from_file_location("wide_pty_smoke", smoke_path)
    if spec is None or spec.loader is None:
        raise SystemExit(f"Cannot load terminal snapshot helper: {smoke_path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)

    samples = json.loads(
        (source_root / "tools/uat-fixtures/samples.json").read_text(encoding="utf-8")
    )
    projects = configured_sample_projects(bundle, samples)
    fixture = samples["fiction"]
    expected_open_content = fixture["chapter"]

    # Debug uses the production shell, not a separate keyboard event loop.
    diagnostic_pid, diagnostic_fd = pty.fork()
    if diagnostic_pid == 0:
        os.environ["TERM"] = "xterm-256color"
        launcher = str(bundle / "run.sh")
        os.execv(launcher, [launcher, "--debug", str(projects[0])])
    fcntl.ioctl(diagnostic_fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 150, 0, 0))
    diagnostic_output = bytearray()
    diagnostic_reaped = False
    try:
        # A clean release build has no warm project or filesystem cache. On
        # cold starts the application can announce its log before the
        # diagnostic pane has completed its first draw, especially on slower
        # shared hosts. Keep checking for the actual pane title rather than
        # accepting the startup banner alone.
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline and b"Diagnostics" not in diagnostic_output:
            ready, _, _ = select.select([diagnostic_fd], [], [], 0.1)
            if ready:
                diagnostic_output.extend(os.read(diagnostic_fd, 65536))
        if b"DEBUG ACTIVE" not in diagnostic_output or b"Diagnostics" not in diagnostic_output:
            raise AssertionError(
                "launcher did not activate the diagnostic sidebar: "
                + repr(bytes(diagnostic_output[-1000:]))
            )
        os.write(diagnostic_fd, b"\x11")
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline and b"completed segments are compressed" not in diagnostic_output:
            ready, _, _ = select.select([diagnostic_fd], [], [], 0.1)
            if ready:
                try:
                    diagnostic_output.extend(os.read(diagnostic_fd, 65536))
                except OSError:
                    break
        if b"completed segments are compressed" not in diagnostic_output:
            raise AssertionError("debug session did not flush and exit on Ctrl+Q")
        waited, status = os.waitpid(diagnostic_pid, 0)
        diagnostic_reaped = True
        if waited != diagnostic_pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
            raise AssertionError(f"input diagnostic did not exit cleanly (wait status {status})")
        print("UAT diagnostic launcher smoke passed: --debug → production sidebar → Ctrl+Q → compressed log")
    finally:
        if not diagnostic_reaped:
            stop_child(diagnostic_pid)
        os.close(diagnostic_fd)

    pid, fd = pty.fork()
    if pid == 0:
        os.environ["TERM"] = "xterm-256color"
        os.execv(str(bundle / "run.sh"), [str(bundle / "run.sh")])

    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 28, 100, 0, 0))
    captured = bytearray()
    reaped = False

    def pump(timeout: float) -> bool:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            ready, _, _ = select.select([fd], [], [], min(0.1, deadline - time.monotonic()))
            if ready:
                try:
                    chunk = os.read(fd, 65536)
                except OSError:
                    return False
                if not chunk:
                    return False
                captured.extend(chunk)
                if len(captured) > 4_000_000:
                    del captured[:-2_000_000]
        return True

    def screen() -> list[str]:
        return module.terminal_snapshot(bytes(captured), 28, 100)

    try:
        chooser_deadline = time.monotonic() + 30
        while time.monotonic() < chooser_deadline:
            if not pump(0.2):
                raise AssertionError("application exited before showing the startup chooser")
            if any("Resume Last Project" in line for line in screen()):
                break
        else:
            raise AssertionError(
                "startup chooser not visible within 30 seconds: "
                f"{screen()!r}; captured {len(captured)} terminal bytes"
            )
        os.write(fd, b"\r")
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            if not pump(0.15):
                raise AssertionError("application exited before opening the bundled sample")
            if any(expected_open_content in line for line in screen()):
                break
        else:
            raise AssertionError(
                f"sample chapter {expected_open_content!r} not visible after resume: {screen()!r}"
            )

        os.write(fd, b"\x11")  # Ctrl+Q, the normal application quit command.
        if pump(10):
            raise AssertionError(f"application did not exit after Ctrl+Q; screen: {screen()!r}")
        waited, status = os.waitpid(pid, 0)
        reaped = True
        if waited != pid or not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
            raise AssertionError(f"application did not exit cleanly (wait status {status})")
        print(
            f"UAT PTY smoke passed: chooser → {projects[0].name} / "
            f"{expected_open_content} → clean Ctrl+Q exit"
        )
    finally:
        if not reaped:
            stop_child(pid)
        os.close(fd)


if __name__ == "__main__":
    main()
