"""P1-03: general character generation integration."""

from __future__ import annotations

from character_generator.models.project import GenerationProfile


def test_full_comprehensive_dossier(fresh_session):
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(
        entity.id, profile=GenerationProfile(depth="comprehensive", seed=5))
    # All core dossier categories should be present.
    assert "given_name" in values
    assert "surname" in values
    assert "full_name" in values
    assert "gender" in values
    assert "age" in values
    assert "height" in values
    assert "occupation" in values


def test_identity_name_generated(fresh_session):
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="basic"))
    full = values["full_name"].value
    assert isinstance(full, str)
    assert len(full.split()) >= 2  # given + surname


def test_no_llm_or_network_dependency(fresh_session):
    # Generation completes with bundled data only.
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(entity.id)
    assert len(values) > 0


def test_birth_year_derived_from_age_and_year(fresh_session):
    entity = fresh_session.create_character()
    profile = GenerationProfile(depth="basic", seed=1, setting_year=2000)
    fresh_session.generate_character(entity.id, profile=profile)
    age = entity.attributes["age"].value
    birth = entity.attributes["birth_year"].value
    assert birth == 2000 - age


def test_pronouns_match_gender(fresh_session):
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(entity.id, profile=GenerationProfile(depth="basic"))
    gender = values["gender"].value
    pronouns = values["pronouns"].value
    expected = {"female": "she/her", "male": "he/him", "non_binary": "they/them"}
    assert pronouns == expected[gender]
