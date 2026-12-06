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
    values = []
    if not path.exists():
        return values
    regular_tree(path)
    for item in sorted(path.rglob("*")):
        if item.is_file():
            digest = hashlib.sha256(item.read_bytes()).hexdigest()
            values.append((item.relative_to(path).as_posix(), digest))
    return values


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
    current = {source.name: sha_tree(source) for source in sources}
    if destination.exists():
        regular_tree(destination)
        record = destination / "PRESERVED-SHA256.json"
        try:
            saved = json.loads(record.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            raise ValueError(f"Existing preserved data has no valid verification record: {destination}") from error
        if saved != current:
            raise ValueError(f"Preserved data differs from package data; refusing deletion: {package}")
        return
    preserved_root.mkdir(parents=True, exist_ok=True)
    staging = pathlib.Path(tempfile.mkdtemp(prefix=f".{package.name}.", dir=preserved_root))
    try:
        for source in sources:
            shutil.copytree(source, staging / source.name, symlinks=True)
        copied = {source.name: sha_tree(staging / source.name) for source in sources}
        if copied != current:
            raise ValueError(f"Preserved copy checksum mismatch for {package}")
        (staging / "PRESERVED-SHA256.json").write_text(
            json.dumps(current, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        os.replace(staging, destination)
    finally:
        if staging.exists():
            shutil.rmtree(staging)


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
        preserve_mutable_data(preserved_root, package)
        if package.parent != root or package.is_symlink() or package.resolve(strict=True).parent != root:
            raise ValueError(f"Package path changed during retention; refusing deletion: {package}")
        regular_tree(package)
        shutil.rmtree(package)
        print(f"Removed old managed package after verified data preservation: {package.name}")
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
                           ("existing", cmd_existing)):
        command = sub.add_parser(name)
        if name in ("next", "retain", "list", "verify", "latest", "existing"):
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
