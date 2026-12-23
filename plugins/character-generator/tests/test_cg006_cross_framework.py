"""CG-006: cross-framework personality coherence (probabilistic associations)."""

from __future__ import annotations

import statistics

from character_generator.engine.rng import SeededRNG
from character_generator.models.project import GenerationProfile


def _gen_many(fresh_session, frameworks, depth="standard", n=400):
    rows = []
    gen = fresh_session.generator
    # Framework attributes are generated via the engine directly (faster than
    # full session generation with snapshots).
    field_ids = _framework_field_ids(fresh_session, frameworks)
    for i in range(n):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=field_ids, mode="balanced",
                         context={}, coherence="coherent")
        rows.append({k: v.value for k, v in r.values.items()})
    return rows


def _framework_field_ids(fresh_session, frameworks):
    ids = []
    for attr in fresh_session.schema.attributes.values():
        if attr.framework in frameworks:
            ids.append(attr.id)
    return ids


def test_mbti_introverts_have_lower_extraversion(fresh_session):
    """MBTI E/I should correlate with Big Five extraversion (CG-006)."""
    rows = _gen_many(fresh_session, ["mbti", "bigfive"], n=400)
    intro = [r["extraversion"] for r in rows if r.get("mbti_ei") == "I"]
    extra = [r["extraversion"] for r in rows if r.get("mbti_ei") == "E"]
    assert intro and extra
    assert statistics.mean(intro) < 40
    assert statistics.mean(extra) > 60
    assert statistics.mean(extra) > statistics.mean(intro)


def test_mbti_matches_classical_temperament(fresh_session):
    """Extraverted temperaments should favour extraverted MBTI types."""
    rows = _gen_many(fresh_session, ["mbti", "temperaments"], n=400)
    sanguine_mbti = [r["mbti_ei"] for r in rows if r.get("classical_temperament") == "Sanguine"]
    melancholic_mbti = [r["mbti_ei"] for r in rows if r.get("classical_temperament") == "Melancholic"]
    assert sanguine_mbti and melancholic_mbti
    # Sanguine (extraverted) favours E; Melancholic (introverted) favours I.
    assert sanguine_mbti.count("E") > sanguine_mbti.count("I")
    assert melancholic_mbti.count("I") > melancholic_mbti.count("E")


def test_enneagram_type5_is_introverted(fresh_session):
    """Enneagram Type 5 (Investigator) favours introverted MBTI types."""
    rows = _gen_many(fresh_session, ["mbti", "enneagram"], n=500)
    type5_mbti = [r["mbti_ei"] for r in rows if r.get("enneagram_type") == "Type 5"]
    assert type5_mbti
    assert type5_mbti.count("I") > type5_mbti.count("E")


def test_extreme_discrepancy_is_rare(fresh_session):
    """ISFP (introverted) + extraversion >= 80 should be rare (CG-006)."""
    rows = _gen_many(fresh_session, ["mbti", "bigfive"], n=800)
    extreme = [
        r for r in rows
        if r.get("mbti_type", "").startswith("I") and r.get("extraversion", 0) >= 80
    ]
    # Introverts almost never reach extreme extraversion (band caps at 40).
    assert len(extreme) == 0


def test_independent_mode_preserves_unusual_combinations(fresh_session):
    """Independent coherence mode ignores the E/I → extraversion band."""
    gen = fresh_session.generator

    # Generate mbti_type (and its derived mbti_ei) first, then regenerate
    # extraversion in independent mode, which must use the full 0..100 range.
    intro_high = 0
    for i in range(200):
        rng = SeededRNG(i)
        r = gen.generate(
            rng, {}, field_ids=["mbti_type", "mbti_ei", "extraversion"],
            mode="balanced", context={}, coherence="coherent")
        ei = r.values.get("mbti_ei")
        ex = r.values.get("extraversion")
        if ei and ex and ei.value == "I" and ex.value >= 70:
            intro_high += 1
        # Now regenerate extraversion alone in independent mode; the E/I band
        # must be ignored, giving a uniform 0..100 range.
        rng2 = SeededRNG(i + 100000)
        r2 = gen.generate(
            rng2, {}, field_ids=["extraversion"],
            mode="balanced",
            context={"mbti_ei": "I"},
            coherence="independent")
        ex2 = r2.values.get("extraversion")
        if ex2 and ex2.value >= 70:
            intro_high += 1
    # In independent mode, introverts CAN get high extraversion scores.
    assert intro_high > 0


def test_locked_personality_survives_cross_framework(fresh_session):
    """Locked framework attributes are never overwritten (CG-006)."""
    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="standard", seed=1, frameworks=["mbti", "bigfive"]))
    fresh_session.set_value("extraversion", 5, e.id)
    fresh_session.set_lock("extraversion", True, e.id)
    fresh_session.regenerate_all(e.id)
    assert e.attributes["extraversion"].value == 5
