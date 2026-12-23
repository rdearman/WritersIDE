"""P1-04, P1-17: dataset loading, CSV/JSON imports, SSA importer."""

from __future__ import annotations

import json

import pytest

from character_generator.providers.loaders import load_csv_dataset, load_json_dataset
from character_generator.importers.ssa import import_ssa_file, SSAImporter
from character_generator.models.errors import ValidationError


def test_csv_single_column():
    records = load_csv_dataset("apple\nbanana\ncherry\n")
    assert [r.value for r in records] == ["apple", "banana", "cherry"]


def test_csv_value_weight_header():
    records = load_csv_dataset("value,weight\na,10\nb,1\n")
    assert records[0].value == "a"
    assert records[0].weight == 10


def test_csv_invalid_weight_rejected():
    with pytest.raises(ValidationError):
        load_csv_dataset("value,weight\na,notanumber\n")


def test_csv_negative_weight_rejected():
    with pytest.raises(ValidationError):
        load_csv_dataset("value,weight\na,-5\n")


def test_json_dataset_list():
    records = load_json_dataset(json.loads('[{"value": "x", "weight": 3}, {"value": "y"}]'))
    assert len(records) == 2
    assert records[0].weight == 3


def test_json_dataset_records_wrapper():
    records = load_json_dataset(json.loads('{"records": [{"value": "z"}]}'))
    assert records[0].value == "z"


def test_csv_header_detection():
    records = load_csv_dataset("name,count\nAlice,100\nBob,50\n")
    assert len(records) == 2


# --- SSA importer (P1-17) -------------------------------------------------

SSA_FIXTURE = "Mary,F,7065\nJames,M,8000\nPatricia,F,5000\nJohn,M,6000\n"


def test_ssa_import_fixture(tmp_path):
    path = tmp_path / "yob.txt"
    path.write_text(SSA_FIXTURE, encoding="utf-8")
    records = import_ssa_file(path, year=2020)
    assert len(records) == 4
    # Mary female, weight 7065
    mary = [r for r in records if r.value == "Mary"][0]
    assert mary.weight == 7065
    assert "name_gender:female" in mary.tags
    assert mary.locale == "en-US"
    assert mary.category == "given_name"


def test_ssa_invalid_sex_rejected(tmp_path):
    path = tmp_path / "bad.txt"
    path.write_text("Alex,X,100\n", encoding="utf-8")
    with pytest.raises(ValidationError):
        import_ssa_file(path)


def test_ssa_invalid_count_rejected(tmp_path):
    path = tmp_path / "bad.txt"
    path.write_text("Alex,M,abc\n", encoding="utf-8")
    with pytest.raises(ValidationError):
        import_ssa_file(path)


def test_ssa_duplicate_aggregates(tmp_path):
    path = tmp_path / "dup.txt"
    path.write_text("Sam,M,100\nSam,M,50\n", encoding="utf-8")
    records = import_ssa_file(path)
    assert len(records) == 1
    assert records[0].weight == 150


def test_ssa_empty_rejected(tmp_path):
    path = tmp_path / "empty.txt"
    path.write_text("", encoding="utf-8")
    with pytest.raises(ValidationError):
        import_ssa_file(path)
