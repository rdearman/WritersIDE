"""P1-07: reproducibility contract — same seed/inputs/versions/sequence reproduce."""

from __future__ import annotations

from character_generator.bootstrap import create_session
from character_generator.models.project import GenerationProfile


def _generate_field_values(seed, depth="standard"):
    session = create_session()
    entity = session.create_character()
    session.generate_character(entity.id, profile=GenerationProfile(depth=depth, seed=seed))
    return {k: v.value for k, v in entity.attributes.items() if k not in ("_seed", "_profile")}


def test_same_seed_same_values():
    a = _generate_field_values(42)
    b = _generate_field_values(42)
    assert a == b


def test_different_seed_different_values():
    a = _generate_field_values(1)
    b = _generate_field_values(2)
    assert a != b


def test_reproducible_operation_sequence():
    s1 = create_session()
    e1 = s1.create_character()
    s1.generate_character(e1.id, profile=GenerationProfile(seed=7, depth="basic"))
    s1.regenerate_field("age", e1.id)
    s1.regenerate_all(e1.id)

    s2 = create_session()
    e2 = s2.create_character()
    s2.generate_character(e2.id, profile=GenerationProfile(seed=7, depth="basic"))
    s2.regenerate_field("age", e2.id)
    s2.regenerate_all(e2.id)

    v1 = {k: v.value for k, v in e1.attributes.items()}
    v2 = {k: v.value for k, v in e2.attributes.items()}
    assert v1 == v2


def test_seed_recorded_in_provenance():
    session = create_session()
    entity = session.create_character()
    session.generate_character(entity.id, profile=GenerationProfile(seed=99))
    seed_state = entity.attributes.get("_seed")
    assert seed_state is not None
    assert seed_state.value == 99
