"""Application session: state, transactions, undo/redo and character operations.

A :class:`Session` holds the schema, dataset registry, rules, profiles, the
project (characters), and an undo/redo stack of atomic snapshots.

All mutating operations are transactional: they either fully succeed or leave
the project unchanged. Multi-field regeneration is one undo step.
"""

from __future__ import annotations

import copy
from dataclasses import dataclass, field
from typing import Any, Iterable, Mapping

from ..engine.generator import CharacterGenerator
from ..engine.rng import SeededRNG
from ..models.entity import Entity, new_id
from ..models.errors import ValidationError
from ..models.project import GenerationProfile, Project
from ..models.schema import Schema
from ..models.values import FieldState, Origin, Provenance
from ..providers.registry import DatasetRegistry


@dataclass
class _Snapshot:
    entities: list[Any]
    relationships: list[Any]


class Session:
    """Owns the project, engine and undo/redo history for a working session."""

    def __init__(
        self,
        schema: Schema,
        registry: DatasetRegistry,
        rules: dict[str, Any] | None = None,
        project: Project | None = None,
    ) -> None:
        self.schema = schema
        self.registry = registry
        self.rules = rules or {}
        self.project = project or Project(schema_id=schema.id, schema_version=schema.version)
        self.generator = CharacterGenerator(schema, registry, self.rules)
        self._undo: list[_Snapshot] = []
        self._redo: list[_Snapshot] = []
        self.current_character_id: str | None = None

    # -- character management ----------------------------------------------

    @property
    def characters(self) -> list[Entity]:
        return [e for e in self.project.entities if e.type == "character"]

    def get_character(self, entity_id: str | None = None) -> Entity:
        entity_id = entity_id or self.current_character_id
        if entity_id is None:
            if not self.characters:
                raise ValidationError("no character is selected")
            entity_id = self.characters[0].id
        entity = self.project.get_entity(entity_id)
        if entity is None or entity.type != "character":
            raise ValidationError(f"unknown character {entity_id!r}")
        return entity

    def create_character(self, profile: GenerationProfile | None = None) -> Entity:
        """Create a blank character and select it (one undo step)."""
        entity = Entity(id=new_id(), type="character")
        if profile is not None:
            entity.attributes["_profile"] = FieldState(
                value=profile.to_dict(), locked=True,
                provenance=Provenance(Origin.MANUAL))
        self._snapshot()
        self.project.add_entity(entity)
        self.current_character_id = entity.id
        self._redo.clear()
        return entity

    def select_character(self, entity_id: str) -> Entity:
        entity = self.get_character(entity_id)
        self.current_character_id = entity.id
        return entity

    def delete_character(self, entity_id: str) -> bool:
        entity = self.get_character(entity_id)
        self._snapshot()
        removed = self.project.remove_entity(entity.id)
        if self.current_character_id == entity.id:
            self.current_character_id = (
                self.characters[0].id if self.characters else None)
        self._redo.clear()
        return removed

    def duplicate_character(self, entity_id: str | None = None) -> Entity:
        """Duplicate a character with a fresh ID; source is never mutated."""
        source = self.get_character(entity_id)
        clone = source.clone_with_new_id()
        self._snapshot()
        self.project.add_entity(clone)
        self.current_character_id = clone.id
        self._redo.clear()
        return clone

    # -- generation ---------------------------------------------------------

    def generate_character(
        self,
        entity_id: str | None = None,
        profile: GenerationProfile | None = None,
        field_ids: list[str] | None = None,
    ) -> dict[str, FieldState]:
        """Generate fields on a character (all unlocked if field_ids is None).

        Returns the newly generated values. One undo step regardless of how
        many fields changed.
        """
        entity = self.get_character(entity_id)
        profile = profile or self._profile_of(entity)
        seed = profile.seed if profile.seed is not None else new_seed()
        rng = SeededRNG(seed)
        current = {k: v for k, v in entity.attributes.items()}
        # Initial values/constraints from the profile, plus derived settings.
        context = dict(profile.fields)
        context.update(self._profile_context(profile))
        targets = field_ids if field_ids is not None else self._fields_for_depth(profile.depth, profile.frameworks)
        result = self.generator.generate(
            rng,
            current=current,
            field_ids=targets,
            mode=profile.probability_mode,
            context=context,
            locked_fields=set(),
            coherence=profile.coherence_mode,
        )
        if not result.values and result.failed:
            raise ValidationError(
                "; ".join(f"{k}: {v}" for k, v in result.failed.items()))
        self._snapshot()
        for attr_id, state in result.values.items():
            entity.attributes[attr_id] = state
        entity.attributes["_seed"] = FieldState(
            value=seed, locked=True, provenance=Provenance(Origin.GENERATED, generator="seed"))
        # Persist the profile (incl. seed) so later regenerate operations reuse
        # the same seed and settings deterministically.
        entity.attributes["_profile"] = FieldState(
            value=profile.to_dict(), locked=True, provenance=Provenance(Origin.MANUAL))
        self._redo.clear()
        # Automatically generate structured personal problems and objectives
        # according to depth (Phase 3 / CG-009). This is done after the field
        # snapshot so problems are part of the same atomic operation.
        self._generate_narrative_entities_for_depth(entity, profile.depth, seed)
        return result.values

    def regenerate_field(
        self,
        attr_id: str,
        entity_id: str | None = None,
        mode: str | None = None,
        include_dependents: bool = False,
    ) -> dict[str, FieldState]:
        """Regenerate a single field (and optionally its unlocked dependants).

        Locked fields are never overwritten. One undo step.
        """
        entity = self.get_character(entity_id)
        attr = self.schema.get(attr_id)
        current = entity.attributes
        if current.get(attr_id) is not None and current[attr_id].locked:
            raise ValidationError(f"field {attr_id!r} is locked")

        targets = [attr_id]
        if include_dependents:
            targets += self._dependants_of(attr_id)

        profile = self._profile_of(entity)
        seed = profile.seed if profile.seed is not None else new_seed()
        rng = SeededRNG(seed)
        result = self.generator.generate(
            rng, current=dict(current), field_ids=targets,
            mode=mode or profile.probability_mode,
            context=self._profile_context(profile), locked_fields=set(),
            coherence=profile.coherence_mode)
        self._snapshot()
        for a_id, state in result.values.items():
            entity.attributes[a_id] = state
        self._mark_dependants_stale(attr_id, entity, exclude=targets)
        self._redo.clear()
        return result.values

    def regenerate_all(
        self, entity_id: str | None = None, mode: str | None = None
    ) -> dict[str, FieldState]:
        """Regenerate all unlocked fields (locked values survive)."""
        entity = self.get_character(entity_id)
        profile = self._profile_of(entity)
        seed = profile.seed if profile.seed is not None else new_seed()
        rng = SeededRNG(seed)
        targets = self._fields_for_depth(profile.depth, profile.frameworks)
        result = self.generator.generate(
            rng, current=dict(entity.attributes), field_ids=targets,
            mode=mode or profile.probability_mode,
            context=self._profile_context(profile), locked_fields=set(),
            coherence=profile.coherence_mode)
        self._snapshot()
        for attr_id, state in result.values.items():
            entity.attributes[attr_id] = state
        self._redo.clear()
        return result.values

    # -- editing / locking --------------------------------------------------

    def set_value(
        self, attr_id: str, value: Any, entity_id: str | None = None,
        force: bool = False, origin: Origin = Origin.MANUAL,
    ) -> FieldState:
        """Manually set a field value.

        If the field is locked, ``force`` (explicit unlock intent) is required.
        Marks dependent fields stale but never silently overwrites them.
        """
        entity = self.get_character(entity_id)
        attr = self.schema.get(attr_id)
        current = entity.attributes.get(attr_id)
        if current is not None and current.locked and not force:
            raise ValidationError(f"field {attr_id!r} is locked")
        self._snapshot()
        state = FieldState(value=value, locked=force or (current.locked if current else False),
                           provenance=Provenance(origin))
        if current is not None and current.locked:
            # Preserve explicit lock kind when forcing through a locked field.
            state.mark_explicit_lock()
        entity.attributes[attr_id] = state
        self._recalc_derived(attr_id, entity)
        self._mark_dependants_stale(attr_id, entity)
        self._redo.clear()
        return state

    def clear_value(self, attr_id: str, entity_id: str | None = None, force: bool = False) -> None:
        entity = self.get_character(entity_id)
        current = entity.attributes.get(attr_id)
        if current is not None and current.locked and not force:
            raise ValidationError(f"field {attr_id!r} is locked")
        self._snapshot()
        entity.attributes.pop(attr_id, None)
        self._recalc_derived(attr_id, entity)
        self._mark_dependants_stale(attr_id, entity)
        self._redo.clear()

    def set_lock(self, attr_id: str, locked: bool, entity_id: str | None = None) -> None:
        """Lock or unlock an attribute, with schema-driven dependency locking.

        Locking a *composite* attribute (one marked ``composite: true`` with
        ``constituents``) also applies *inherited* locks to its constituent
        attributes to preserve consistency (CG-002). Unlocking the composite
        releases only those inherited locks; independently applied explicit
        constituent locks are preserved.
        """
        entity = self.get_character(entity_id)
        attr = self.schema.get(attr_id)
        self._snapshot()
        current = entity.attributes.get(attr_id)
        if current is None:
            current = FieldState(
                value=None, locked=locked, provenance=Provenance(Origin.UNSET))
            entity.attributes[attr_id] = current
        else:
            current.locked = locked
        if locked:
            current.mark_explicit_lock()
        else:
            current.mark_unlocked()

        # Propagate inherited locks to/from constituents of a composite.
        if locked and attr.composite:
            for constituent_id in attr.constituents:
                self._apply_inherited_lock(entity, constituent_id, attr_id)
        elif not locked and attr.composite:
            for constituent_id in attr.constituents:
                self._release_inherited_lock(entity, constituent_id, attr_id)

        self._redo.clear()

    def _apply_inherited_lock(self, entity: Entity, attr_id: str, source: str) -> None:
        """Apply an inherited lock from a composite ``source`` to ``attr_id``."""
        self.schema.get(attr_id)
        state = entity.attributes.get(attr_id)
        if state is None:
            state = FieldState(value=None, locked=False, provenance=Provenance(Origin.UNSET))
            entity.attributes[attr_id] = state
        state.mark_inherited_lock(source)

    def _release_inherited_lock(self, entity: Entity, attr_id: str, source: str) -> None:
        """Release an inherited lock from ``source``; keep explicit locks."""
        state = entity.attributes.get(attr_id)
        if state is None:
            return
        state.release_inherited(source)

    def lock_category(self, category_id: str, locked: bool, entity_id: str | None = None) -> None:
        entity = self.get_character(entity_id)
        self._snapshot()
        for attr in self.schema.attributes_in_category(category_id):
            current = entity.attributes.get(attr.id)
            if current is None:
                entity.attributes[attr.id] = FieldState(
                    value=None, locked=locked, provenance=Provenance(Origin.UNSET))
            else:
                current.locked = locked
        self._redo.clear()

    # -- alternatives -------------------------------------------------------

    def alternatives(
        self, attr_id: str, count: int = 10, entity_id: str | None = None,
        mode: str | None = None,
    ) -> tuple[list[Any], bool]:
        """Generate candidate values without modifying the character.

        Returns (candidates, exhausted). Locked fields still return suggestions;
        acceptance is a separate explicit operation.
        """
        entity = self.get_character(entity_id)
        self.schema.get(attr_id)
        profile = self._profile_of(entity)
        seed = profile.seed if profile.seed is not None else new_seed()
        rng = SeededRNG(seed)
        return self.generator.alternatives_detail(
            attr_id, rng, dict(entity.attributes), count=count,
            mode=mode or profile.probability_mode, context=dict(profile.fields))

    def accept_alternative(
        self, attr_id: str, value: Any, entity_id: str | None = None,
    ) -> FieldState:
        """Accept a chosen alternative (undoable)."""
        entity = self.get_character(entity_id)
        current = entity.attributes.get(attr_id)
        if current is not None and current.locked:
            raise ValidationError(f"field {attr_id!r} is locked; unlock before accepting")
        self._snapshot()
        state = FieldState(value=value, locked=False,
                           provenance=Provenance(Origin.GENERATED, generator="alternative"))
        entity.attributes[attr_id] = state
        self._recalc_derived(attr_id, entity)
        self._mark_dependants_stale(attr_id, entity)
        self._redo.clear()
        return state

    # -- undo/redo ----------------------------------------------------------

    def undo(self) -> bool:
        if not self._undo:
            return False
        snapshot = self._undo.pop()
        self._redo.append(self._capture())
        self._restore(snapshot)
        return True

    def redo(self) -> bool:
        if not self._redo:
            return False
        snapshot = self._redo.pop()
        self._undo.append(self._capture())
        self._restore(snapshot)
        return True

    @property
    def can_undo(self) -> bool:
        return bool(self._undo)

    @property
    def can_redo(self) -> bool:
        return bool(self._redo)

    # -- helpers ------------------------------------------------------------

    def _profile_of(self, entity: Entity) -> GenerationProfile:
        raw = entity.attributes.get("_profile")
        if raw is not None and isinstance(raw.value, dict):
            return GenerationProfile.from_dict(raw.value)
        return GenerationProfile()

    def _fields_for_depth(self, depth: str, frameworks: list[str] | None = None) -> list[str]:
        """Return attribute IDs to populate at the given depth (spec §6).

        Depth selects *which fields to populate*, not a different storage
        schema. An attribute is populated if its ``depth`` map marks that
        level True, or if it has no depth map entry (default: included for
        minimal and above). The ``custom`` depth populates all fields.

        Personality framework attributes are only populated when their
        ``framework`` is present in ``frameworks`` (or has no framework).
        """
        frameworks = set(frameworks or ())
        if depth == "custom":
            return [
                a.id for a in self.schema.attributes.values()
                if a.applicable and (a.framework is None or a.framework in frameworks)
            ]
        out: list[str] = []
        for attr in self.schema.attributes.values():
            if not attr.applicable:
                continue
            if attr.framework is not None and attr.framework not in frameworks:
                continue
            flags = attr.depth or {}
            if not flags:
                out.append(attr.id)
                continue
            if flags.get(depth, False):
                out.append(attr.id)
        return out

    @staticmethod
    def _profile_context(profile: GenerationProfile) -> dict[str, Any]:
        """Build the generation context from profile settings.

        The setting year is derived: dates/ages are relative to the fictional
        setting. Birth year is computed from age and setting year later.
        """
        context: dict[str, Any] = dict(profile.fields)
        if profile.setting_year is not None:
            context["setting_year"] = profile.setting_year
        else:
            context["setting_year"] = 2026  # provisional default; overridden by profile
        if profile.locale is not None:
            context["locale"] = profile.locale
        if profile.genre is not None:
            context["genre"] = profile.genre
        if profile.gender is not None:
            context["gender"] = profile.gender
        if profile.age_min is not None:
            context["age_min"] = profile.age_min
        if profile.age_max is not None:
            context["age_max"] = profile.age_max
        return context

    def _dependants_of(self, attr_id: str) -> list[str]:
        out = []
        for attr in self.schema.attributes.values():
            if attr_id in attr.dependencies:
                out.append(attr.id)
            rule = self.rules.get(attr.id)
            if rule is not None and attr_id in rule.depends_on:
                out.append(attr.id)
        return sorted(set(out))

    def _mark_dependants_stale(self, attr_id: str, entity: Entity, exclude: Iterable[str] = ()) -> None:
        exclude = set(exclude)
        for dep in self._dependants_of(attr_id):
            if dep in exclude:
                continue
            current = entity.attributes.get(dep)
            if current is not None and current.is_set:
                current.stale = True

    def _recalc_derived(self, attr_id: str, entity: Entity) -> None:
        """Recalculate derived/template/map attributes whose sources changed.

        When a source attribute changes, unlocked derived dependants are
        recomputed immediately (CG-002: "derived attributes must be
        recalculated appropriately when their source attributes change").
        Locked derived attributes are left untouched but marked stale.
        """
        for dep_id in self._dependants_of(attr_id):
            dep_attr = self.schema.get(dep_id)
            gen = dep_attr.generator or {}
            gen_type = gen.get("type")
            if gen_type not in ("derived", "template", "map"):
                continue
            state = entity.attributes.get(dep_id)
            if state is not None and state.locked:
                state.stale = True
                continue
            values = {k: v.value for k, v in entity.attributes.items() if v.is_set}
            try:
                value, prov = self.generator._generate_one(
                    dep_attr, SeededRNG(0), values, "balanced", {}, entity.attributes)
            except ValidationError:
                continue
            entity.attributes[dep_id] = FieldState(
                value=value, locked=False, provenance=prov, stale=False)

    def detect_conflicts(self, entity_id: str | None = None) -> list[str]:
        """Return a list of conflicting locked-value reports (CG-002).

        A conflict is reported when a derived/composite attribute is locked and
        its current value no longer matches what would be derived from its
        (also locked, or changed) sources. This never mutates state.
        """
        entity = self.get_character(entity_id)
        conflicts: list[str] = []
        values = {k: v.value for k, v in entity.attributes.items() if v.is_set}
        for attr in self.schema.attributes.values():
            gen = attr.generator or {}
            gen_type = gen.get("type")
            if gen_type not in ("derived", "template", "map"):
                continue
            state = entity.attributes.get(attr.id)
            if state is None or not state.is_set:
                continue
            if not state.locked:
                continue
            try:
                expected, _prov = self.generator._generate_one(
                    attr, SeededRNG(0), values, "balanced", {}, entity.attributes)
            except ValidationError:
                continue
            if expected != state.value:
                conflicts.append(
                    f"{attr.id!r} is locked to {state.value!r} but its sources "
                    f"would derive {expected!r}")
        return conflicts

    def _snapshot(self) -> None:
        self._undo.append(self._capture())
        # Bound the undo history to avoid unbounded growth.
        if len(self._undo) > 500:
            self._undo.pop(0)

    def _capture(self) -> _Snapshot:
        entities = [
            Entity(id=e.id, type=e.type, owner_id=e.owner_id,
                   attributes={k: v.clone() for k, v in e.attributes.items()})
            for e in self.project.entities
        ]
        relationships = copy.deepcopy(self.project.relationships)
        return _Snapshot(entities=entities, relationships=relationships)

    def _restore(self, snapshot: _Snapshot) -> None:
        """Restore a snapshot, preserving object identity for surviving entities.

        Entities are matched by stable ID and mutated in place so that external
        references (e.g. the TUI's selected entity) remain valid across undo/redo.
        """
        current_by_id = {e.id: e for e in self.project.entities}
        restored: list[Entity] = []
        for snap_entity in snapshot.entities:
            existing = current_by_id.get(snap_entity.id)
            if existing is not None:
                # Mutate in place to preserve identity.
                existing.type = snap_entity.type
                existing.owner_id = snap_entity.owner_id
                existing.attributes = {k: v.clone() for k, v in snap_entity.attributes.items()}
                restored.append(existing)
            else:
                restored.append(snap_entity)
        self.project.entities = restored
        self.project.relationships = snapshot.relationships

    # -- narrative entities (Phase 3) ---------------------------------------

    def narrative_entities(self, entity_id: str | None = None) -> list[Entity]:
        """Return the narrative sub-entities owned by a character."""
        entity = self.get_character(entity_id)
        return [e for e in self.project.entities if e.owner_id == entity.id]

    def create_narrative_entity(
        self,
        entity_type: str,
        attributes: dict[str, Any] | None = None,
        entity_id: str | None = None,
        snapshot: bool = True,
    ) -> Entity:
        """Create a structured narrative entity (problem/secret/experience) owned
        by the character. Returns the new entity.

        ``snapshot`` controls whether this is one undo step. Batch generation
        (during character generation) passes ``snapshot=False`` so the whole
        character is one atomic operation.
        """
        owner = self.get_character(entity_id)
        entity = Entity(id=new_id(), type=entity_type, owner_id=owner.id)
        for attr_id, value in (attributes or {}).items():
            entity.attributes[attr_id] = FieldState(
                value=value, locked=False,
                provenance=Provenance(Origin.GENERATED))
        if snapshot:
            self._snapshot()
        self.project.add_entity(entity)
        self._redo.clear()
        return entity

    def generate_personal_problem(
        self, entity_id: str | None = None, rng: SeededRNG | None = None
    ) -> Entity:
        """Generate a structured personal problem entity.

        The problem title/domain come from the personal_problems dataset; the
        numeric/structured attributes (severity, urgency, visibility, etc.) are
        generated declaratively via the problem definition below.
        """
        import random as _random

        owner = self.get_character(entity_id)
        if rng is None:
            rng = SeededRNG(new_seed())
        value = self._select_personal_problem(owner, rng)
        rec = self.registry.find_record("personal_problems", value)
        assoc = rec.associations if rec is not None else {}
        desired_resolution = self.registry.select("desired_outcomes", rng, mode="balanced")
        attrs: dict[str, Any] = {
            "title": value,
            "category": assoc.get("category", "Personal"),
            "domain": assoc.get("domain", "personal"),
            "description": f"A current personal problem: {value}.",
            "severity": rng.randint(3, 9),
            "urgency": rng.randint(2, 8),
            "visibility": rng.choice(["Private", "Known to a few", "Public"]),
            "origin": rng.choice(["Self-inflicted", "External", "Inherited", "Circumstantial"]),
            "controllability": rng.choice(["Full", "Partial", "Minimal"]),
            "emotional_investment": rng.randint(4, 10),
            "desired_resolution": desired_resolution,
            "potential_consequences": _sample_values(self.registry, "consequences", rng, 1, 2),
            "obstacles": _sample_values(self.registry, "obstacles", rng, 1, 2),
        }
        return self.create_narrative_entity("problem", attrs, owner.id, snapshot=False)

    def _select_personal_problem(self, owner: Entity, rng: SeededRNG) -> Any:
        """Select a personal problem, biased by character context (Phase 3A).

        Context rules in ``rules/narrative_context.yaml`` boost ``domain:``
        weights (e.g. an unemployed character → financial/career problems more
        likely). Remains probabilistic; no rigid stereotypes.
        """
        records = self.registry.get("personal_problems")
        weights: dict[str, float] = {}
        # Base weight 1 per record; context boosts apply multiplicatively.
        boosts = self._narrative_context_boosts(owner)
        for rec in records:
            w = rec.weight
            domain = (rec.associations or {}).get("domain", "personal")
            if domain in boosts:
                w = w * boosts[domain]
            weights[rec.value] = w
        values = [rec.value for rec in records]
        ws = [weights[v] for v in values]
        return rng.weighted_choice(list(zip(values, ws)), mode="balanced")

    def _narrative_context_boosts(self, owner: Entity) -> dict[str, float]:
        """Compute domain boosts from character context (Phase 3A).

        Uses the declarative context rules via the rule engine where possible.
        """
        boosts: dict[str, float] = {}
        values = {k: v.value for k, v in owner.attributes.items() if v.is_set}
        ctx_rule = self.rules.get("personal_problems_context")
        if ctx_rule is not None:
            actions = ctx_rule.evaluate(values)
            boost_tags = actions.get("boost_tags", {})
            for tag, factor in boost_tags.items():
                if tag.startswith("domain:"):
                    domain = tag[len("domain:"):]
                    boosts[domain] = max(boosts.get(domain, 1.0), float(factor))
        return boosts

    def generate_objective(
        self, entity_id: str | None = None, rng: SeededRNG | None = None
    ) -> Entity:
        """Generate a structured personal objective entity (CG-009).

        The title/motivation/domain come from the concrete_objectives dataset;
        the remaining structured attributes are generated as creative heuristics.
        """
        owner = self.get_character(entity_id)
        if rng is None:
            rng = SeededRNG(new_seed())
        value = self.registry.select("concrete_objectives", rng, mode="balanced")
        rec = self.registry.find_record("concrete_objectives", value)
        assoc = rec.associations if rec is not None else {}
        # Populate meaningful obstacles/stakes/consequences/desired outcome.
        obstacles = _sample_values(self.registry, "obstacles", rng, 1, 2)
        stakes = _sample_values(self.registry, "personal_stakes", rng, 1, 2)
        consequences = _sample_values(self.registry, "consequences", rng, 1, 2)
        desired_outcome = self.registry.select("desired_outcomes", rng, mode="balanced")
        attrs: dict[str, Any] = {
            "title": value,
            "underlying_motivation": assoc.get("motivation", "personal"),
            "domain": assoc.get("domain", "personal"),
            "description": f"A concrete objective: {value}.",
            "desired_outcome": desired_outcome,
            "priority": rng.randint(4, 10),
            "urgency": rng.randint(2, 9),
            "emotional_investment": rng.randint(4, 10),
            "obstacles": obstacles,
            "personal_stakes": stakes,
            "potential_consequences": consequences,
            "willingness_to_compromise": rng.choice(["Low", "Moderate", "High"]),
            "associated_entities": [],
        }
        return self.create_narrative_entity("objective", attrs, owner.id, snapshot=False)

    def generate_problems_for_depth(
        self, depth: str, entity_id: str | None = None, rng: SeededRNG | None = None
    ) -> list[Entity]:
        """Automatically generate personal problems according to depth (CG-009).

        Configurable defaults: minimal 0, basic 0–1, standard 1–3, detailed
        3–5, comprehensive 4–7. These are soft targets, not hard limits.
        """
        owner = self.get_character(entity_id)
        if rng is None:
            rng = SeededRNG(new_seed())
        ranges = {
            "minimal": (0, 0),
            "basic": (0, 1),
            "standard": (1, 3),
            "detailed": (3, 5),
            "comprehensive": (4, 7),
        }
        lo, hi = ranges.get(depth, (1, 3))
        count = rng.randint(lo, hi)
        generated: list[Entity] = []
        existing_titles = {
            e.attributes["title"].value
            for e in self.narrative_entities(owner.id)
            if e.type == "problem" and "title" in e.attributes
        }
        attempts = 0
        while len(generated) < count and attempts < count * 3 + 10:
            attempts += 1
            problem = self.generate_personal_problem(owner.id, rng=rng)
            title = problem.attributes.get("title")
            if title is not None and title.value in existing_titles:
                # Avoid duplicate problem titles within a character.
                self.project.remove_entity(problem.id)
                continue
            if title is not None:
                existing_titles.add(title.value)
            generated.append(problem)
        return generated

    def _generate_narrative_entities_for_depth(
        self, entity: Entity, depth: str, seed: int
    ) -> None:
        """Generate structured problems and objectives for a character based on
        depth (Phase 3 / CG-009). Runs as part of generate_character."""
        rng = SeededRNG(seed ^ 0x5EED)
        self.generate_problems_for_depth(depth, entity.id, rng=rng)
        # Objectives for standard and above.
        objective_ranges = {
            "minimal": (0, 0),
            "basic": (0, 0),
            "standard": (1, 2),
            "detailed": (2, 3),
            "comprehensive": (3, 4),
        }
        olo, ohi = objective_ranges.get(depth, (0, 0))
        obj_count = rng.randint(olo, ohi)
        for _ in range(obj_count):
            self.generate_objective(entity.id, rng=rng)

    def delete_narrative_entity(self, narrative_id: str) -> bool:
        entity = self.project.get_entity(narrative_id)
        if entity is None or entity.type == "character":
            return False
        self._snapshot()
        removed = self.project.remove_entity(narrative_id)
        self._redo.clear()
        return removed

    def generate_related_entity(
        self,
        entity_type: str,
        related_to: str | None = None,
        entity_id: str | None = None,
        rng: SeededRNG | None = None,
    ) -> Entity:
        """Generate a narrative entity associated with an existing one (Phase 3
        context-sensitive generation).

        ``entity_type`` selects the narrative element dataset (e.g. "secret",
        "formative_experience", "obstacle", "consequence", "temptation").
        ``related_to`` is the id of an existing narrative entity (the target).
        The generated entity carries a ``related_to`` attribute linking it.
        """
        owner = self.get_character(entity_id)
        if rng is None:
            rng = SeededRNG(new_seed())
        dataset_map = {
            "secret": "secrets",
            "formative_experience": "formative_experiences",
            "obstacle": "obstacles",
            "consequence": "consequences",
            "temptation": "temptations",
            "contradiction": "contradictions",
            "grievance": "grievances",
        }
        dataset = dataset_map.get(entity_type)
        attrs: dict[str, Any] = {}
        if dataset and self.registry.has(dataset):
            value = self.registry.select(dataset, rng, mode="balanced")
            attrs["title"] = value
        else:
            attrs["title"] = entity_type.replace("_", " ").title()
        attrs["related_to"] = related_to
        # Optional numeric/structural fields for problem-like entities.
        if entity_type in ("obstacle", "consequence"):
            attrs["severity"] = rng.randint(2, 9)
        return self.create_narrative_entity(entity_type, attrs, owner.id)

    def generate_narrative_instance(
        self,
        attr_id: str,
        entity_id: str | None = None,
        rng: SeededRNG | None = None,
    ) -> Any:
        """Generate one additional instance of a repeated narrative attribute.

        Appends a single newly generated value to the existing list (or starts a
        new list) without regenerating the whole character (Phase 3).
        """
        entity = self.get_character(entity_id)
        self.schema.get(attr_id)
        if rng is None:
            rng = SeededRNG(new_seed())
        result = self.generator.generate(
            rng, current=dict(entity.attributes), field_ids=[attr_id],
            mode="balanced", context={}, coherence="coherent")
        if attr_id not in result.values:
            raise ValidationError(f"could not generate {attr_id!r}")
        new_values = result.values[attr_id].value
        if not isinstance(new_values, list):
            new_values = [new_values]
        self._snapshot()
        existing = entity.attributes.get(attr_id)
        current_list = list(existing.value) if existing is not None and isinstance(existing.value, list) else []
        for v in new_values:
            if v not in current_list:
                current_list.append(v)
        entity.attributes[attr_id] = FieldState(
            value=current_list, locked=False, provenance=Provenance(Origin.GENERATED))
        self._redo.clear()
        return new_values

    # -- character variants (Phase 3) ---------------------------------------

    def create_variant(self, entity_id: str | None = None, name: str = "") -> Entity:
        """Create a named variant of a character (fresh ID; source unmodified)."""
        source = self.get_character(entity_id)
        clone = source.clone_with_new_id()
        self._snapshot()
        clone.attributes["_variant_of"] = FieldState(
            value=source.id, locked=True, provenance=Provenance(Origin.MANUAL))
        clone.attributes["_variant_name"] = FieldState(
            value=name or f"Variant of {source.attributes.get('full_name').value if source.attributes.get('full_name') else source.id[:8]}",
            locked=False, provenance=Provenance(Origin.MANUAL))
        self.project.add_entity(clone)
        self.current_character_id = clone.id
        self._redo.clear()
        return clone

    def variant_source_id(self, entity_id: str | None = None) -> str | None:
        entity = self.get_character(entity_id)
        state = entity.attributes.get("_variant_of")
        return state.value if state is not None else None

    def compare_variants(self, a_id: str, b_id: str) -> list[str]:
        """Return a list of differences between two character variants."""
        a = self.get_character(a_id)
        b = self.get_character(b_id)
        diffs = []
        all_keys = set(a.attributes) | set(b.attributes)
        for key in sorted(all_keys):
            if key.startswith("_"):
                continue
            av = a.attributes.get(key)
            bv = b.attributes.get(key)
            aval = av.value if av is not None else None
            bval = bv.value if bv is not None else None
            if aval != bval:
                diffs.append(f"{key}: {aval!r} -> {bval!r}")
        return diffs


def new_seed() -> int:
    """Return a random 32-bit seed without touching the engine's isolated RNG."""
    import random

    return random.SystemRandom().randrange(0, 2**32)


def _sample_values(
    registry: DatasetRegistry,
    dataset: str,
    rng: SeededRNG,
    lo: int,
    hi: int,
) -> list[str]:
    """Sample distinct values from a dataset (Phase 3A helper)."""
    if not registry.has(dataset):
        return []
    count = rng.randint(lo, hi)
    records = registry.get(dataset)
    values = [r.value for r in records]
    if len(values) < count:
        count = len(values)
    return rng.sample(values, count)
