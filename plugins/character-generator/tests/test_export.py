"""P1-13: JSON, Markdown and plain-text exports."""

from __future__ import annotations

import json

from character_generator.persistence.export import export_json, export_markdown, export_plain_text
from character_generator.models.project import GenerationProfile


def test_json_export_lossless(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(seed=5))
    data = json.loads(export_json(fresh_session.project))
    assert "entities" in data
    assert data["entities"][0]["id"] == entity.id


def test_json_export_machine_readable(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    data = json.loads(export_json(fresh_session.project))
    attrs = data["entities"][0]["attributes"]
    assert "full_name" in attrs
    assert "value" in attrs["full_name"]


def test_markdown_export_groups_by_category(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="standard"))
    md = export_markdown(entity, fresh_session.schema)
    assert "# " in md  # heading
    assert "## " in md  # category headings
    assert "Identity" in md


def test_plain_text_export(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="basic"))
    txt = export_plain_text(entity, fresh_session.schema)
    assert "Identity" in txt
    assert "Given name" in txt


def test_metric_units_in_export(fresh_session):
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="comprehensive"))
    txt = export_plain_text(entity, fresh_session.schema)
    # Height should be rendered with its metric unit.
    assert "cm" in txt
