"""CG-008: personality interpretations appear in all export formats.

Uses the actual application export workflow (not isolated functions).
"""

from __future__ import annotations

from character_generator.models.project import GenerationProfile
from character_generator.persistence.export import export_json, export_markdown, export_plain_text


def _make(fresh_session, frameworks, depth="standard"):
    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth=depth, seed=3, frameworks=frameworks))
    return e


def test_interpretations_present_regardless_of_depth(fresh_session):
    """Interpretations appear whenever their framework value is populated."""
    # Standard depth populates Big Five scores; interpretations must follow.
    e = _make(fresh_session, ["bigfive", "mbti"], depth="standard")
    assert e.attributes["openness"].is_set
    assert e.attributes["openness_interpretation"].is_set
    assert e.attributes["mbti_type"].is_set
    assert e.attributes["mbti_description"].is_set


def test_markdown_export_includes_interpretations(fresh_session):
    e = _make(fresh_session, ["bigfive", "mbti", "enneagram", "temperaments"], depth="standard")
    md = export_markdown(e, fresh_session.schema, project=fresh_session.project)
    # Score-band interpretations rendered as "Label — description".
    interp = e.attributes["conscientiousness_interpretation"].value
    assert interp["label"] in md
    # MBTI description present.
    assert e.attributes["mbti_description"].value in md
    # Enneagram core desire/fear present.
    assert e.attributes["enneagram_core_desire"].value in md


def test_plain_text_export_includes_interpretations(fresh_session):
    e = _make(fresh_session, ["bigfive", "mbti"], depth="standard")
    txt = export_plain_text(e, fresh_session.schema, project=fresh_session.project)
    interp = e.attributes["openness_interpretation"].value
    assert interp["label"] in txt
    assert e.attributes["mbti_description"].value in txt


def test_json_export_preserves_interpretations_without_replacing_scores(fresh_session):
    e = _make(fresh_session, ["bigfive"], depth="standard")
    js = export_json(fresh_session.project)
    assert '"openness_interpretation"' in js
    assert '"openness"' in js  # typed score still present
    # Structured interpretation is a dict with label/description/score.
    import json
    data = json.loads(js)
    attrs = data["entities"][0]["attributes"]
    assert "label" in attrs["openness_interpretation"]["value"]
    assert attrs["openness"]["value"] == attrs["openness_interpretation"]["value"]["score"]


def test_interpretations_update_when_value_changes(fresh_session):
    e = _make(fresh_session, ["bigfive"], depth="standard")
    fresh_session.set_value("conscientiousness", 4, e.id, force=True)
    fresh_session.regenerate_field("conscientiousness_interpretation", e.id)
    interp = e.attributes["conscientiousness_interpretation"].value
    assert interp["label"] == "Highly spontaneous"


def test_all_framework_interpretations_present(fresh_session):
    e = _make(fresh_session, ["bigfive", "hexaco", "dark_triad", "mbti", "enneagram", "temperaments"],
              depth="detailed")
    for key in ("mbti_description", "enneagram_core_desire", "enneagram_core_fear",
                "temperament_description", "openness_interpretation",
                "conscientiousness_interpretation", "extraversion_interpretation",
                "agreeableness_interpretation", "neuroticism_interpretation",
                "honesty_humility_interpretation", "machiavellianism_interpretation",
                "narcissism_interpretation", "psychopathy_interpretation"):
        assert e.attributes[key].is_set, f"{key} missing"
