#!/usr/bin/env python3
"""Generate clean synthetic UAT projects using the production CLI."""

import argparse
import json
import pathlib
import subprocess


def run(cli: pathlib.Path, *arguments: str) -> str:
    result = subprocess.run(
        [str(cli), *arguments], check=True, text=True, capture_output=True
    )
    return result.stdout.strip()


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--cli", required=True, type=pathlib.Path)
    parser.add_argument("--output", required=True, type=pathlib.Path)
    args = parser.parse_args()
    cli = args.cli.resolve()
    root = args.output.resolve()
    root.mkdir(parents=True, exist_ok=True)
    source = pathlib.Path(__file__).with_name("uat-fixtures") / "samples.json"
    samples = json.loads(source.read_text(encoding="utf-8"))

    fiction = samples["fiction"]
    project = root / fiction["directory"]
    run(cli, "create-kind", str(project), "fiction", fiction["title"])
    chapter = run(cli, "chapter", str(project), fiction["chapter"])
    scene = run(cli, "scene", str(project), chapter, fiction["scene"])
    run(cli, "write", str(project), scene, fiction["text"])

    nonfiction = samples["nonfiction"]
    project = root / nonfiction["directory"]
    run(cli, "create-kind", str(project), "nonfiction", nonfiction["title"])
    chapter = run(cli, "chapter", str(project), nonfiction["chapter"])
    content = run(
        cli, "content", str(project), "chapter", chapter, "Chapter text"
    )
    run(cli, "write-content", str(project), content, nonfiction["text"])

    # CLI operations have exited before this point; remove the transient flock
    # inode so the packaged source starts with no stale lock marker.
    for project in root.iterdir():
        (project / ".writers-ide" / "wide-project.lock").unlink(missing_ok=True)
    if len(list(root.iterdir())) != 2:
        raise SystemExit("Synthetic UAT fixture generation did not produce two projects")
    print(f"Generated two synthetic sample projects in {root}")


if __name__ == "__main__":
    main()
