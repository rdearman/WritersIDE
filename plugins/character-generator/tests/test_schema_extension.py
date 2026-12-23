"""P1-02: custom field/category via configuration, no Python changes."""

from __future__ import annotations

import pytest

from character_generator.models.schema import Schema


CUSTOM_SCHEMA = {
    "schema": {
        "id": "custom_test",
        "version": "1",
        "categories": [
            {"id": "identity", "label": "Identity", "order": 10},
            {"id": "custom_cat", "label": "Custom Category", "order": 20},
        ],
        "attributes": [
            {
                "id": "name",
                "label": "Name",
                "type": "string",
                "category": "identity",
                "generator": {"type": "weighted", "dataset": "names"},
            },
            {
                "id": "favourite_quote",
                "label": "Favourite quote",
                "type": "string",
                "category": "custom_cat",
                "generator": {"type": "weighted", "dataset": "quotes"},
            },
        ],
    }
}


def test_custom_schema_loads_and_generates(fresh_session):
    schema = Schema.from_dict(CUSTOM_SCHEMA)
    registry = fresh_session.registry
    from character_generator.providers.record import Record

    registry.add("names", [Record(value="Ada"), Record(value="Grace")])
    registry.add("quotes", [Record(value="To be or not to be")])

    from character_generator.service.session import Session

    s = Session(schema=schema, registry=registry)
    entity = s.create_character()
    values = s.generate_character(entity.id, field_ids=["name", "favourite_quote"])
    assert values["name"].value in ("Ada", "Grace")
    assert values["favourite_quote"].value == "To be or not to be"


def test_custom_category_in_export(fresh_session):
    schema = Schema.from_dict(CUSTOM_SCHEMA)
    registry = fresh_session.registry
    from character_generator.providers.record import Record

    registry.add("names", [Record(value="Ada")])
    registry.add("quotes", [Record(value="quote")])
    from character_generator.service.session import Session
    from character_generator.persistence.export import export_markdown

    s = Session(schema=schema, registry=registry)
    entity = s.create_character()
    s.generate_character(entity.id, field_ids=["name", "favourite_quote"])
    md = export_markdown(entity, schema)
    assert "Custom Category" in md
    assert "favourite_quote" in md or "Favourite quote" in md


def test_custom_field_persists(fresh_session, tmp_path):
    schema = Schema.from_dict(CUSTOM_SCHEMA)
    registry = fresh_session.registry
    from character_generator.providers.record import Record

    registry.add("names", [Record(value="Ada")])
    registry.add("quotes", [Record(value="quote")])
    from character_generator.service.session import Session
    from character_generator.persistence.store import ProjectStore

    s = Session(schema=schema, registry=registry)
    entity = s.create_character()
    s.generate_character(entity.id, field_ids=["name", "favourite_quote"])
    path = tmp_path / "custom.json"
    ProjectStore().save(s.project, path)
    loaded = ProjectStore().load(path)
    assert loaded.get_entity(entity.id) is not None
    state = loaded.get_entity(entity.id).attributes["favourite_quote"]
    assert state.value == "quote"


def test_invalid_schema_rejected():
    bad = {"schema": {"id": "x", "attributes": [{"id": "a", "label": "A", "type": "string", "category": "missing"}]}}
    with pytest.raises(Exception):
        Schema.from_dict(bad)
