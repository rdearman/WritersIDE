"""Versioned JSON persistence with atomic, failure-safe writes.

Save protocol (specification §14):

1. Serialise the project to JSON.
2. Write to a temporary sibling file in the same directory.
3. ``os.replace`` to atomically swap into place (same filesystem).
4. On any failure, the previous valid file is preserved and the error reported.

Unsupported/malformed versions raise with a diagnostic; the file is never
overwritten on a failed load.
"""

from __future__ import annotations

import json
import os
import tempfile
from pathlib import Path
from typing import Any

from ..models.errors import ValidationError
from ..models.project import Project

SUPPORTED_FORMAT_VERSIONS = {"1"}


def _read_json(path: Path) -> dict[str, Any]:
    try:
        text = path.read_text(encoding="utf-8")
    except UnicodeDecodeError as exc:
        raise ValidationError(f"{path}: file is not valid UTF-8") from exc
    except OSError as exc:
        raise ValidationError(f"{path}: could not be read ({exc})") from exc
    try:
        data = json.loads(text)
    except json.JSONDecodeError as exc:
        raise ValidationError(f"{path}: malformed JSON at line {exc.lineno}") from exc
    if not isinstance(data, dict):
        raise ValidationError(f"{path}: project document must be a JSON object")
    return data


class ProjectStore:
    """Load and save Project documents with atomic writes."""

    def load(self, path: str | Path) -> Project:
        path = Path(path)
        data = _read_json(path)
        version = str(data.get("format_version", "1"))
        if version not in SUPPORTED_FORMAT_VERSIONS:
            raise ValidationError(
                f"{path}: unsupported format_version {version!r}; "
                f"supported: {sorted(SUPPORTED_FORMAT_VERSIONS)}")
        try:
            return Project.from_dict(data)
        except ValidationError as exc:
            raise ValidationError(f"{path}: {exc.detail}") from exc

    def loads(self, text: str) -> Project:
        data = json.loads(text)
        if not isinstance(data, dict):
            raise ValidationError("project document must be a JSON object")
        version = str(data.get("format_version", "1"))
        if version not in SUPPORTED_FORMAT_VERSIONS:
            raise ValidationError(
                f"unsupported format_version {version!r}")
        return Project.from_dict(data)

    def save(self, project: Project, path: str | Path) -> None:
        """Atomically save the project. Never overwrites on failure."""
        path = Path(path)
        directory = path.parent
        if not directory.exists():
            raise ValidationError(f"save directory {str(directory)!r} does not exist")
        payload = json.dumps(
            project.to_dict(), ensure_ascii=False, indent=2, sort_keys=True)
        # Write to a temp sibling then atomically replace.
        fd, tmp_name = tempfile.mkstemp(
            prefix=f".{path.name}.", suffix=".tmp", dir=str(directory))
        try:
            with os.fdopen(fd, "w", encoding="utf-8") as handle:
                handle.write(payload)
                handle.flush()
                os.fsync(handle.fileno())
            os.replace(tmp_name, path)
        except Exception:
            # Clean up the temp file and re-raise; the previous valid file is intact.
            try:
                os.unlink(tmp_name)
            except OSError:
                pass
            raise

    def dumps(self, project: Project) -> str:
        return json.dumps(project.to_dict(), ensure_ascii=False, indent=2, sort_keys=True)
