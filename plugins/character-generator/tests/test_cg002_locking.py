"""CG-002: derived attribute locking (schema-driven dependency locking)."""

from __future__ import annotations

import pytest

from character_generator.models.project import GenerationProfile


def _gen(fresh_session, depth="standard"):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth=depth, seed=7))
    return entity


def test_lock_composite_locks_constituents(fresh_session):
    entity = _gen(fresh_session)
    # full_name is composite over given_name + surname.
    fresh_session.set_lock("full_name", True, entity.id)
    assert entity.attributes["full_name"].locked
    assert entity.attributes["given_name"].locked
    assert entity.attributes["surname"].locked
    # Constituents are inherited-locked, not explicitly locked.
    assert entity.attributes["given_name"].lock_kind == "inherited"
    assert "full_name" in entity.attributes["given_name"].lock_sources


def test_unlock_composite_releases_inherited_only(fresh_session):
    entity = _gen(fresh_session)
    # Explicitly lock surname independently first.
    fresh_session.set_lock("surname", True, entity.id)
    assert entity.attributes["surname"].lock_kind == "explicit"
    # Now lock the composite.
    fresh_session.set_lock("full_name", True, entity.id)
    assert entity.attributes["surname"].locked
    # Unlock composite: inherited lock released, but explicit surname lock kept.
    fresh_session.set_lock("full_name", False, entity.id)
    assert entity.attributes["surname"].locked is True
    assert entity.attributes["surname"].lock_kind == "explicit"
    # given_name (only inherited) is released.
    assert entity.attributes["given_name"].locked is False


def test_inherited_lock_prevents_regeneration(fresh_session):
    entity = _gen(fresh_session)
    fresh_session.set_lock("full_name", True, entity.id)
    before = entity.attributes["given_name"].value
    fresh_session.regenerate_all(entity.id)
    assert entity.attributes["given_name"].value == before


def test_birth_year_lock_protects_age(fresh_session):
    entity = _gen(fresh_session)
    fresh_session.set_lock("birth_year", True, entity.id)
    # birth_year is composite over age.
    assert entity.attributes["age"].locked
    assert entity.attributes["age"].lock_kind == "inherited"
    before = entity.attributes["age"].value
    fresh_session.regenerate_all(entity.id)
    assert entity.attributes["age"].value == before


def test_derived_recalc_on_source_change(fresh_session):
    entity = _gen(fresh_session)
    # Unlock full_name so it can be recomputed.
    fresh_session.set_lock("full_name", False, entity.id)
    # Change given_name; full_name should recompute.
    fresh_session.set_value("given_name", "Zelda", entity.id, force=True)
    full = entity.attributes["full_name"].value
    assert full.startswith("Zelda")


def test_conflict_detection(fresh_session):
    entity = _gen(fresh_session)
    # Lock full_name, then force-change a constituent (bypass lock).
    fresh_session.set_lock("full_name", True, entity.id)
    locked_full = entity.attributes["full_name"].value
    # Manually overwrite given_name behind the lock via direct state edit.
    entity.attributes["given_name"].value = "CompletelyDifferent"
    entity.attributes["given_name"].mark_explicit_lock()
    conflicts = fresh_session.detect_conflicts(entity.id)
    # There should be a conflict: locked full_name no longer matches sources.
    assert any("full_name" in c for c in conflicts)


def test_lock_relationships_persist(fresh_session, tmp_path):
    from character_generator.persistence.store import ProjectStore

    entity = _gen(fresh_session)
    fresh_session.set_lock("full_name", True, entity.id)
    path = tmp_path / "lock.json"
    ProjectStore().save(fresh_session.project, path)
    loaded = ProjectStore().load(path)
    l_entity = loaded.get_entity(entity.id)
    assert l_entity.attributes["full_name"].locked
    assert l_entity.attributes["given_name"].lock_kind == "inherited"
    assert "full_name" in l_entity.attributes["given_name"].lock_sources


def test_lock_relationships_survive_undo_redo(fresh_session):
    entity = _gen(fresh_session)
    fresh_session.set_lock("full_name", True, entity.id)
    assert entity.attributes["given_name"].locked
    fresh_session.undo()
    assert entity.attributes["given_name"].locked is False
    fresh_session.redo()
    assert entity.attributes["given_name"].locked is True
    assert entity.attributes["given_name"].lock_kind == "inherited"
