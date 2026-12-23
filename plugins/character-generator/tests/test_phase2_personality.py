"""Phase 2: personality frameworks, attributes, coherence, TUI, persistence."""

from __future__ import annotations

from collections import Counter

from character_generator.engine.rng import SeededRNG
from character_generator.models.project import GenerationProfile


ALL_FRAMEWORKS = ["bigfive", "mbti", "enneagram", "temperaments", "hexaco", "dark_triad"]


def _gen(fresh_session, frameworks, depth="comprehensive", n=1):
    out = []
    for i in range(n):
        e = fresh_session.create_character()
        vals = fresh_session.generate_character(
            e.id, profile=GenerationProfile(depth=depth, seed=i, frameworks=frameworks))
        out.append({k: v.value for k, v in vals.items()})
    return out[0] if n == 1 else out


def test_all_16_mbti_types_reachable(fresh_session):
    gen = fresh_session.generator
    seen = set()
    for i in range(3000):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=["mbti_type"], mode="balanced",
                         context={}, coherence="coherent")
        v = r.values.get("mbti_type")
        if v:
            seen.add(v.value)
    assert len(seen) == 16, f"only {len(seen)} MBTI types reached: {sorted(seen)}"


def test_all_nine_enneagram_types_reachable(fresh_session):
    gen = fresh_session.generator
    seen = set()
    for i in range(3000):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=["enneagram_type"], mode="balanced",
                         context={}, coherence="coherent")
        v = r.values.get("enneagram_type")
        if v:
            seen.add(v.value)
    assert len(seen) == 9, f"only {len(seen)} enneagram types reached"


def test_all_four_temperaments_reachable(fresh_session):
    gen = fresh_session.generator
    seen = set()
    for i in range(500):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=["classical_temperament"], mode="balanced",
                         context={}, coherence="coherent")
        v = r.values.get("classical_temperament")
        if v:
            seen.add(v.value)
    assert seen == {"Sanguine", "Choleric", "Melancholic", "Phlegmatic"}


def test_continuous_scores_within_range(fresh_session):
    for i in range(200):
        e = fresh_session.create_character()
        vals = fresh_session.generate_character(
            e.id, profile=GenerationProfile(depth="detailed", seed=i, frameworks=ALL_FRAMEWORKS))
        for key in ("openness", "conscientiousness", "extraversion", "agreeableness",
                    "neuroticism", "honesty_humility", "hexaco_emotionality",
                    "hexaco_extraversion", "hexaco_agreeableness",
                    "hexaco_conscientiousness", "hexaco_openness",
                    "machiavellianism", "narcissism", "psychopathy_traits"):
            if key in vals:
                assert 0 <= vals[key].value <= 100, f"{key} out of range: {vals[key].value}"


def test_unselected_frameworks_not_populated(fresh_session):
    e = fresh_session.create_character()
    vals = fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="comprehensive", seed=1, frameworks=["bigfive"]))
    # MBTI/Enneagram etc. must NOT be present when not selected.
    for key in ("mbti_type", "enneagram_type", "classical_temperament",
                "machiavellianism", "honesty_humility"):
        assert key not in vals, f"{key} populated despite unselected framework"
    # Big Five must be present.
    assert "openness" in vals


def test_mbti_dimensions_consistent_with_type(fresh_session):
    e = fresh_session.create_character()
    vals = fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=5, frameworks=["mbti"]))
    mbti_type = vals["mbti_type"].value
    assert vals["mbti_ei"].value == mbti_type[0]
    assert vals["mbti_sn"].value == mbti_type[1]
    assert vals["mbti_tf"].value == mbti_type[2]
    assert vals["mbti_jp"].value == mbti_type[3]


def test_enneagram_core_desire_fear(fresh_session):
    e = fresh_session.create_character()
    vals = fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=5, frameworks=["enneagram"]))
    assert vals["enneagram_type"].value.startswith("Type ")
    assert isinstance(vals["enneagram_core_desire"].value, str)
    assert isinstance(vals["enneagram_core_fear"].value, str)


def test_personality_attributes_editable_lockable_regenerable(fresh_session):
    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=1, frameworks=["bigfive"]))
    # Edit
    fresh_session.set_value("openness", 42, e.id)
    assert e.attributes["openness"].value == 42
    # Lock and regenerate (raises because locked)
    fresh_session.set_lock("openness", True, e.id)
    import pytest
    with pytest.raises(Exception):
        fresh_session.regenerate_field("openness", e.id)
    # Unlock and regenerate
    fresh_session.set_lock("openness", False, e.id)
    fresh_session.regenerate_field("openness", e.id)
    assert 0 <= e.attributes["openness"].value <= 100


def test_personality_persistence_round_trip(fresh_session, tmp_path):
    from character_generator.persistence.store import ProjectStore

    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=1, frameworks=["mbti", "bigfive"]))
    mbti_type = e.attributes["mbti_type"].value
    path = tmp_path / "personality.json"
    ProjectStore().save(fresh_session.project, path)
    loaded = ProjectStore().load(path)
    l_entity = loaded.get_entity(e.id)
    assert l_entity.attributes["mbti_type"].value == mbti_type
    assert "openness" in l_entity.attributes
    # Framework selection persisted in the profile.
    profile = GenerationProfile.from_dict(l_entity.attributes["_profile"].value)
    assert "mbti" in profile.frameworks
    assert "bigfive" in profile.frameworks


def test_personality_in_exports(fresh_session):
    from character_generator.persistence.export import export_json, export_markdown, export_plain_text

    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=1, frameworks=["mbti"]))
    assert '"mbti_type"' in export_json(fresh_session.project)
    md = export_markdown(e, fresh_session.schema)
    assert "Myers-Briggs-style" in md
    txt = export_plain_text(e, fresh_session.schema)
    assert "Myers-Briggs-style" in txt


def test_custom_framework_works_without_python_changes(fresh_session):
    """An author-defined categorical framework works via schema+dataset only."""
    from character_generator.models.schema import Schema
    from character_generator.providers.record import Record
    from character_generator.service.session import Session

    schema = Schema.from_dict({
        "schema": {
            "id": "custom_personality",
            "categories": [
                {"id": "custom_framework", "label": "Custom Framework", "order": 10},
            ],
            "attributes": [
                {"id": "custom_type", "label": "Custom type", "type": "enumeration",
                 "category": "custom_framework", "framework": "custom_framework",
                 "generator": {"type": "weighted", "dataset": "custom_types"}},
                {"id": "custom_trait", "label": "Custom trait", "type": "integer",
                 "category": "custom_framework", "framework": "custom_framework",
                 "generator": {"type": "integer_range", "min": 0, "max": 100}},
            ],
        }
    })
    reg = fresh_session.registry
    reg.add("custom_types", [Record(value="Alpha"), Record(value="Beta"), Record(value="Gamma")])
    s = Session(schema=schema, registry=reg)
    e = s.create_character()
    vals = s.generate_character(e.id, profile=GenerationProfile(depth="custom", frameworks=["custom_framework"]))
    assert vals["custom_type"].value in ("Alpha", "Beta", "Gamma")
    assert 0 <= vals["custom_trait"].value <= 100


def test_personality_coherence_influences_traits(fresh_session):
    """High conscientiousness biases disciplined/methodical traits."""
    gen = fresh_session.generator
    counter = Counter()
    for i in range(500):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=["personality_traits"], mode="balanced",
                         context={"conscientiousness": 90}, coherence="coherent")
        v = r.values.get("personality_traits")
        if v:
            for t in v.value:
                counter[t] += 1
    # Disciplined/perfectionist should be notably common.
    assert counter.get("disciplined", 0) + counter.get("perfectionist", 0) > counter.get("spontaneous", 0) * 2
