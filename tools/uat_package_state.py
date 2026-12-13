#!/usr/bin/env python3
"""Safe version state, evidence inspection and retention for managed UATs."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import sqlite3
import tomllib

NAME = re.compile(r"^alpha-uat-([0-9]+)-([0-9a-f]{7})$")


def state_path(root: pathlib.Path) -> pathlib.Path:
    override = os.environ.get("WIDE_UAT_STATE_FILE")
    if override:
        path = pathlib.Path(override).expanduser().absolute()
        if path.is_symlink():
            raise ValueError(f"Durable UAT state must not be a symlink: {path}")
        return path
    path = root / ".wide-uat-state.json"
    if path.is_symlink():
        raise ValueError(f"Durable UAT state must not be a symlink: {path}")
    return path


def load_state(path: pathlib.Path) -> dict:
    if not path.exists():
        return {"last_successful_version": 0, "outputs": {}}
    value = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict) or not isinstance(value.get("managed_packages", []), list):
        raise ValueError(f"Invalid UAT state file: {path}")
    return value


def output_state(state: dict, root: pathlib.Path) -> dict:
    outputs = state.setdefault("outputs", {})
    if not isinstance(outputs, dict):
        raise ValueError("Invalid output-root registry in durable UAT state")
    value = outputs.setdefault(str(root), {"managed_packages": []})
    if not isinstance(value, dict) or not isinstance(value.get("managed_packages", []), list):
        raise ValueError(f"Invalid UAT package state for output root: {root}")
    return value


def write_state(path: pathlib.Path, value: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(prefix=f".{path.name}.", dir=path.parent)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as stream:
            json.dump(value, stream, indent=2, sort_keys=True)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, path)
        directory = os.open(path.parent, os.O_RDONLY | getattr(os, "O_DIRECTORY", 0))
        try:
            os.fsync(directory)
        finally:
            os.close(directory)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)


def package_roots(root_arg: str) -> tuple[pathlib.Path, pathlib.Path]:
    root = pathlib.Path(root_arg).absolute()
    if root.is_symlink():
        raise ValueError(f"UAT output root must not be a symlink: {root}")
    root.mkdir(parents=True, exist_ok=True)
    root = root.resolve(strict=True)
    if root == pathlib.Path("/") or root == pathlib.Path.home().resolve():
        raise ValueError(f"Refusing unsafe UAT output root: {root}")
    preserved = root / "preserved-uat-data"
    if preserved.exists() and preserved.is_symlink():
        raise ValueError(f"Preserved-data directory must not be a symlink: {preserved}")
    return root, preserved


def regular_tree(path: pathlib.Path) -> None:
    if path.is_symlink() or not path.is_dir():
        raise ValueError(f"Expected a real directory, found unsafe path: {path}")
    for current, dirs, files in os.walk(path, followlinks=False):
        for name in dirs + files:
            item = pathlib.Path(current) / name
            if item.is_symlink():
                raise ValueError(f"Refusing package containing a symbolic link: {item}")


def sha_tree(path: pathlib.Path) -> list[tuple[str, str]]:
    # The staged preservation copy intentionally omits disposable caches and
    # SQLite shared-memory files. Verify it with the exact same inventory used
    # to classify the source instead of hashing files filtered_copy omits.
    return filtered_sha_tree(path)


def filtered_copy(source: pathlib.Path, destination: pathlib.Path) -> None:
    """Copy author data while excluding known disposable caches and binaries."""
    for current, dirs, files in os.walk(source, followlinks=False):
        current_path = pathlib.Path(current)
        relative = current_path.relative_to(source)
        if source.name == "data" and relative == pathlib.Path("projects"):
            dirs[:] = [name for name in dirs if name != ".cache"]
        elif source.name == "preferences" and relative == pathlib.Path("config"):
            dirs[:] = [name for name in dirs if name != "libreoffice"]
        target_dir = destination / relative
        target_dir.mkdir(parents=True, exist_ok=True)
        for name in files:
            item = current_path / name
            if item.is_symlink():
                raise ValueError(f"Refusing preserved author data symlink: {item}")
            # Shared-memory files are disposable; WAL files are retained because
            # they can contain committed SQLite data not yet checkpointed.
            if name.endswith(".db-shm"):
                continue
            shutil.copy2(item, target_dir / name)


def filtered_sha_tree(path: pathlib.Path) -> list[tuple[str, str]]:
    values = []
    for current, dirs, files in os.walk(path, followlinks=False):
        current_path = pathlib.Path(current)
        relative = current_path.relative_to(path)
        if path.name == "data" and relative == pathlib.Path("projects"):
            dirs[:] = [name for name in dirs if name != ".cache"]
        elif path.name == "preferences" and relative == pathlib.Path("config"):
            dirs[:] = [name for name in dirs if name != "libreoffice"]
        for name in files:
            if name.endswith(".db-shm"):
                continue
            item = current_path / name
            if item.is_symlink():
                raise ValueError(f"Refusing preserved author data symlink: {item}")
            values.append((item.relative_to(path).as_posix(), hashlib.sha256(item.read_bytes()).hexdigest()))
    return sorted(values)


def verified_bundle(root: pathlib.Path, name: str) -> tuple[pathlib.Path, int, str]:
    match = NAME.fullmatch(name)
    if not match:
        raise ValueError(f"Unrecognised UAT package name: {name}")
    path = root / name
    if path.parent != root or path.is_symlink():
        raise ValueError(f"Unsafe UAT package path: {path}")
    regular_tree(path)
    manifest = path / "BUILD-MANIFEST.md"
    checksums = path / "SHA256SUMS"
    if not manifest.is_file() or manifest.is_symlink() or not checksums.is_file() or checksums.is_symlink():
        raise ValueError(f"Package is incomplete and not eligible for management: {path}")
    text = manifest.read_text(encoding="utf-8")
    source = re.search(r"^- Frozen source commit: ([0-9a-f]{40})$", text, re.M)
    version = re.search(r"^# Alpha UAT (\d+) — build manifest$", text, re.M)
    if not source or not version or source.group(1)[:7] != match.group(2) or int(version.group(1)) != int(match.group(1)):
        raise ValueError(f"Package name and manifest do not agree: {path}")
    result = subprocess.run(["sha256sum", "--check", "--quiet", str(checksums)], cwd=path,
                            text=True, capture_output=True, check=False)
    if result.returncode:
        raise ValueError(f"Immutable package checksum validation failed: {path}: {result.stderr.strip()}")
    return path, int(match.group(1)), source.group(1)


def preserve_mutable_data(preserved_root: pathlib.Path, package: pathlib.Path) -> None:
    destination = preserved_root / package.name
    if destination.exists() and destination.is_symlink():
        raise ValueError(f"Preservation destination is a symlink: {destination}")
    sources = [package / item for item in ("data", "preferences") if (package / item).exists()]
    for source in sources:
        regular_tree(source)
    data = package / "data"
    projects = data / "projects"
    if data in sources and projects.exists() and pristine_sample_projects(projects):
        # These are unmodified, reproducible fixtures, not author projects.
        sources.remove(data)
    if not sources:
        return
    current = {source.name: filtered_sha_tree(source) for source in sources}
    if destination.exists():
        regular_tree(destination)
        record = destination / "PRESERVED-SHA256.json"
        try:
            saved = json.loads(record.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            raise ValueError(f"Existing preserved data has no valid verification record: {destination}") from error
        if saved == current:
            return
        # Preserve a changed package state as a second immutable snapshot. Do
        # not overwrite the earlier author copy and do not block cleanup when
        # both versions can be independently verified.
        fingerprint = hashlib.sha256(
            json.dumps(current, sort_keys=True, separators=(",", ":")).encode("utf-8")
        ).hexdigest()[:12]
        destination = preserved_root / f"{package.name}-snapshot-{fingerprint}"
        if destination.exists():
            regular_tree(destination)
            try:
                saved = json.loads(
                    (destination / "PRESERVED-SHA256.json").read_text(encoding="utf-8")
                )
            except (OSError, json.JSONDecodeError) as error:
                raise ValueError(
                    f"Existing preservation snapshot has no valid verification record: {destination}"
                ) from error
            if saved != current:
                raise ValueError(f"Preservation snapshot fingerprint collision: {destination}")
            return
    preserved_root.mkdir(parents=True, exist_ok=True)
    staging = pathlib.Path(tempfile.mkdtemp(prefix=f".{package.name}.", dir=preserved_root))
    try:
        for source in sources:
            filtered_copy(source, staging / source.name)
        copied = {source.name: sha_tree(staging / source.name) for source in sources}
        if copied != current:
            raise ValueError(f"Preserved copy checksum mismatch for {package}")
        (staging / "PRESERVED-SHA256.json").write_text(
            json.dumps(current, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        os.replace(staging, destination)
    finally:
        if staging.exists():
            shutil.rmtree(staging)


def pristine_sample_projects(projects: pathlib.Path) -> bool:
    """Return true only for the untouched committed synthetic samples."""
    fixture_file = pathlib.Path(__file__).resolve().parent / "uat-fixtures" / "samples.json"
    if not fixture_file.is_file():
        return False
    try:
        fixtures = json.loads(fixture_file.read_text(encoding="utf-8"))
        entries = [item for item in projects.iterdir() if item.name != ".cache"]
        dirs = {item.name: item for item in entries if item.is_dir() and not item.is_symlink()}
        if set(dirs) != {item["directory"] for item in fixtures.values()} or any(p.is_symlink() for p in entries):
            return False
        for fixture in fixtures.values():
            folder = dirs[fixture["directory"]]
            project_toml = tomllib.loads((folder / "project.toml").read_text(encoding="utf-8"))
            if project_toml.get("title") != fixture["title"]:
                return False
            expected_type = "fiction" if fixture.get("scene") else "nonfiction"
            with sqlite3.connect(f"file:{folder / 'story.db'}?mode=ro&immutable=1", uri=True) as db:
                db.row_factory = sqlite3.Row
                if db.execute("PRAGMA integrity_check").fetchone()[0] != "ok":
                    return False
                project = dict(db.execute("SELECT * FROM project").fetchone())
                for column in ("id", "created_at", "updated_at"):
                    project.pop(column, None)
                expected_project = {
                    "singleton": 1, "title": fixture["title"], "author": "", "genre": "",
                    "synopsis": "", "target_words": None, "story_epoch_label": "Day 0",
                    "story_calendar_id": None, "settings": "{}", "book_type": expected_type,
                    "template_id": None, "language_code": "en-GB", "word_count_policy": "unicode-words",
                }
                if project != expected_project:
                    return False
                node = dict(db.execute("SELECT * FROM structural_node").fetchone())
                for column in ("id", "created_at", "updated_at"):
                    node.pop(column, None)
                if node != {
                    "parent_id": None, "kind": "chapter", "title": fixture["chapter"],
                    "position": 0, "target_words": None, "archived": 0, "synopsis": "",
                }:
                    return False
                scene_rows = [dict(row) for row in db.execute("SELECT * FROM scene")]
                for row in scene_rows:
                    for column in ("id", "created_at", "updated_at"):
                        row.pop(column, None)
                expected_scene = [{
                    "title": fixture["scene"], "synopsis": "", "status": "idea", "target_words": None,
                    "purpose": "", "goal": "", "outcome": "", "start_nominal": None, "start_lower": None,
                    "start_upper": None, "start_precision": "unknown", "end_nominal": None, "end_lower": None,
                    "end_upper": None, "end_precision": "unknown", "pov_character_id": None,
                    "start_location_id": None, "end_location_id": None, "archived": 0,
                    "language_code": None, "word_count_policy": None, "status_before_archive": None,
                }] if fixture.get("scene") else []
                if scene_rows != expected_scene:
                    return False
                statuses = [tuple(row) for row in db.execute(
                    "SELECT status_code, label, position, enabled FROM project_scene_status ORDER BY position"
                )]
                if statuses != [
                    ("idea", "Not Started", 0, 1), ("outlined", "Outlined", 1, 1),
                    ("ready_to_draft", "Ready to Draft", 2, 1), ("drafting", "First Draft", 3, 1),
                    ("draft_complete", "Draft Complete", 4, 1), ("revising", "Second Draft", 5, 1),
                    ("complete", "Final Draft", 6, 1),
                ]:
                    return False
                allowed = {"project", "structural_node", "scene", "scene_content", "scene_placement",
                           "content_unit", "content_unit_search_content",
                           "project_scene_status", "scene_search_content", "project_search_content",
                           "schema_migrations"}
                for (table,) in db.execute("SELECT name FROM sqlite_master WHERE type='table'"):
                    if table.startswith("sqlite_") or "_fts" in table or table in allowed:
                        continue
                    if db.execute(f'SELECT count(*) FROM "{table}"').fetchone()[0]:
                        return False
                content_rows = [tuple(row) for row in db.execute(
                    "SELECT scene_id, relative_path, byte_length FROM scene_content"
                )]
                if len(content_rows) != (1 if fixture.get("scene") else 0):
                    return False
                for _, relative_path, byte_length in content_rows:
                    content_path = (folder / relative_path).resolve()
                    if folder.resolve() not in content_path.parents:
                        return False
                    content = content_path.read_text(encoding="utf-8")
                    if content != fixture["text"] or len(content.encode("utf-8")) != byte_length:
                        return False
                content_units = [tuple(row) for row in db.execute(
                    "SELECT id, kind, title, parent_node_id, position, target_words, relative_path, "
                    "byte_length, archived, language_code FROM content_unit"
                )]
                if fixture.get("scene"):
                    if content_units:
                        return False
                else:
                    node_id = db.execute("SELECT id FROM structural_node").fetchone()[0]
                    if len(content_units) != 1:
                        return False
                    unit = content_units[0]
                    if (unit[1], unit[2], unit[3], unit[4], unit[5], unit[7], unit[8], unit[9]) != (
                        "chapter_body", "Chapter text", node_id, 0, None,
                        len(fixture["text"].encode("utf-8")), 0, None
                    ):
                        return False
                    relative_path = unit[6]
                    content_path = (folder / relative_path).resolve()
                    if folder.resolve() not in content_path.parents:
                        return False
                    if content_path.read_text(encoding="utf-8") != fixture["text"]:
                        return False
                placement = [tuple(row) for row in db.execute("SELECT position FROM scene_placement")]
                if placement != ([(0,)] if fixture.get("scene") else []):
                    return False
        return True
    except (OSError, ValueError, KeyError, TypeError, sqlite3.Error):
        return False


def in_use(path: pathlib.Path) -> bool:
    target = str(path.resolve())
    proc = pathlib.Path("/proc")
    if not proc.is_dir():
        return False
    for entry in proc.iterdir():
        if not entry.name.isdigit():
            continue
        try:
            cmdline = (entry / "cmdline").read_bytes().replace(b"\0", b" ").decode(errors="ignore")
        except (OSError, PermissionError):
            continue
        if target in cmdline and int(entry.name) != os.getpid():
            return True
    return False


def disposable_incomplete_bundle(path: pathlib.Path) -> bool:
    """Recognise only the known cache-only Alpha 89 style of stale bundle."""
    regular_tree(path)
    files = [item.relative_to(path).as_posix() for item in path.rglob("*") if item.is_file()]
    return bool(files) and all(name.startswith("preferences/config/libreoffice/") for name in files)


def cmd_next(args: argparse.Namespace) -> int:
    root, _ = package_roots(args.root)
    state = load_state(state_path(root))
    highest = int(state.get("last_successful_version", 0))
    for child in root.iterdir():
        match = NAME.fullmatch(child.name)
        if match and child.is_dir() and not child.is_symlink():
            highest = max(highest, int(match.group(1)))
    print(highest + 1)
    return 0


def cmd_record(args: argparse.Namespace) -> int:
    root, _ = package_roots(args.root)
    path, number, commit = verified_bundle(root, args.name)
    state_file = state_path(root)
    state = load_state(state_file)
    state["last_successful_version"] = max(int(state.get("last_successful_version", 0)), number)
    local = output_state(state, root)
    local["last_packaged_at_utc"] = args.timestamp
    local["last_packaged_revision"] = commit
    local["last_package"] = path.name
    managed = set(local.get("managed_packages", []))
    managed.add(path.name)
    local["managed_packages"] = sorted(
        managed, key=lambda value: int(NAME.fullmatch(value).group(1)))
    write_state(state_file, state)
    print(f"Recorded verified Alpha UAT {number} from {commit}")
    return 0


def cmd_adopt(args: argparse.Namespace) -> int:
    """Register only complete bundles matching our exact historical manifest format."""
    root, _ = package_roots(args.root)
    state_file = state_path(root)
    state = load_state(state_file)
    local = output_state(state, root)
    managed = set(local.get("managed_packages", []))
    adopted = []
    for child in root.iterdir():
        if not NAME.fullmatch(child.name) or not child.is_dir() or child.is_symlink():
            continue
        try:
            verified_bundle(root, child.name)
        except (OSError, ValueError) as error:
            print(f"Leaving unverified package unmanaged: {child.name}: {error}", file=sys.stderr)
            continue
        managed.add(child.name)
        adopted.append(child.name)
    local["managed_packages"] = sorted(
        managed, key=lambda value: int(NAME.fullmatch(value).group(1)))
    write_state(state_file, state)
    print("Managed verified packages: " + (", ".join(adopted) if adopted else "none"))
    return 0


def cmd_retain(args: argparse.Namespace) -> int:
    root, preserved_root = package_roots(args.root)
    state_file = state_path(root)
    state = load_state(state_file)
    local = output_state(state, root)
    managed = []
    deferred = []
    for name in local.get("managed_packages", []):
        match = NAME.fullmatch(name) if isinstance(name, str) else None
        if not match:
            raise ValueError(f"Invalid managed package entry in state: {name!r}")
        path = root / name
        if not os.path.lexists(path):
            deferred.append(f"{name} (registered path is missing; state left unchanged)")
            continue
        if path.is_symlink():
            deferred.append(f"{name} (unsafe symbolic link; left untouched)")
            continue
        try:
            path, number, _ = verified_bundle(root, name)
        except ValueError as error:
            if "Package is incomplete and not eligible for management" in str(error):
                deferred.append(f"{name} (incomplete bundle; left untouched)")
                continue
            raise
        managed.append((number, path))
    managed.sort(key=lambda pair: pair[0], reverse=True)
    for _, package in managed[max(0, args.keep):]:
        if in_use(package):
            deferred.append(f"{package.name} (currently in use)")
            continue
        try:
            preserve_mutable_data(preserved_root, package)
        except (OSError, ValueError) as error:
            # A concurrently changing or previously preserved author directory
            # must never make package creation look like a failed candidate,
            # nor authorize deletion. Keep the bundle registered and retry at
            # a later checkpoint after the data is stable or reconciled.
            deferred.append(
                f"{package.name} (author data preservation could not be verified; package retained: {error})"
            )
            continue
        if package.parent != root or package.is_symlink() or package.resolve(strict=True).parent != root:
            raise ValueError(f"Package path changed during retention; refusing deletion: {package}")
        regular_tree(package)
        shutil.rmtree(package)
        print(f"Removed old managed package after verified data preservation: {package.name}")
    retained = [number for number, _ in managed[:max(0, args.keep)]]
    cutoff = min(retained) if retained else None
    managed_names = set(local.get("managed_packages", []))
    if cutoff is not None:
        for child in root.iterdir():
            match = NAME.fullmatch(child.name)
            if not match or child.name in managed_names or int(match.group(1)) >= cutoff:
                continue
            if child.is_symlink() or not child.is_dir():
                deferred.append(f"{child.name} (unmanaged or unsafe path; left untouched)")
                continue
            if not disposable_incomplete_bundle(child):
                deferred.append(f"{child.name} (unverified author data; left untouched)")
                continue
            if in_use(child):
                deferred.append(f"{child.name} (currently in use)")
                continue
            if child.parent != root or child.resolve(strict=True).parent != root:
                raise ValueError(f"Stale package path changed during retention: {child}")
            shutil.rmtree(child)
            print(f"Removed inspected cache-only obsolete bundle: {child.name}")
    if deferred:
        print("Deferred UAT cleanup; missing, unsafe, incomplete, or active paths were left untouched: " + ", ".join(deferred), file=sys.stderr)
    return 0


def cmd_list(args: argparse.Namespace) -> int:
    root, _ = package_roots(args.root)
    state = load_state(state_path(root))
    local = output_state(state, root)
    managed = set(local.get("managed_packages", []))
    packages = []
    for child in root.iterdir():
        match = NAME.fullmatch(child.name)
        if match and child.is_dir() and not child.is_symlink():
            is_managed = child.name in managed
            if is_managed:
                try:
                    verified_bundle(root, child.name)
                except (OSError, ValueError):
                    is_managed = False
            packages.append((int(match.group(1)), child, is_managed))
    for number, path, is_managed in sorted(packages, reverse=True):
        suffix = "managed" if is_managed else "unmanaged/preserved"
        print(f"Alpha {number}: {path} [{suffix}]")
    print(f"Last successful version: {state.get('last_successful_version', 0)}")
    print(f"Last package: {local.get('last_packaged_at_utc', 'not recorded')} "
          f"{local.get('last_packaged_revision', '')}".rstrip())
    return 0


def cmd_verify(args: argparse.Namespace) -> int:
    root, _ = package_roots(args.root)
    path, number, commit = verified_bundle(root, args.name)
    print(f"Verified Alpha UAT {number}: {commit} ({path})")
    return 0


def cmd_latest(args: argparse.Namespace) -> int:
    root, _ = package_roots(args.root)
    candidates = []
    for child in root.iterdir():
        if NAME.fullmatch(child.name) and child.is_dir() and not child.is_symlink():
            candidates.append((int(NAME.fullmatch(child.name).group(1)), child.name))
    if not candidates:
        print(f"No Alpha UAT packages found in {root}", file=sys.stderr)
        return 1
    _, name = max(candidates)
    verified_bundle(root, name)
    print(root / name)
    return 0


def cmd_point_current(args: argparse.Namespace) -> int:
    root, _ = package_roots(args.root)
    package, _, _ = verified_bundle(root, args.name)
    link = root / "current-test"
    if os.path.lexists(link) and not link.is_symlink():
        raise ValueError(
            f"Refusing to replace existing current-test data directory: {link}. "
            "Inspect and migrate its author data before changing the reference."
        )
    if link.is_symlink():
        target = link.resolve(strict=True)
        if target.parent != root:
            raise ValueError(f"Unsafe current-test reference target: {target}")
        if not NAME.fullmatch(target.name):
            raise ValueError(f"current-test does not reference a managed Alpha package: {target}")
        verified_bundle(root, target.name)
    temporary = root / f".current-test.{os.getpid()}.tmp"
    if os.path.lexists(temporary):
        raise ValueError(f"Temporary current-test path already exists: {temporary}")
    os.symlink(package.name, temporary)
    try:
        os.replace(temporary, link)
    finally:
        if os.path.lexists(temporary):
            temporary.unlink()
    print(f"current-test now references verified package {package.name}")
    return 0


def cmd_existing(args: argparse.Namespace) -> int:
    root, _ = package_roots(args.root)
    if not re.fullmatch(r"[0-9a-f]{40}", args.commit):
        raise ValueError("Commit must be a full 40-character Git revision")
    matches = []
    for child in root.iterdir():
        if not NAME.fullmatch(child.name) or not child.is_dir() or child.is_symlink():
            continue
        try:
            path, number, commit = verified_bundle(root, child.name)
        except (OSError, ValueError):
            continue
        if commit == args.commit:
            matches.append((number, path))
    if not matches:
        return 1
    number, path = max(matches)
    print(f"Already verified: Alpha UAT {number}: {path}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    for name, function in (("next", cmd_next), ("record", cmd_record), ("adopt", cmd_adopt), ("retain", cmd_retain),
                           ("list", cmd_list), ("verify", cmd_verify), ("latest", cmd_latest),
                           ("point-current", cmd_point_current),
                           ("existing", cmd_existing)):
        command = sub.add_parser(name)
        if name in ("next", "retain", "list", "verify", "latest", "point-current", "existing"):
            command.add_argument("--root", required=True)
        if name == "record":
            command.add_argument("--root", required=True)
            command.add_argument("--name", required=True)
            command.add_argument("--timestamp", required=True)
        if name == "adopt":
            command.add_argument("--root", required=True)
        if name == "retain":
            command.add_argument("--keep", type=int, default=3)
        if name == "verify":
            command.add_argument("--name", required=True)
        if name == "point-current":
            command.add_argument("--name", required=True)
        if name == "existing":
            command.add_argument("--commit", required=True)
        command.set_defaults(function=function)
    args = parser.parse_args()
    try:
        return args.function(args)
    except (OSError, ValueError, json.JSONDecodeError, subprocess.SubprocessError) as error:
        print(f"UAT package management failed: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
