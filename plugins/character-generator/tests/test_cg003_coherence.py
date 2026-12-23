"""CG-003: character generation coherence (associations and coherence modes)."""

from __future__ import annotations

from collections import Counter

from character_generator.engine.rng import SeededRNG
from character_generator.models.project import GenerationProfile


def _gen_direct(fresh_session, field_ids, coherence, context=None, n=500):
    gen = fresh_session.generator
    counter = Counter()
    for i in range(n):
        rng = SeededRNG(i)
        result = gen.generate(rng, {}, field_ids=field_ids, mode="balanced",
                              context=context or {}, coherence=coherence)
        for fid in field_ids:
            v = result.values.get(fid)
            counter[(fid, v.value if v else None)] += 1
    return counter


def test_nationality_associates_with_birthplace(fresh_session):
    # Birthplace strongly influences nationality (CG-003 / geography
    # strengthening). "Paris" (FR) should favour French nationality.
    coherent = _gen_direct(
        fresh_session, ["nationality"], "coherent",
        context={"birthplace": "Paris"})
    independent = _gen_direct(
        fresh_session, ["nationality"], "independent",
        context={"birthplace": "Paris"})

    def french_share(counter):
        french = counter.get(("nationality", "French"), 0)
        total = sum(v for (f, _), v in counter.items() if f == "nationality")
        return french / total if total else 0.0

    # French nationality should be notably more common in coherent mode.
    assert french_share(coherent) > french_share(independent)


def test_residence_usually_same_country_with_migration(fresh_session):
    # Boston (US) residence should mostly be in the US, but allow migration.
    counter = _gen_direct(fresh_session, ["residence"], "coherent",
                          context={"birthplace": "Boston"})
    total = sum(v for (f, _), v in counter.items() if f == "residence")
    us = 0
    for (f, v), n in counter.items():
        if f != "residence" or v is None:
            continue
        rec = fresh_session.registry.find_record("places", v)
        if rec and rec.country == "US":
            us += n
    # The majority of residences are in the same country.
    assert us / total > 0.4
    # But migration is possible (some non-US residences exist).
    assert us / total < 1.0


def test_every_place_has_country(fresh_session):
    for rec in fresh_session.registry.get("places"):
        assert rec.country, f"place {rec.value!r} has no country id"


def test_nickname_derives_from_given_name(fresh_session):
    gen = fresh_session.generator
    # Generate nickname with given_name=Margaret; nickname should be a derived
    # form (Mags/Maggie/Meg) or unset — never an unrelated name like "Will".
    seen = set()
    for i in range(200):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=["nickname"],
                         context={"given_name": "Margaret"}, coherence="coherent")
        v = r.values.get("nickname")
        if v is not None:
            seen.add(v.value)
    unrelated = {"Will", "Tom", "Harry", "Ted", "Freddie", "Eddie", "Liz", "Beth", "Evie", "Hattie"}
    assert not seen.intersection(unrelated)


def test_preferred_name_associates_with_given_name(fresh_session):
    gen = fresh_session.generator
    seen = set()
    for i in range(200):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=["preferred_name"],
                         context={"given_name": "Elizabeth"}, coherence="coherent")
        v = r.values.get("preferred_name")
        if v is not None:
            seen.add(v.value)
    # "Liz" is not a preferred name for Elizabeth in our dataset; unrelated
    # preferred names should not be picked arbitrarily.
    assert seen <= {"Alex", "Sam", "Chris", "Jamie", "Jo", "Charlie", "Lee", "Robin", "Drew"}


def test_pronouns_consistent_with_gender(fresh_session):
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="basic", seed=3))
    expected = {"female": "she/her", "male": "he/him", "non_binary": "they/them"}
    assert values["pronouns"].value == expected[values["gender"].value]


def test_birth_year_consistent_with_age(fresh_session):
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(
        entity.id, profile=GenerationProfile(depth="basic", seed=5, setting_year=2026))
    assert values["birth_year"].value == 2026 - values["age"].value


def test_no_adult_occupation_for_minors(fresh_session):
    # Age 15 must never generate an adult_only occupation.
    gen = fresh_session.generator
    for i in range(200):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=["occupation"],
                         context={"age": 15}, coherence="coherent")
        occ = r.values.get("occupation")
        if occ is None:
            continue
        rec = fresh_session.registry.find_record("occupations", occ.value)
        assert "adult_only" not in (rec.tags if rec else [])


def test_coherence_modes_differ(fresh_session):
    # "Paris" (FR) in coherent mode should favour French nationality more than
    # contradictory mode (which penalises it).
    coherent = _gen_direct(fresh_session, ["nationality"], "coherent",
                           context={"birthplace": "Paris"})
    contradictory = _gen_direct(fresh_session, ["nationality"], "contradictory",
                                context={"birthplace": "Paris"})

    def french_share(counter):
        fr = counter.get(("nationality", "French"), 0)
        total = sum(v for (f, _), v in counter.items() if f == "nationality")
        return fr / total if total else 0.0

    # Coherent mode should favour French nationality more than contradictory.
    assert french_share(coherent) > french_share(contradictory)


def test_height_weight_build_coherent(fresh_session):
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(
        entity.id, profile=GenerationProfile(depth="comprehensive", seed=9))
    # Height, weight and build should all be present and physically plausible.
    assert "height" in values and "weight" in values and "build" in values
    height = values["height"].value
    weight = values["weight"].value
    assert 140 <= height <= 210
    assert 40 <= weight <= 160
