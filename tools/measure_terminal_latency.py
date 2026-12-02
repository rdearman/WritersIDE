#!/usr/bin/env python3
"""Measure release-build edit and navigation latency through a real Linux PTY."""

import argparse
import json
import os
import pathlib
import subprocess
import sys
import tempfile


ROOT = pathlib.Path(__file__).resolve().parents[1]
PTY_HARNESS = ROOT / "apps/terminal/tests/pty_smoke.py"


def run_checked(command, *, environment=None):
    return subprocess.run(
        [str(argument) for argument in command],
        check=True,
        capture_output=True,
        text=True,
        env=environment,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--terminal",
        type=pathlib.Path,
        default=ROOT / "target/release/writers-ide-terminal",
        help="production terminal executable (default: target/release/writers-ide-terminal)",
    )
    parser.add_argument(
        "--cli",
        type=pathlib.Path,
        default=ROOT / "target/release/writers-ide",
        help="release CLI used to build the synthetic fixture",
    )
    parser.add_argument(
        "--characters",
        type=int,
        default=60_000,
        help="synthetic scene filler characters (must remain below 100000)",
    )
    args = parser.parse_args()
    if not 1 <= args.characters <= 100_000:
        parser.error("--characters must be between 1 and 100000")
    for executable in (args.terminal, args.cli):
        if not executable.is_file() or not os.access(executable, os.X_OK):
            parser.error(f"release executable is missing or not executable: {executable}")

    with tempfile.TemporaryDirectory(prefix="wide-latency-") as directory:
        root = pathlib.Path(directory)
        project = root / "Synthetic Book"
        home = root / "isolated-home"
        home.mkdir()
        run_checked([args.cli, "create", project, "Synthetic Book"])
        chapter_id = run_checked([args.cli, "chapter", project, "Performance"]).stdout.strip()
        scene_id = run_checked(
            [args.cli, "scene", project, chapter_id, "Long Synthetic Scene"]
        ).stdout.strip()
        text = "PERFBASELINE " + ("a" * args.characters)
        run_checked([args.cli, "write", project, scene_id, text])

        environment = os.environ.copy()
        environment["WIDE_PTY_LATENCY_TEXT_BYTES"] = str(len(text.encode("utf-8")))
        result = subprocess.run(
            [
                sys.executable,
                str(PTY_HARNESS),
                str(args.terminal),
                str(project),
                str(home),
                "latency-probe",
            ],
            capture_output=True,
            text=True,
            env=environment,
            timeout=180,
        )
        if result.returncode:
            sys.stderr.write(result.stdout)
            sys.stderr.write(result.stderr)
            return result.returncode
        measurement = json.loads(result.stdout.strip().splitlines()[-1])

    distributions = [
        measurement["editing_input_to_visible_output"],
        measurement["navigation_event_to_render"],
    ]
    targets = {
        "p95_under_50ms": all(result["p95_us"] <= 50_000 for result in distributions),
        "max_under_200ms": all(result["max_us"] <= 200_000 for result in distributions),
    }
    measurement["targets"] = targets
    print(json.dumps(measurement, indent=2, sort_keys=True))
    return 0 if all(targets.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
