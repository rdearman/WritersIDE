"""Phase 3A (CG-009): narrative specificity, structured objectives, automatic
problems, context sensitivity, competing interests."""

from __future__ import annotations

from collections import Counter

from character_generator.models.project import GenerationProfile
from character_generator.models.values import FieldState, Origin, Provenance


def test_structured_objectives_generated(fresh_session):
    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=1, frameworks=[]))
    objectives = [x for x in fresh_session.narrative_entities(e.id) if x.type == "objective"]
    assert objectives, "no objectives generated"
    obj = objectives[0]
    for key in ("title", "underlying_motivation", "desired_outcome", "priority",
                "urgency", "emotional_investment", "obstacles", "personal_stakes",
                "potential_consequences", "willingness_to_compromise"):
        assert key in obj.attributes, f"objective missing {key}"


def test_concrete_objectives_are_specific(fresh_session):
    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="comprehensive", seed=1, frameworks=[]))
    objectives = [x for x in fresh_session.narrative_entities(e.id) if x.type == "objective"]
    # Concrete objectives are specific, actionable phrases, not abstract motives.
    abstract = {"to feel safe and secure", "to be loved and accepted",
                "to create something lasting", "to make a difference to others"}
    for obj in objectives:
        assert obj.attributes["title"].value not in abstract


def test_depth_specific_problem_counts(fresh_session):
    ranges = {"minimal": (0, 0), "basic": (0, 1), "standard": (1, 3),
              "detailed": (3, 5), "comprehensive": (4, 7)}
    for depth, (lo, hi) in ranges.items():
        counts = []
        for i in range(20):
            e = fresh_session.create_character()
            fresh_session.generate_character(
                e.id, profile=GenerationProfile(depth=depth, seed=i, frameworks=[]))
            counts.append(len([x for x in fresh_session.narrative_entities(e.id) if x.type == "problem"]))
        assert min(counts) >= lo, f"{depth} min {min(counts)} < {lo}"
        assert max(counts) <= hi, f"{depth} max {max(counts)} > {hi}"


def test_problems_span_domains(fresh_session):
    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="comprehensive", seed=5, frameworks=[]))
    problems = [x for x in fresh_session.narrative_entities(e.id) if x.type == "problem"]
    domains = {p.attributes["domain"].value for p in problems}
    assert len(problems) >= 4
    assert len(domains) >= 2, f"problems too concentrated in one domain: {domains}"


def test_context_sensitive_generation(fresh_session):
    """Unemployed character favours financial/career problem domains vs baseline."""
    def measure(employment_status):
        domains = Counter()
        for i in range(150):
            e = fresh_session.create_character()
            if employment_status is not None:
                e.attributes["employment_status"] = FieldState(
                    value=employment_status, provenance=Provenance(Origin.MANUAL))
            p = fresh_session.generate_personal_problem(e.id)
            domains[p.attributes["domain"].value] += 1
        return domains

    ctx_domains = measure("unemployed")
    base_domains = measure(None)

    def fin_career_share(c):
        return (c["financial"] + c["career"]) / sum(c.values())

    # Unemployed context increases financial+career share over baseline.
    assert fin_career_share(ctx_domains) > fin_career_share(base_domains)


def test_competing_interests_generated(fresh_session):
    _, vals = _gen(fresh_session, depth="comprehensive", seed=2)
    assert "competing_interests" in vals
    assert isinstance(vals["competing_interests"], list)


def test_competing_interests_have_association_metadata(fresh_session):
    rec = fresh_session.registry.find_record(
        "competing_interests",
        "wants independence but depends financially on a family member")
    assert rec is not None
    assert rec.associations.get("type") == "competing_objectives"


def test_problems_editable_lockable_deletable(fresh_session):
    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="standard", seed=1, frameworks=[]))
    problems = [x for x in fresh_session.narrative_entities(e.id) if x.type == "problem"]
    p = problems[0]
    # Edit a problem attribute.
    p.attributes["severity"].value = 9
    assert p.attributes["severity"].value == 9
    # Lock a problem attribute.
    p.attributes["severity"].locked = True
    assert p.attributes["severity"].locked
    # Delete the problem.
    assert fresh_session.delete_narrative_entity(p.id)


def test_objective_persistence(fresh_session, tmp_path):
    from character_generator.persistence.store import ProjectStore

    e = fresh_session.create_character()
    fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth="detailed", seed=1, frameworks=[]))
    objectives = [x for x in fresh_session.narrative_entities(e.id) if x.type == "objective"]
    path = tmp_path / "obj.json"
    ProjectStore().save(fresh_session.project, path)
    loaded = ProjectStore().load(path)
    l_obj = loaded.get_entity(objectives[0].id)
    assert l_obj is not None
    assert l_obj.type == "objective"
    assert l_obj.attributes["title"].value == objectives[0].attributes["title"].value


def _gen(fresh_session, depth="comprehensive", seed=0, frameworks=None):
    e = fresh_session.create_character()
    vals = fresh_session.generate_character(
        e.id, profile=GenerationProfile(depth=depth, seed=seed, frameworks=frameworks or []))
    return e, {k: v.value for k, v in vals.items()}
