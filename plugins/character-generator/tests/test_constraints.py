"""P1-06 (rules/constraints) and general generation integration tests."""

from __future__ import annotations

import pytest

from character_generator.engine.rules import parse_rule, Condition
from character_generator.models.project import GenerationProfile
from character_generator.models.errors import ValidationError


def test_parse_rule_valid():
    rule = parse_rule(
        {"field": "occupation", "depends_on": ["age"],
         "conditions": [{"when": {"field": "age", "operator": "lt", "value": 18}, "exclude_tags": ["adult_only"]}]},
        location="rules[0]",
    )
    assert rule.field == "occupation"
    assert rule.depends_on == ["age"]


def test_parse_rule_unknown_operator_rejected():
    with pytest.raises(ValidationError):
        parse_rule(
            {"field": "x", "conditions": [{"when": {"field": "age", "operator": "bogus", "value": 1}}]},
            location="r[0]",
        )


def test_rule_excludes_adult_occupations_for_young(fresh_session):
    # With age < 18, adult_only occupations must never be selected.
    entity = fresh_session.create_character()
    profile = GenerationProfile(depth="standard", seed=1, fields={"age": 15})
    # Force age to a young value first.
    fresh_session.set_value("age", 15, entity.id, force=True)
    fresh_session.set_lock("age", True, entity.id)
    values = fresh_session.generate_character(entity.id, profile=profile)
    occ = values.get("occupation")
    if occ is not None and occ.is_set:
        # The chosen occupation must not be an adult_only one.
        from character_generator.providers.registry import DatasetRegistry
        adult = {r.value for r in fresh_session.registry.get("occupations")
                 if "adult_only" in r.tags}
        assert occ.value not in adult


def test_condition_evaluate():
    c = Condition(field="age", operator="lt", value=18)
    assert c.evaluate({"age": 15})
    assert not c.evaluate({"age": 25})


def test_rule_language_rejects_arbitrary_code():
    # The rule language must not evaluate expressions like "os.system(...)".
    with pytest.raises(ValidationError):
        parse_rule(
            {"field": "x", "conditions": [{"when": {"field": "age", "operator": "eval", "value": "os.system('rm')"}}]},
            location="r[0]",
        )


def test_generation_preserves_failed_data(fresh_session):
    # On failed regeneration, existing data is preserved.
    entity = fresh_session.create_character()
    fresh_session.generate_character(entity.id)
    before = {k: v.value for k, v in entity.attributes.items()}
    # Regenerating a field that cannot generate (e.g. unknown) must not destroy.
    with pytest.raises(ValidationError):
        fresh_session.regenerate_field("nonexistent_field", entity.id)
    assert {k: v.value for k, v in entity.attributes.items()} == before
