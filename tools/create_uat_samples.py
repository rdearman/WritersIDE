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

    # Use the two configured root names rather than every project.toml below
    # the output directory. Project setup may leave pre-upgrade snapshots here;
    # those are disposable migration artefacts, not UAT samples.
    expected_names = [fiction["directory"], nonfiction["directory"]]
    projects = [root / name for name in expected_names]
    if any(not project.is_dir() or not (project / "project.toml").is_file()
           for project in projects):
        discovered = ", ".join(
            project.name for project in projects
            if project.is_dir() and (project / "project.toml").is_file()
        ) or "none"
        entries = ", ".join(sorted(entry.name for entry in root.iterdir())) or "none"
        raise SystemExit(
            f"Expected both configured synthetic project roots, found "
            f"({discovered}); output entries: {entries}"
        )

    (root / ".wide-uat-projects.json").write_text(
        json.dumps(expected_names, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )

    # CLI operations have exited before this point; remove the transient flock
    # inode so the packaged source starts with no stale lock marker.
    for project in projects:
        (project / ".writers-ide" / "wide-project.lock").unlink(missing_ok=True)
    print(f"Generated two synthetic sample projects in {root}: "
          f"{', '.join(project.name for project in projects)}")


if __name__ == "__main__":
    main()
