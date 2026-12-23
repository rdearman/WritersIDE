"""P1-12: save/reopen round-trip, failure-safe writes, versioning, malformed input."""

from __future__ import annotations

import json

import pytest

from character_generator.persistence.store import ProjectStore
from character_generator.models.project import GenerationProfile
from character_generator.models.errors import ValidationError


def test_round_trip(fresh_session, tmp_path):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="standard", seed=42))
    fresh_session.set_lock("given_name", True, entity.id)
    # Add a unicode value.
    fresh_session.set_value("nickname", "Ælfgifu 愛", entity.id)
    path = tmp_path / "proj.json"
    ProjectStore().save(fresh_session.project, path)

    loaded = ProjectStore().load(path)
    assert loaded.id == fresh_session.project.id
    l_entity = loaded.get_entity(entity.id)
    assert l_entity is not None
    assert l_entity.attributes["given_name"].value == entity.attributes["given_name"].value
    assert l_entity.attributes["given_name"].locked is True
    assert l_entity.attributes["nickname"].value == "Ælfgifu 愛"


def test_ids_preserved_across_reopen(fresh_session, tmp_path):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    path = tmp_path / "ids.json"
    ProjectStore().save(fresh_session.project, path)
    loaded = ProjectStore().load(path)
    assert loaded.get_entity(entity.id) is not None


def test_locks_provenance_round_trip(fresh_session, tmp_path):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(seed=7))
    path = tmp_path / "prov.json"
    ProjectStore().save(fresh_session.project, path)
    loaded = ProjectStore().load(path)
    l_entity = loaded.get_entity(entity.id)
    state = l_entity.attributes["given_name"]
    assert state.provenance.origin.value == "generated"


def test_unsupported_version_rejected(tmp_path):
    path = tmp_path / "bad.json"
    path.write_text(json.dumps({"format_version": "99", "id": "x", "schema": {"id": "basic"}}), encoding="utf-8")
    with pytest.raises(ValidationError):
        ProjectStore().load(path)


def test_malformed_json_rejected(tmp_path):
    path = tmp_path / "bad.json"
    path.write_text("{not valid json", encoding="utf-8")
    with pytest.raises(ValidationError):
        ProjectStore().load(path)


def test_failure_safe_write_preserves_last_valid(tmp_path):
    path = tmp_path / "proj.json"
    store = ProjectStore()
    fresh = ProjectStore()
    # Save a valid project first.
    from character_generator.models.project import Project
    project = Project(name="original")
    store.save(project, path)
    original_text = path.read_text(encoding="utf-8")
    # Attempt a save to a non-existent directory; must not corrupt existing file.
    bad_path = tmp_path / "missing" / "proj.json"
    with pytest.raises(ValidationError):
        store.save(project, bad_path)
    assert path.read_text(encoding="utf-8") == original_text


def test_dumps_loads_round_trip(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(seed=9))
    store = ProjectStore()
    text = store.dumps(fresh_session.project)
    loaded = store.loads(text)
    assert loaded.get_entity(entity.id) is not None
