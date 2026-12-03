#!/usr/bin/env python3
"""Exercise accepted pane keyboard navigation against a packaged executable."""

import pathlib
import subprocess
import sys
import tempfile


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: regress_uat_panes.py BUNDLE_DIRECTORY")
    bundle = pathlib.Path(sys.argv[1]).resolve()
    root = pathlib.Path(__file__).resolve().parents[1]
    cli = bundle / "bin/writers-ide"
    terminal = bundle / "bin/writers-ide-terminal"
    harness = root / "apps/terminal/tests/pty_smoke.py"

    def run(*args: str) -> str:
        return subprocess.run(
            args, check=True, text=True, capture_output=True, timeout=180
        ).stdout.strip()

    with tempfile.TemporaryDirectory(prefix="wide-uat-pane-regression-") as directory:
        work = pathlib.Path(directory)
        project = work / "Prefix Regression"
        home = work / "home"
        run(str(cli), "create", str(project), "Prefix Regression")
        chapter = run(str(cli), "chapter", str(project), "Chapter One")
        scene = run(str(cli), "scene", str(project), chapter, "Arrival")
        run(str(cli), "write", str(project), scene, "RELEASE-MANUSCRIPT")
        for mode in ("prefix-release-create", "prefix-release-restore"):
            result = subprocess.run(
                ["python3", str(harness), str(terminal), str(project), str(home), mode],
                text=True,
                capture_output=True,
                timeout=180,
            )
            if result.returncode:
                raise SystemExit(
                    f"Packaged pane regression failed ({mode}):\n"
                    f"{result.stdout}\n{result.stderr}"
                )
            print(result.stdout.strip(), flush=True)


if __name__ == "__main__":
    main()
