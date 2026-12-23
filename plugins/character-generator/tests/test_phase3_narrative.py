"""Phase 3: narrative character generation (attributes, entities, associations,
contradictions, variants, context-sensitive operations)."""

from __future__ import annotations

from collections import Counter

from character_generator.engine.rng import SeededRNG
from character_generator.models.project import GenerationProfile


def _gen(fresh_session, depth="comprehensive", seed=0, frameworks=None):
    e = fresh_session.create_character()
    vals = fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth=depth, seed=seed, frameworks=frameworks or []))
    return e, {k: v.value for k, v in vals.items()}


def test_narrative_attributes_multiple_instances(fresh_session):
    _, vals = _gen(fresh_session, depth="comprehensive", seed=1)
    for key in ("desires", "ambitions", "fears", "obligations", "formative_experiences"):
        assert key in vals, f"{key} missing"
        assert isinstance(vals[key], list)
        assert len(vals[key]) >= 1, f"{key} has no instances"


def test_narrative_attributes_editable_lockable(fresh_session):
    e, vals = _gen(fresh_session, depth="standard", seed=1)
    fresh_session.set_value("ambitions", ["to write a novel"], e.id)
    assert e.attributes["ambitions"].value == ["to write a novel"]
    fresh_session.set_lock("ambitions", True, e.id)
    fresh_session.regenerate_all(e.id)
    assert e.attributes["ambitions"].value == ["to write a novel"]


def test_depth_controls_narrative_counts(fresh_session):
    # Minimal: no narrative. Basic: none/simple. Comprehensive: many.
    _, minimal = _gen(fresh_session, depth="minimal", seed=1)
    assert "desires" not in minimal and "ambitions" not in minimal
    _, comprehensive = _gen(fresh_session, depth="comprehensive", seed=1)
    assert "desires" in comprehensive
    assert "contradictions" in comprehensive  # comprehensive-only field


def test_structured_problem_entity(fresh_session):
    e, _ = _gen(fresh_session, depth="standard", seed=1)
    p = fresh_session.generate_personal_problem(e.id)
    assert p.type == "problem"
    assert p.owner_id == e.id
    # Structured attributes present and typed.
    assert isinstance(p.attributes["title"].value, str)
    assert isinstance(p.attributes["severity"].value, int)
    assert 1 <= p.attributes["severity"].value <= 10
    assert isinstance(p.attributes["domain"].value, str)


def test_narrative_entity_persistence(fresh_session, tmp_path):
    from character_generator.persistence.store import ProjectStore

    e, _ = _gen(fresh_session, depth="standard", seed=1)
    p = fresh_session.generate_personal_problem(e.id)
    path = tmp_path / "narrative.json"
    ProjectStore().save(fresh_session.project, path)
    loaded = ProjectStore().load(path)
    lp = loaded.get_entity(p.id)
    assert lp is not None
    assert lp.type == "problem"
    assert lp.owner_id == e.id
    assert lp.attributes["title"].value == p.attributes["title"].value


def test_narrative_entity_delete(fresh_session):
    e, _ = _gen(fresh_session, depth="minimal", seed=1)
    # Minimal depth auto-generates no problems.
    assert not fresh_session.narrative_entities(e.id)
    p = fresh_session.generate_personal_problem(e.id)
    assert fresh_session.narrative_entities(e.id)
    assert fresh_session.delete_narrative_entity(p.id)
    assert not fresh_session.narrative_entities(e.id)


def test_causal_association_poverty_fear(fresh_session):
    """Childhood poverty biases fear of financial ruin (probabilistic)."""
    gen = fresh_session.generator
    counter = Counter()
    for i in range(500):
        rng = SeededRNG(i)
        r = gen.generate(rng, {}, field_ids=["fears"], mode="balanced",
                         context={"formative_experiences": ["childhood poverty"]},
                         coherence="coherent")
        v = r.values.get("fears")
        if v:
            for f in v.value:
                counter[f] += 1
    # Financial fear should be notably more common than unrelated fears.
    assert counter["poverty and financial ruin"] > counter["being abandoned"]


def test_internal_contradictions_generated(fresh_session):
    _, vals = _gen(fresh_session, depth="comprehensive", seed=2)
    assert "contradictions" in vals
    assert isinstance(vals["contradictions"], list)


def test_character_variant_does_not_mutate_source(fresh_session):
    e, _ = _gen(fresh_session, depth="standard", seed=1)
    source_snapshot = {k: v.value for k, v in e.attributes.items()}
    variant = fresh_session.create_variant(e.id, "Explore")
    assert variant.id != e.id
    assert fresh_session.variant_source_id(variant.id) == e.id
    # Source unchanged.
    assert {k: v.value for k, v in e.attributes.items()} == source_snapshot
    # Editing the variant does not change the source.
    fresh_session.set_value("ambitions", ["to emigrate"], variant.id)
    assert e.attributes["ambitions"].value == source_snapshot["ambitions"]


def test_variant_compare_and_persist(fresh_session, tmp_path):
    from character_generator.persistence.store import ProjectStore

    e, _ = _gen(fresh_session, depth="standard", seed=1)
    variant = fresh_session.create_variant(e.id, "Alt")
    fresh_session.set_value("ambitions", ["to sail the world"], variant.id)
    diffs = fresh_session.compare_variants(e.id, variant.id)
    assert any("ambitions" in d for d in diffs)
    # Persist both.
    path = tmp_path / "variants.json"
    ProjectStore().save(fresh_session.project, path)
    loaded = ProjectStore().load(path)
    assert loaded.get_entity(variant.id) is not None
    assert loaded.get_entity(e.id) is not None


def test_multiple_problems_across_domains(fresh_session):
    e, _ = _gen(fresh_session, depth="comprehensive", seed=3)
    domains = set()
    for _ in range(5):
        p = fresh_session.generate_personal_problem(e.id)
        domains.add(p.attributes["domain"].value)
    # Problems span multiple domains.
    assert len(domains) >= 2


def test_atomic_undo_redo_for_entity_creation(fresh_session):
    e, _ = _gen(fresh_session, depth="minimal", seed=1)
    assert not fresh_session.narrative_entities(e.id)
    p = fresh_session.generate_personal_problem(e.id)
    assert fresh_session.narrative_entities(e.id)
    fresh_session.undo()
    assert not fresh_session.narrative_entities(e.id)
    fresh_session.redo()
    assert len(fresh_session.narrative_entities(e.id)) == 1


def test_narrative_in_exports(fresh_session):
    from character_generator.persistence.export import export_json, export_markdown

    e, _ = _gen(fresh_session, depth="standard", seed=1)
    fresh_session.generate_personal_problem(e.id)
    js = export_json(fresh_session.project)
    assert '"type": "problem"' in js
    md = export_markdown(e, fresh_session.schema)
    assert "Desires" in md or "Ambitions" in md
