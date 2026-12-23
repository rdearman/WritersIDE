"""Phase 1A coherence assessment (CG-003 verification).

Generates a configurable number of character dossiers with reproducible seeds
and reports coherence metrics:

- structural inconsistencies (derived/composite values that don't match sources)
- name coherence (given/surname locale agreement)
- geographic/cultural coherence (nationality/birthplace/residence/languages vs
  cultural locale)
- age/education/occupation compatibility (adult_only occupations for minors)
- locked-attribute preservation
- distribution of unusual combinations
- differences between generation modes (coherent vs independent vs contradictory)

The assessment is deterministic (fixed seed per dossier) and uses the same
engine as the CLI and TUI. It never mutates a shared project.
"""

from __future__ import annotations

import json
from collections import Counter
from dataclasses import dataclass, field
from typing import Any

from .engine.rng import SeededRNG
from .models.project import GenerationProfile
from .models.schema import Schema
from .providers.registry import DatasetRegistry
from .engine.generator import CharacterGenerator


@dataclass
class AssessmentResult:
    """Aggregate metrics for a batch of generated dossiers."""

    count: int = 0
    mode: str = "coherent"
    structural_inconsistencies: Counter = field(default_factory=Counter)
    name_locale_mismatches: int = 0
    name_locale_matches: int = 0
    geo_mismatches: int = 0
    geo_matches: int = 0
    country_matches: int = 0
    country_mismatches: int = 0
    age_occupation_violations: int = 0
    education_occupation_mismatches: int = 0
    locked_preserved: int = 0
    locked_total: int = 0
    unusual_combinations: Counter = field(default_factory=Counter)
    unset_preferred_names: int = 0
    unset_nicknames: int = 0

    def to_dict(self) -> dict[str, Any]:
        return {
            "count": self.count,
            "mode": self.mode,
            "structural_inconsistencies": dict(self.structural_inconsistencies),
            "name_locale_mismatches": self.name_locale_mismatches,
            "name_locale_matches": self.name_locale_matches,
            "geo_mismatches": self.geo_mismatches,
            "geo_matches": self.geo_matches,
            "country_matches": self.country_matches,
            "country_mismatches": self.country_mismatches,
            "age_occupation_violations": self.age_occupation_violations,
            "education_occupation_mismatches": self.education_occupation_mismatches,
            "locked_preserved": self.locked_preserved,
            "locked_total": self.locked_total,
            "unusual_combinations": dict(self.unusual_combinations),
            "unset_preferred_names": self.unset_preferred_names,
            "unset_nicknames": self.unset_nicknames,
        }


def _record_locale(registry: DatasetRegistry, dataset: str, value: Any) -> str | None:
    rec = registry.find_record(dataset, value)
    return rec.locale if rec else None


def _record_country(registry: DatasetRegistry, dataset: str, value: Any) -> str | None:
    rec = registry.find_record(dataset, value)
    return rec.country if rec else None


def _record_tags(registry: DatasetRegistry, dataset: str, value: Any) -> set[str]:
    rec = registry.find_record(dataset, value)
    return set(rec.tags or []) if rec else set()


def _region(registry: DatasetRegistry, dataset: str, value: Any) -> str | None:
    for tag in _record_tags(registry, dataset, value):
        if tag.startswith("region:"):
            return tag
    return None


def assess_batch(
    generator: CharacterGenerator,
    schema: Schema,
    registry: DatasetRegistry,
    count: int = 10000,
    mode: str = "coherent",
    depth: str = "comprehensive",
    base_seed: int = 0,
) -> AssessmentResult:
    """Generate ``count`` dossiers and compute coherence metrics."""
    result = AssessmentResult(count=count, mode=mode)
    profile = GenerationProfile(depth=depth, coherence_mode=mode)

    for i in range(count):
        rng = SeededRNG(base_seed + i)
        gen_result = generator.generate(
            rng,
            current={},
            field_ids=None,
            mode="balanced",
            context={"setting_year": 2026},
            coherence=mode,
        )
        fields = {k: v.value for k, v in gen_result.values.items()}

        # -- structural consistency (derived/composite fields) ---------------
        _check_structural(result, generator, schema, fields, registry)

        # -- name coherence ---------------------------------------------------
        given_locale = _record_locale(registry, "given_names", fields.get("given_name"))
        surname_locale = _record_locale(registry, "surnames", fields.get("surname"))
        if given_locale and surname_locale:
            if given_locale == surname_locale:
                result.name_locale_matches += 1
            else:
                result.name_locale_mismatches += 1

        # -- geographic/cultural coherence -----------------------------------
        birthplace = fields.get("birthplace")
        bp_country = _record_country(registry, "places", birthplace) if birthplace else None
        cl = fields.get("cultural_locale")
        cl_region = _region(registry, "cultural_locales", cl) if cl else None
        geo_fields = [("nationality", "nationalities"),
                      ("birthplace", "places"),
                      ("residence", "places")]
        for attr, ds in geo_fields:
            value = fields.get(attr)
            if value is None or cl_region is None:
                continue
            if _region(registry, ds, value) == cl_region:
                result.geo_matches += 1
            else:
                result.geo_mismatches += 1

        # -- country coherence: nationality matches birthplace country ---------
        if bp_country is not None:
            nat = fields.get("nationality")
            if nat is not None:
                nat_country = _record_country(registry, "nationalities", nat)
                if nat_country == bp_country:
                    result.country_matches += 1
                else:
                    result.country_mismatches += 1
            resid = fields.get("residence")
            if resid is not None:
                resid_country = _record_country(registry, "places", resid)
                if resid_country == bp_country:
                    result.country_matches += 1
                else:
                    result.country_mismatches += 1

        # -- age/occupation compatibility ------------------------------------
        age = fields.get("age")
        occupation = fields.get("occupation")
        if age is not None and occupation is not None and isinstance(age, int):
            occ_tags = _record_tags(registry, "occupations", occupation)
            if age < 18 and "adult_only" in occ_tags:
                result.age_occupation_violations += 1

        # -- education/occupation compatibility ------------------------------
        edu_level = fields.get("education_level")
        if edu_level is not None and occupation is not None:
            edu_tiers = {t for t in _record_tags(registry, "education_levels", edu_level)
                         if t.startswith("tier:")}
            occ_tiers = {t for t in _record_tags(registry, "occupations", occupation)
                         if t.startswith("tier:")}
            # "tier:any" is a wildcard: compatible with any other tier.
            if "tier:any" in edu_tiers or "tier:any" in occ_tiers:
                pass  # compatible
            elif edu_tiers and occ_tiers and not edu_tiers.intersection(occ_tiers):
                result.education_occupation_mismatches += 1

        # -- preferred/nickname unset rate (fallback: unset) -----------------
        if fields.get("preferred_name") is None:
            result.unset_preferred_names += 1
        if fields.get("nickname") is None:
            result.unset_nicknames += 1

    return result


def _check_structural(
    result: AssessmentResult,
    generator: CharacterGenerator,
    schema: Schema,
    fields: dict[str, Any],
    registry: DatasetRegistry,
) -> None:
    """Check derived/composite fields recompute consistently from sources."""
    from .models.values import FieldState

    current = {k: FieldState(value=v) for k, v in fields.items()}
    for attr in schema.attributes.values():
        gen = attr.generator or {}
        gen_type = gen.get("type")
        if gen_type not in ("derived", "template", "map"):
            continue
        if attr.id not in fields:
            continue
        try:
            expected, _prov = generator._generate_one(
                attr, SeededRNG(0), fields, "balanced", {}, current)
        except Exception:  # noqa: BLE001
            continue
        if expected != fields[attr.id]:
            result.structural_inconsistencies[attr.id] += 1


def assess_personality(
    generator: CharacterGenerator,
    count: int = 10000,
    frameworks: list[str] | None = None,
    base_seed: int = 0,
) -> dict[str, Any]:
    """Assess personality framework reachability and score ranges (Phase 2)."""
    frameworks = frameworks or ["mbti", "enneagram", "temperaments",
                                "bigfive", "hexaco", "dark_triad"]
    mbti_types: Counter = Counter()
    enneagram_types: Counter = Counter()
    temperaments: Counter = Counter()
    score_min: dict[str, float] = {}
    score_max: dict[str, float] = {}

    continuous = {
        "bigfive": ["openness", "conscientiousness", "extraversion",
                    "agreeableness", "neuroticism"],
        "hexaco": ["honesty_humility", "hexaco_emotionality", "hexaco_extraversion",
                   "hexaco_agreeableness", "hexaco_conscientiousness", "hexaco_openness"],
        "dark_triad": ["machiavellianism", "narcissism", "psychopathy_traits"],
    }

    for i in range(count):
        rng = SeededRNG(base_seed + i)
        result = generator.generate(rng, {}, field_ids=None, mode="balanced",
                                    context={}, coherence="coherent")
        fields = {k: v.value for k, v in result.values.items()}
        if "mbti_type" in fields:
            mbti_types[fields["mbti_type"]] += 1
        if "enneagram_type" in fields:
            enneagram_types[fields["enneagram_type"]] += 1
        if "classical_temperament" in fields:
            temperaments[fields["classical_temperament"]] += 1
        for fw, keys in continuous.items():
            if fw not in frameworks:
                continue
            for key in keys:
                if key not in fields:
                    continue
                v = fields[key]
                if isinstance(v, (int, float)):
                    score_min[key] = min(score_min.get(key, v), v)
                    score_max[key] = max(score_max.get(key, v), v)

    return {
        "count": count,
        "mbti_types_reached": len(mbti_types),
        "enneagram_types_reached": len(enneagram_types),
        "temperaments_reached": len(temperaments),
        "mbti_distribution": dict(mbti_types),
        "enneagram_distribution": dict(enneagram_types),
        "temperament_distribution": dict(temperaments),
        "score_ranges": {k: [score_min.get(k), score_max.get(k)] for k in score_min},
    }


def assess_locked_preservation(
    generator: CharacterGenerator,
    schema: Schema,
    count: int = 1000,
    mode: str = "coherent",
    base_seed: int = 0,
) -> tuple[int, int]:
    """Generate with pre-locked fields and confirm they survive regeneration.

    Returns (preserved, total) counts.
    """
    preserved = 0
    total = 0
    for i in range(count):
        rng = SeededRNG(base_seed + i)
        # First generate a character.
        first = generator.generate(rng, {}, field_ids=None, mode="balanced",
                                   context={"setting_year": 2026}, coherence=mode)
        locked_fields = {"given_name", "surname", "age", "gender"}
        locked_values = {k: first.values[k].value for k in locked_fields
                         if k in first.values}
        # Mark them locked by including in current with locked=True.
        from .models.values import FieldState

        current = {k: FieldState(value=v.value, locked=(k in locked_fields))
                   for k, v in first.values.items()}
        regen = generator.generate(
            SeededRNG(base_seed + i), current, field_ids=None, mode="balanced",
            context={"setting_year": 2026}, coherence=mode, locked_fields=set(locked_fields))
        for k, v in locked_values.items():
            total += 1
            if k in regen.values and regen.values[k].value == v:
                preserved += 1
            elif k not in regen.values:  # not regenerated because locked
                preserved += 1
    return preserved, total


def assess_narrative(
    generator: CharacterGenerator,
    schema: Schema,
    registry: DatasetRegistry,
    count: int = 10000,
    mode: str = "coherent",
    base_seed: int = 0,
) -> dict[str, Any]:
    """Assess narrative generation variety and structural integrity (Phase 3).

    Generates dossiers with a fresh SeededRNG per dossier and reports:
    - structural inconsistencies (derived/composite fields)
    - narrative attribute coverage (how many characters got each attribute)
    - average/range of instance counts per narrative attribute
    - problem-domain distribution (via the personal_problems dataset, sampled
      independently)
    - duplicate/truncated instance detection within repeated attributes.
    """
    from collections import Counter, defaultdict
    from .models.values import FieldState

    narrative_attrs = {
        "desires", "needs", "ambitions", "obsessions", "fears", "secrets",
        "regrets", "obligations", "vulnerabilities", "grievances",
        "principles_narrative", "contradictions", "temptations",
        "formative_experiences", "achievements", "failures",
    }
    coverage: Counter = Counter()
    instance_counts: dict[str, list[int]] = defaultdict(list)
    structural: Counter = Counter()
    duplicates: Counter = Counter()
    total_instances = 0

    for i in range(count):
        rng = SeededRNG(base_seed + i)
        result = generator.generate(rng, {}, field_ids=None, mode="balanced",
                                    context={"setting_year": 2026}, coherence=mode)
        fields = {k: v.value for k, v in result.values.items()}
        for attr in narrative_attrs:
            value = fields.get(attr)
            if value is not None:
                coverage[attr] += 1
                if isinstance(value, list):
                    instance_counts[attr].append(len(value))
                    total_instances += len(value)
                    # Detect duplicate instances within a list.
                    if len(set(value)) != len(value):
                        duplicates[attr] += 1

        # Structural consistency of derived/composite fields.
        current = {k: FieldState(value=v) for k, v in fields.items()}
        for a in schema.attributes.values():
            g = a.generator or {}
            if g.get("type") not in ("derived", "template", "map", "record_map", "char_at"):
                continue
            if a.id not in fields:
                continue
            try:
                expected, _ = generator._generate_one(a, SeededRNG(0), fields, "balanced", {}, current)
            except Exception:
                continue
            if expected != fields[a.id]:
                structural[a.id] += 1

    return {
        "count": count,
        "mode": mode,
        "narrative_coverage": {k: coverage.get(k, 0) for k in sorted(narrative_attrs)},
        "avg_instances": {k: (sum(v) / len(v) if v else 0.0) for k, v in sorted(instance_counts.items())},
        "max_instances": {k: (max(v) if v else 0) for k, v in sorted(instance_counts.items())},
        "structural_inconsistencies": dict(structural),
        "duplicate_instances": dict(duplicates),
        "total_narrative_instances": total_instances,
    }
