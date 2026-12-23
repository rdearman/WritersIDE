"""CG-007: human-readable personality interpretations (score bands)."""

from __future__ import annotations

from character_generator.models.project import GenerationProfile


def test_score_band_interpretations_generated(fresh_session):
    e = fresh_session.create_character()
    vals = fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=1, frameworks=["bigfive"]))
    interp = vals["conscientiousness_interpretation"].value
    assert isinstance(interp, dict)
    assert "label" in interp and "description" in interp
    # Reflects the actual score.
    assert interp["score"] == vals["conscientiousness"].value


def test_interpretation_reflects_value(fresh_session):
    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=1, frameworks=["bigfive"]))
    # Force a very low conscientiousness and regenerate the interpretation.
    fresh_session.set_value("conscientiousness", 4, e.id, force=True)
    fresh_session.regenerate_field("conscientiousness_interpretation", e.id)
    interp = e.attributes["conscientiousness_interpretation"].value
    assert interp["label"] == "Highly spontaneous"
    assert "routines" in interp["description"]


def test_score_band_boundaries(fresh_session):
    """Band boundaries map to the correct label."""
    gen = fresh_session.generator
    from character_generator.engine.rng import SeededRNG

    def interp_for(score):
        r = gen.generate(SeededRNG(1), {}, field_ids=["conscientiousness_interpretation"],
                         mode="balanced", context={"conscientiousness": score}, coherence="coherent")
        v = r.values.get("conscientiousness_interpretation")
        return v.value["label"] if v else None

    assert interp_for(0) == "Highly spontaneous"
    assert interp_for(20) == "Highly spontaneous"
    assert interp_for(21) == "Easygoing"
    assert interp_for(60) == "Reliable"
    assert interp_for(81) == "Highly disciplined"
    assert interp_for(100) == "Highly disciplined"


def test_interpretations_in_exports(fresh_session):
    from character_generator.persistence.export import export_json, export_markdown, export_plain_text

    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=1, frameworks=["bigfive"]))
    # JSON preserves structured interpretation (without replacing typed values).
    assert '"conscientiousness_interpretation"' in export_json(fresh_session.project)
    assert '"conscientiousness"' in export_json(fresh_session.project)
    md = export_markdown(e, fresh_session.schema)
    assert "interpretation" in md.lower() or "Highly" in md or "label" in md
    txt = export_plain_text(e, fresh_session.schema)
    assert "conscientiousness" in txt.lower()


def test_all_continuous_frameworks_have_interpretations(fresh_session):
    e = fresh_session.create_character()
    vals = fresh_session.generate_character(
        e.id, profile=GenerationProfile(
            depth="detailed", seed=5,
            frameworks=["bigfive", "hexaco", "dark_triad"]))
    for key in ("openness_interpretation", "conscientiousness_interpretation",
                "extraversion_interpretation", "agreeableness_interpretation",
                "neuroticism_interpretation", "honesty_humility_interpretation",
                "hexaco_openness_interpretation", "machiavellianism_interpretation",
                "narcissism_interpretation", "psychopathy_interpretation"):
        assert key in vals, f"{key} missing"


def test_mbti_enneagram_temperament_descriptions_present(fresh_session):
    e = fresh_session.create_character()
    vals = fresh_session.generate_character(
        e.id, profile=GenerationProfile(
            depth="detailed", seed=5,
            frameworks=["mbti", "enneagram", "temperaments"]))
    assert isinstance(vals["mbti_description"].value, str)
    assert isinstance(vals["enneagram_core_desire"].value, str)
    assert isinstance(vals["enneagram_core_fear"].value, str)
    assert isinstance(vals["temperament_description"].value, str)
