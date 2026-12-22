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

    # Count actual project roots rather than every directory entry. The CLI
    # may create auxiliary files in this disposable output root; those are not
    # samples and must not be copied into the UAT bundle.
    projects = sorted(
        entry for entry in root.iterdir()
        if entry.is_dir() and (entry / "project.toml").is_file()
    )
    if len(projects) != 2:
        discovered = ", ".join(project.name for project in projects) or "none"
        entries = ", ".join(sorted(entry.name for entry in root.iterdir())) or "none"
        raise SystemExit(
            f"Expected two synthetic project roots, found {len(projects)} "
            f"({discovered}); output entries: {entries}"
        )

    # CLI operations have exited before this point; remove the transient flock
    # inode so the packaged source starts with no stale lock marker.
    for project in projects:
        (project / ".writers-ide" / "wide-project.lock").unlink(missing_ok=True)
    print(f"Generated two synthetic sample projects in {root}: "
          f"{', '.join(project.name for project in projects)}")


if __name__ == "__main__":
    main()
