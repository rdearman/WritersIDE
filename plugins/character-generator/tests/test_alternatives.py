"""P1-10: alternatives generate/cancel/accept; acceptance undoable."""

from __future__ import annotations


def test_alternatives_do_not_modify_character(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    before = {k: v.value for k, v in entity.attributes.items()}
    candidates, _ = fresh_session.alternatives("occupation", count=5, entity_id=entity.id)
    assert len(candidates) > 0
    after = {k: v.value for k, v in entity.attributes.items()}
    assert before == after


def test_alternatives_are_distinct(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    candidates, _ = fresh_session.alternatives("hobbies", count=5, entity_id=entity.id)
    # Hobbies are lists; compare their string forms for distinctness.
    assert len(candidates) == len(set(map(str, candidates)))


def test_accept_alternative_changes_field(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    candidates, _ = fresh_session.alternatives("occupation", count=5, entity_id=entity.id)
    chosen = candidates[0]
    fresh_session.accept_alternative("occupation", chosen, entity.id)
    assert entity.attributes["occupation"].value == chosen


def test_accept_alternative_is_undoable(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    before = entity.attributes["occupation"].value
    candidates, _ = fresh_session.alternatives("occupation", count=5, entity_id=entity.id)
    chosen = [c for c in candidates if c != before][0]
    fresh_session.accept_alternative("occupation", chosen, entity.id)
    assert entity.attributes["occupation"].value == chosen
    assert fresh_session.undo()
    assert entity.attributes["occupation"].value == before


def test_alternatives_exhausted_signal(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    # Requesting more alternatives than the tiny gender dataset can provide.
    candidates, exhausted = fresh_session.alternatives("gender", count=50, entity_id=entity.id)
    assert len(candidates) <= 3  # female/male/non_binary
    assert exhausted
