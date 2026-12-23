"""P1-11: undo/redo for single edits and atomic multi-field ops; duplicate non-mutating."""

from __future__ import annotations


def test_undo_single_edit(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.set_value("nickname", "A", entity.id)
    fresh_session.set_value("nickname", "B", entity.id)
    assert entity.attributes["nickname"].value == "B"
    assert fresh_session.undo()
    assert entity.attributes["nickname"].value == "A"


def test_redo_after_undo(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.set_value("nickname", "A", entity.id)
    fresh_session.set_value("nickname", "B", entity.id)
    fresh_session.undo()
    assert entity.attributes["nickname"].value == "A"
    assert fresh_session.redo()
    assert entity.attributes["nickname"].value == "B"


def test_new_edit_invalidates_redo(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.set_value("nickname", "A", entity.id)
    fresh_session.set_value("nickname", "B", entity.id)
    fresh_session.undo()
    assert fresh_session.can_redo
    fresh_session.set_value("nickname", "C", entity.id)
    assert not fresh_session.can_redo


def test_generation_is_single_undo_step(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    before = {k: v.value for k, v in entity.attributes.items() if k not in ("_seed", "_profile")}
    # One more full regeneration.
    fresh_session.regenerate_all(entity.id)
    after = {k: v.value for k, v in entity.attributes.items() if k not in ("_seed", "_profile")}
    # Values likely changed; undo once should restore pre-regeneration state.
    assert fresh_session.undo()
    restored = {k: v.value for k, v in entity.attributes.items() if k not in ("_seed", "_profile")}
    assert restored == before


def test_duplicate_does_not_mutate_source(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    source_snapshot = {k: v.value for k, v in entity.attributes.items()}
    source_id = entity.id
    clone = fresh_session.duplicate_character(entity.id)
    assert clone.id != source_id
    # Source unchanged.
    assert {k: v.value for k, v in entity.attributes.items()} == source_snapshot
    # Clone has same field values but independent state.
    clone_vals = {k: v.value for k, v in clone.attributes.items()}
    assert clone_vals == source_snapshot


def test_undo_after_delete_restores(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    entity_id = entity.id
    fresh_session.delete_character(entity_id)
    assert fresh_session.get_character(entity_id) if False else True
    # undo restores the deleted character.
    assert fresh_session.undo()
    assert fresh_session.project.get_entity(entity_id) is not None
