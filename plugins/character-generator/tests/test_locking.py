"""P1-08: locked fields and protected manual values survive all regeneration."""

from __future__ import annotations

import pytest

from character_generator.models.project import GenerationProfile
from character_generator.models.errors import ValidationError


def test_locked_field_survives_full_regeneration(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="basic", seed=1))

    # Lock given_name and record its value.
    fresh_session.set_lock("given_name", True, entity.id)
    before = entity.attributes["given_name"].value

    fresh_session.regenerate_all(entity.id)
    assert entity.attributes["given_name"].value == before


def test_locked_field_survives_dependent_regeneration(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="basic", seed=1))

    # given_name -> full_name dependency. Lock given_name, regenerate full_name.
    fresh_session.set_lock("given_name", True, entity.id)
    before_name = entity.attributes["given_name"].value
    fresh_session.regenerate_field("full_name", entity.id, include_dependents=True)
    assert entity.attributes["given_name"].value == before_name


def test_manual_value_protected_by_default(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.set_value("given_name", "Zelda", entity.id)
    # Manual value should be lockable; regenerate_all must not overwrite locked.
    fresh_session.set_lock("given_name", True, entity.id)
    fresh_session.regenerate_all(entity.id)
    assert entity.attributes["given_name"].value == "Zelda"


def test_regenerate_locked_field_raises(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="basic"))
    fresh_session.set_lock("age", True, entity.id)
    with pytest.raises(ValidationError):
        fresh_session.regenerate_field("age", entity.id)


def test_lock_category_protects_all(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="standard", seed=3))
    fresh_session.lock_category("identity", True, entity.id)
    snapshot = {k: v.value for k, v in entity.attributes.items()
                if k in fresh_session.schema.attributes
                and fresh_session.schema.get(k).category == "identity" and v.is_set}
    fresh_session.regenerate_all(entity.id)
    for k, v in snapshot.items():
        assert entity.attributes[k].value == v, f"{k} changed"
