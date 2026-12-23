"""P1-18: stable entity IDs and extensible reference/relationship representations."""

from __future__ import annotations

import uuid

from character_generator.models.entity import Entity, Relationship, new_id, is_valid_id
from character_generator.models.values import FieldState
from character_generator.models.errors import ValidationError
import pytest


def test_new_id_is_valid_uuid():
    value = new_id()
    assert is_valid_id(value)
    uuid.UUID(value)  # must not raise


def test_ids_are_unique():
    ids = {new_id() for _ in range(1000)}
    assert len(ids) == 1000


def test_entity_round_trip():
    entity = Entity(id=new_id(), type="character")
    entity.attributes["name"] = FieldState(value="Ada")
    data = entity.to_dict()
    restored = Entity.from_dict(data)
    assert restored.id == entity.id
    assert restored.attributes["name"].value == "Ada"


def test_relationship_round_trip():
    a, b = new_id(), new_id()
    rel = Relationship(id=new_id(), type="rival", source_id=a, target_id=b)
    data = rel.to_dict()
    restored = Relationship.from_dict(data)
    assert restored.source_id == a
    assert restored.target_id == b


def test_invalid_id_rejected():
    with pytest.raises(ValidationError):
        Entity(id="not-a-uuid")


def test_mutable_name_not_used_as_reference():
    # References use stable IDs, not names. Deleting a character removes links.
    from character_generator.bootstrap import create_session
    session = create_session()
    e1 = session.create_character()
    e2 = session.create_character()
    rel = Relationship(id=new_id(), type="knows", source_id=e1.id, target_id=e2.id)
    session.project.relationships.append(rel)
    session.project.remove_entity(e1.id)
    # Relationship referencing e1 must be removed (no dangling reference).
    assert all(r.source_id != e1.id and r.target_id != e1.id for r in session.project.relationships)


def test_duplicate_creates_new_id(fresh_session):
    entity = fresh_session.create_character()
    clone = fresh_session.duplicate_character(entity.id)
    assert clone.id != entity.id
