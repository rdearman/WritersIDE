"""P1-19: documented Python API, same engine as CLI/TUI, no WIDE dependency."""

from __future__ import annotations

import character_generator
from character_generator import Session
from character_generator.bootstrap import create_session


def test_public_api_exports():
    for name in (
        "AttributeDefinition", "CategoryDefinition", "Entity", "FieldState",
        "GenerationProfile", "Project", "Provenance", "Relationship", "Schema", "Session",
    ):
        assert hasattr(character_generator, name), name


def test_api_uses_same_engine():
    # The Python API and CLI share Session, which wraps CharacterGenerator.
    session = create_session()
    entity = session.create_character()
    values = session.generate_character(entity.id)
    assert values


def test_api_no_textual_or_wide_import():
    """Importing the public API / engine must not import Textual or WIDE.

    Run in a fresh subprocess to avoid test-ordering pollution from TUI tests.
    """
    import subprocess
    import sys

    code = (
        "import sys, character_generator\n"
        "import character_generator.engine.generator\n"
        "import character_generator.service.session\n"
        "assert 'textual' not in sys.modules, 'textual was imported'\n"
        "assert not any(m.startswith('story_') for m in sys.modules), 'WIDE imported'\n"
        "print('ok')\n"
    )
    result = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True, cwd=str(_pkg_root()))
    assert result.returncode == 0, result.stderr
    assert result.stdout.strip() == "ok"


def _pkg_root():
    import pathlib
    return str(pathlib.Path(__file__).resolve().parent.parent)


def test_api_full_lifecycle(fresh_session, tmp_path):
    from character_generator.persistence.store import ProjectStore
    from character_generator.persistence.export import export_json

    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    fresh_session.set_lock("given_name", True, entity.id)
    # Alternatives
    candidates, _ = fresh_session.alternatives("occupation", count=3, entity_id=entity.id)
    assert candidates
    # Save + reopen
    path = tmp_path / "api.json"
    ProjectStore().save(fresh_session.project, path)
    reopened = ProjectStore().load(path)
    assert reopened.get_entity(entity.id).attributes["given_name"].locked
    # Export
    assert '"entities"' in export_json(reopened)
