"""P1-15: CLI generation, alternatives, import, schema validate; exit codes; JSON stdout."""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

import pytest

from character_generator.bootstrap import default_base_dir


def _run(args, cwd=None):
    return subprocess.run(
        [sys.executable, "-m", "character_generator.cli", *args],
        capture_output=True, text=True, cwd=cwd)


def test_generate_json_stdout():
    result = _run(["generate", "--depth", "basic", "--seed", "1", "--format", "json"])
    assert result.returncode == 0, result.stderr
    data = json.loads(result.stdout)
    assert "fields" in data
    assert "full_name" in data["fields"]


def test_generate_batch_count():
    result = _run(["generate", "--count", "5", "--depth", "basic", "--format", "json"])
    assert result.returncode == 0, result.stderr
    data = json.loads(result.stdout)
    assert len(data) == 5


def test_generate_reproducible_across_processes():
    args = ["generate", "--depth", "basic", "--seed", "12345", "--format", "json"]
    r1 = _run(args)
    r2 = _run(args)
    d1 = json.loads(r1.stdout)
    d2 = json.loads(r2.stdout)
    # Generated field values must be identical; entity UUIDs are independent.
    assert d1["fields"] == d2["fields"]
    assert d1["seed"] == d2["seed"] == 12345


def test_alternatives_cli():
    result = _run(["alternatives", "--attribute", "occupation", "--count", "5", "--format", "json"])
    assert result.returncode == 0, result.stderr
    data = json.loads(result.stdout)
    assert data["attribute"] == "occupation"
    assert len(data["alternatives"]) >= 1


def test_schema_validate_cli():
    result = _run(["schema", "validate"])
    assert result.returncode == 0, result.stderr
    assert "valid" in result.stdout


def test_schema_validate_json():
    result = _run(["schema", "validate", "--json"])
    assert result.returncode == 0
    data = json.loads(result.stdout)
    assert data["valid"] is True


def test_invalid_command_exit_code():
    result = _run(["nonexistent-command"])
    assert result.returncode != 0


def test_data_import_ssa(tmp_path):
    path = tmp_path / "names.txt"
    path.write_text("Mary,F,100\nJohn,M,50\n", encoding="utf-8")
    result = _run(["data", "import", str(path), "--format", "ssa", "--json"])
    assert result.returncode == 0, result.stderr
    data = json.loads(result.stdout)
    assert data["records"] == 2


def test_json_stdout_machine_readable_only():
    result = _run(["generate", "--depth", "basic", "--format", "json"])
    # stdout must parse as JSON with no extra text.
    json.loads(result.stdout)
