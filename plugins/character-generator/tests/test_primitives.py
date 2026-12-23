"""P1-05: generation primitives and probability modes."""

from __future__ import annotations

import pytest

from character_generator.engine.rng import SeededRNG
from character_generator.models.schema import AttributeDefinition, Schema
from character_generator.models.values import AttrType
from character_generator.engine.generator import CharacterGenerator
from character_generator.providers.registry import DatasetRegistry
from character_generator.providers.record import Record
from character_generator.models.errors import ValidationError


def _make_schema(attributes):
    from character_generator.models.schema import CategoryDefinition

    return Schema(
        id="test",
        categories={"c": CategoryDefinition(id="c", label="C")},
        attributes={a.id: a for a in attributes},
    )


def _attr(attr_id, gen, **kw):
    from character_generator.models.schema import AttributeDefinition

    kw.setdefault("type", AttrType.STRING)
    return AttributeDefinition(id=attr_id, label=attr_id, category="c", generator=gen, **kw)


def _registry():
    reg = DatasetRegistry()
    reg.add("letters", [Record(value="A", weight=90), Record(value="B", weight=9), Record(value="C", weight=1)])
    return reg


def test_integer_range(rng):
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "integer_range", "min": 5, "max": 10})]), _registry())
    values = {gen.generate(rng, {}, ["x"]).values["x"].value for _ in range(100)}
    assert values == {5, 6, 7, 8, 9, 10}


def test_decimal_range(rng):
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "decimal_range", "min": 1.0, "max": 2.0, "precision": 1}, type=AttrType.DECIMAL)]), _registry())
    vals = [gen.generate(rng, {}, ["x"]).values["x"].value for _ in range(200)]
    assert all(1.0 <= v <= 2.0 for v in vals)


def test_normal_bounded(rng):
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "normal", "mean": 170, "stddev": 10, "min": 150, "max": 190}, type=AttrType.DECIMAL, precision=1)]), _registry())
    vals = [gen.generate(rng, {}, ["x"]).values["x"].value for _ in range(500)]
    assert all(150 <= v <= 190 for v in vals)


def test_multiple_distinct(rng):
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "multiple", "dataset": "letters", "count": 3})]), _registry())
    val = gen.generate(rng, {}, ["x"]).values["x"].value
    assert len(val) == 3
    assert len(set(val)) == 3


def test_multiple_insufficient_pool():
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "multiple", "dataset": "letters", "count": 10})]), _registry())
    result = gen.generate(SeededRNG(1), {}, ["x"])
    assert "x" in result.failed


def test_weighted_selection_favours_common(rng):
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "weighted", "dataset": "letters"})]), _registry())
    counts = {"A": 0, "B": 0, "C": 0}
    for _ in range(2000):
        counts[gen.generate(rng, {}, ["x"]).values["x"].value] += 1
    assert counts["A"] > counts["B"] > counts["C"]


def test_probability_modes_change_distribution():
    reg = _registry()
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "weighted", "dataset": "letters"})]), reg)
    def dominant(mode):
        r = SeededRNG(99)
        counts = {"A": 0, "B": 0, "C": 0}
        for _ in range(1000):
            counts[gen.generate(r, {}, ["x"], mode=mode).values["x"].value] += 1
        return counts["A"]
    # Unusual mode should dramatically reduce dominance of A vs balanced.
    assert dominant("unusual") < dominant("realistic")


def test_derived(rng):
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "derived", "formula": "$a + $b", "from": "a"})]), _registry())
    result = gen.generate(rng, {}, ["x"], context={"a": 10, "b": 5})
    assert result.values["x"].value == 15


def test_map(rng):
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "map", "from": "gender", "mapping": {"female": "she/her", "male": "he/him"}, "default": "they/them"})]), _registry())
    result = gen.generate(rng, {}, ["x"], context={"gender": "female"})
    assert result.values["x"].value == "she/her"


def test_template(rng):
    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "template", "template": "{first} {last}"})]), _registry())
    result = gen.generate(rng, {}, ["x"], context={"first": "Ada", "last": "Lovelace"})
    assert result.values["x"].value == "Ada Lovelace"


def test_unknown_generator_type_rejected():
    from character_generator.models.schema import GENERATOR_TYPES, AttributeDefinition

    assert "bogus" not in GENERATOR_TYPES
    with pytest.raises(ValidationError):
        AttributeDefinition.from_dict({
            "id": "x",
            "label": "X",
            "type": "string",
            "category": "c",
            "generator": {"type": "bogus"},
        })
