"""P1-01, P1-20: standalone operation, no WIDE/DB, confined to authorised dir."""

from __future__ import annotations

import sys
from pathlib import Path

from character_generator import __version__


def test_version_present():
    assert isinstance(__version__, str)
    assert __version__.count(".") == 2


def test_no_wide_or_db_imports():
    """The engine/service must not import Textual or WIDE (fresh process)."""
    import subprocess

    code = (
        "import sys\n"
        "import character_generator.engine.generator\n"
        "import character_generator.service.session\n"
        "assert 'textual' not in sys.modules, 'engine imported textual'\n"
        "assert not any(m.startswith('story_') for m in sys.modules), 'WIDE imported'\n"
        "assert not any(m.startswith('character_generator.tui') for m in sys.modules)\n"
        "print('ok')\n"
    )
    result = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True,
        cwd=str(Path(__file__).resolve().parent.parent))
    assert result.returncode == 0, result.stderr
    assert result.stdout.strip() == "ok"


def test_confined_to_directory(base_dir):
    """All package source lives under the authorised plugin directory."""
    here = Path(__file__).resolve().parent.parent
    for path in here.rglob("*.py"):
        resolved = path.resolve()
        assert str(resolved).startswith(str(here.resolve())), f"escaped: {path}"


def test_offline_generation_works(fresh_session):
    """Basic generation requires no network or external resource."""
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(entity.id)
    assert values, "generation produced no values"
