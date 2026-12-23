"""P1-03: starter dossier offline; depth profiles select field sets; genre examples."""

from __future__ import annotations

import pytest

from character_generator.bootstrap import create_session, load_profiles
from character_generator.models.project import GenerationProfile


def test_starter_dossier_basic(fresh_session):
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(
        entity.id, profile=GenerationProfile(depth="basic"))
    # Basic dossier should at least populate core identity fields.
    assert values["given_name"].is_set
    assert values["surname"].is_set
    assert values["full_name"].is_set


def test_depth_selects_different_field_sets(fresh_session):
    minimal = GenerationProfile(depth="minimal", seed=1)
    comprehensive = GenerationProfile(depth="comprehensive", seed=1)

    e1 = fresh_session.create_character()
    v1 = fresh_session.generate_character(e1.id, profile=minimal)

    e2 = fresh_session.create_character()
    v2 = fresh_session.generate_character(e2.id, profile=comprehensive)

    # Comprehensive must populate at least as many fields as minimal.
    assert len(v2) >= len(v1)
    # And must include deeper fields that minimal omits.
    minimal_ids = set(v1)
    comprehensive_only = set(v2) - minimal_ids
    assert comprehensive_only, "comprehensive depth should populate additional fields"


def test_depth_fields_are_subset(fresh_session):
    e = fresh_session.create_character()
    v = fresh_session.generate_character(e.id, profile=GenerationProfile(depth="minimal"))
    # Minimal should NOT populate deep fields like hobbies or skills.
    assert "hobbies" not in v
    assert "financial_circumstances" not in v


def test_genre_profiles_present(base_dir):
    profiles = load_profiles(base_dir)
    for genre in ("contemporary", "historical", "fantasy", "science_fiction"):
        assert genre in profiles, f"missing {genre} profile"
    for depth in ("minimal", "basic", "standard", "detailed", "comprehensive", "custom"):
        assert depth in profiles, f"missing {depth} depth profile"


def test_genre_profiles_load_as_profile():
    from character_generator.models.project import GenerationProfile

    profile = GenerationProfile.from_dict({"genre": "fantasy", "depth": "standard"})
    assert profile.genre == "fantasy"


def test_all_categories_populate_comprehensive(fresh_session):
    entity = fresh_session.create_character()
    values = fresh_session.generate_character(
        entity.id, profile=GenerationProfile(
            depth="comprehensive", seed=7,
            frameworks=["bigfive", "mbti", "enneagram", "temperaments",
                        "hexaco", "dark_triad"]))
    categories = {a.category for a in fresh_session.schema.attributes.values()}
    populated = {fresh_session.schema.get(k).category for k in values}
    # Every category should have at least one populated field at comprehensive
    # depth when all personality frameworks are selected.
    for cat in categories:
        assert cat in populated, f"category {cat} not populated at comprehensive depth"
