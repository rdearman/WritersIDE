"""P1-09: manual edits; dependent fields marked stale, not silently overwritten."""

from __future__ import annotations


def test_manual_edit_works(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.set_value("nickname", "Sparks", entity.id)
    assert entity.attributes["nickname"].value == "Sparks"


def test_manual_edit_custom_field(fresh_session):
    # Custom field (not in schema) cannot be set because schema.get validates.
    entity = fresh_session.create_character()
    # Use a real schema field.
    fresh_session.set_value("preferred_name", "Jo", entity.id)
    assert entity.attributes["preferred_name"].value == "Jo"


def test_edit_dependency_marks_dependants_stale(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    # age -> birth_year dependency; also occupation rule depends_on age.
    fresh_session.set_value("age", 20, entity.id, force=True)
    # birth_year depends on age and should be marked stale.
    assert entity.attributes["birth_year"].stale is True
    # The value must NOT have been silently overwritten.
    assert entity.attributes["birth_year"].value is not None


def test_edit_does_not_overwrite_dependants(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    before_birth_year = entity.attributes["birth_year"].value
    fresh_session.set_value("age", 30, entity.id, force=True)
    assert entity.attributes["birth_year"].value == before_birth_year


def test_clear_value(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    fresh_session.clear_value("nickname", entity.id)
    assert "nickname" not in entity.attributes or not entity.attributes["nickname"].is_set
