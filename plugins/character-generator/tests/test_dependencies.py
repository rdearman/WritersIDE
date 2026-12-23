"""P1-05 (statistical), P1-06: dependencies, constraints and distributions."""

from __future__ import annotations

import pytest

from character_generator.engine.dependency import DependencyGraph
from character_generator.engine.rng import SeededRNG
from character_generator.models.errors import ValidationError


def test_topological_order():
    g = DependencyGraph()
    g.add_dependencies("full_name", ["given_name", "surname"])
    g.add_dependencies("birth_year", ["age", "setting_year"])
    order = g.topological_order()
    # Dependencies must precede dependants.
    assert order.index("given_name") < order.index("full_name")
    assert order.index("surname") < order.index("full_name")


def test_cycle_detection():
    g = DependencyGraph()
    g.add_dependency("a", "b")
    g.add_dependency("b", "a")
    cycle = g.find_cycle()
    assert cycle is not None
    assert cycle[0] == cycle[-1]


def test_cycle_raises_on_order():
    g = DependencyGraph()
    g.add_dependency("a", "b")
    g.add_dependency("b", "a")
    with pytest.raises(ValidationError):
        g.topological_order()


def test_normal_distribution_bounds(rng):
    # Statistical check: bounded normal stays within [min, max].
    from tests.test_primitives import _attr, _make_schema, _registry
    from character_generator.engine.generator import CharacterGenerator
    from character_generator.models.values import AttrType

    gen = CharacterGenerator(
        _make_schema([_attr("x", {"type": "normal", "mean": 100, "stddev": 20, "min": 50, "max": 150}, type=AttrType.DECIMAL, precision=1)]),
        _registry())
    vals = [gen.generate(SeededRNG(i), {}, ["x"]).values["x"].value for i in range(500)]
    assert all(50 <= v <= 150 for v in vals)
    mean = sum(vals) / len(vals)
    assert 90 <= mean <= 110


def test_integer_range_inclusive_bounds():
    from tests.test_primitives import _attr, _make_schema, _registry
    from character_generator.engine.generator import CharacterGenerator
    from character_generator.models.values import AttrType

    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "integer_range", "min": 1, "max": 3}, type=AttrType.INTEGER)]), _registry())
    vals = {gen.generate(SeededRNG(i), {}, ["x"]).values["x"].value for i in range(50)}
    assert vals == {1, 2, 3}


def test_hard_constraint_rejects_invalid():
    # A range with min > max is a hard-invalid definition.
    from tests.test_primitives import _attr, _make_schema, _registry
    from character_generator.engine.generator import CharacterGenerator

    gen = CharacterGenerator(_make_schema([_attr("x", {"type": "integer_range", "min": 10, "max": 1})]), _registry())
    result = gen.generate(SeededRNG(1), {}, ["x"])
    assert "x" in result.failed


def test_no_ineligible_silent_selection():
    # All candidates filtered out must produce a diagnostic, not a silent pick.
    from tests.test_primitives import _attr, _make_schema, _registry
    from character_generator.engine.generator import CharacterGenerator

    reg = _registry()
    gen = CharacterGenerator(
        _make_schema([_attr("x", {"type": "weighted", "dataset": "letters", "tags": ["nonexistent_tag"]})]),
        reg)
    result = gen.generate(SeededRNG(1), {}, ["x"])
    assert "x" in result.failed
