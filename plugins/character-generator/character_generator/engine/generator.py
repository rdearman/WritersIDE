"""The generic generation engine (specification §5).

The generator interprets schema attribute definitions and produces values using
declarative primitives. It is UI-agnostic: no Textual or WIDE imports.

Primitives (whitelisted in models/schema.py ``GENERATOR_TYPES``):

- ``constant`` / ``manual``: fixed or author-supplied value
- ``uniform`` / ``weighted``: dataset selection
- ``integer_range`` / ``decimal_range``: uniform numeric range
- ``normal``: bounded normal distribution (mean, stddev, min, max)
- ``multiple``: repeated distinct selection
- ``derived``: value derived from another field/expression subset
- ``template``: compose field values into a string
- ``conditional``: selection governed by rules
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field
from typing import Any, Mapping

from ..models.errors import ValidationError
from ..models.schema import AttributeDefinition, Schema
from ..models.values import AttrType, Cardinality, FieldState, Origin, Provenance
from ..providers.registry import DatasetRegistry
from .dependency import DependencyGraph
from .rng import SeededRNG
from .rules import Rule, parse_rule

MAX_RETRIES = 20  # bounded retries for unsatisfiable generation


@dataclass
class GenerationResult:
    """Outcome of a generation call.

    ``values`` maps attribute id -> FieldState (only fields actually changed).
    ``warnings`` and ``diagnostics`` record soft warnings and unmet requests.
    ``failed`` maps attribute id -> reason for fields that could not be generated.
    """

    values: dict[str, FieldState] = field(default_factory=dict)
    warnings: list[str] = field(default_factory=list)
    diagnostics: list[str] = field(default_factory=list)
    failed: dict[str, str] = field(default_factory=dict)


class CharacterGenerator:
    """Generates attribute values for an entity according to a schema."""

    def __init__(
        self,
        schema: Schema,
        registry: DatasetRegistry,
        rules: dict[str, Rule] | None = None,
    ) -> None:
        self.schema = schema
        self.registry = registry
        self.rules: dict[str, Rule] = {}
        if rules:
            self.rules.update(rules)

    # -- entry points -------------------------------------------------------

    def generate(
        self,
        rng: SeededRNG,
        current: dict[str, FieldState],
        field_ids: list[str] | None = None,
        mode: str = "balanced",
        context: Mapping[str, Any] | None = None,
        locked_fields: set[str] | None = None,
        coherence: str = "coherent",
    ) -> GenerationResult:
        """Generate values for the requested fields (all if ``field_ids`` is None).

        Locked fields are never overwritten. Generation proceeds in dependency
        order so derived/conditional fields see fresh values.

        ``coherence`` selects how soft probabilistic associations are applied:
        ``coherent`` (default) boosts associated candidates, ``independent``
        ignores associations, ``contradictory`` inverts them (favours
        mismatches). Hard structural constraints always apply.
        """
        ctx = dict(context or {})
        locked = set(locked_fields or ())
        # Honour per-field lock state in current values.
        locked |= {k for k, v in current.items() if v.locked}

        target = self._resolve_targets(field_ids, current)
        order = self._generation_order(target)
        target_set = set(target)

        result = GenerationResult()
        values: dict[str, Any] = {k: v.value for k, v in current.items() if v.is_set}
        values.update(ctx)

        for attr_id in order:
            # Only generate the requested targets; dependency nodes that are not
            # themselves requested (e.g. cross-depth associations) supply values
            # for filtering but are not generated here.
            if attr_id not in target_set:
                continue
            if attr_id in locked:
                continue
            attr = self.schema.get(attr_id)
            try:
                value, prov = self._generate_one(
                    attr, rng, values, mode, ctx, current, coherence)
                if value is _UNSET:
                    continue
                values[attr_id] = value
                result.values[attr_id] = FieldState(
                    value=value,
                    locked=False,
                    provenance=prov,
                    stale=False,
                )
            except ValidationError as exc:
                result.failed[attr_id] = str(exc)
                result.diagnostics.append(f"{attr_id}: {exc}")

        return result

    def alternatives(
        self,
        attr_id: str,
        rng: SeededRNG,
        current: dict[str, FieldState],
        count: int = 10,
        mode: str = "balanced",
        context: Mapping[str, Any] | None = None,
    ) -> list[Any]:
        """Generate distinct candidate values for a single attribute.

        The character is not modified. Duplicates are avoided where possible;
        if fewer unique candidates exist, a smaller list is returned (with a
        diagnostic available via ``exhausted`` signalling — see
        :meth:`alternatives_detail`).
        """
        attr = self.schema.get(attr_id)
        values = {k: v.value for k, v in current.items() if v.is_set}
        values.update(context or {})
        seen: set[Any] = set()
        out: list[Any] = []
        for _ in range(count * 3 + MAX_RETRIES):
            if len(out) >= count:
                break
            try:
                value, _prov = self._generate_one(attr, rng, values, mode, context or {}, current)
            except ValidationError:
                continue
            key = _hashable(value)
            if key not in seen:
                seen.add(key)
                out.append(value)
        return out

    def alternatives_detail(
        self,
        attr_id: str,
        rng: SeededRNG,
        current: dict[str, FieldState],
        count: int = 10,
        mode: str = "balanced",
        context: Mapping[str, Any] | None = None,
    ) -> tuple[list[Any], bool]:
        """Like :meth:`alternatives`, returning (candidates, exhausted).

        ``exhausted`` is True when fewer than ``count`` unique candidates could
        be produced (i.e. the candidate pool was exhausted).
        """
        candidates = self.alternatives(attr_id, rng, current, count, mode, context)
        return candidates, len(candidates) < count

    # -- internals ----------------------------------------------------------

    def _resolve_targets(
        self, field_ids: list[str] | None, current: dict[str, FieldState]
    ) -> list[str]:
        if field_ids is None:
            targets = [a.id for a in self.schema.attributes.values() if a.applicable]
        else:
            targets = []
            for fid in field_ids:
                self.schema.get(fid)  # validate existence
                targets.append(fid)
        return targets

    def _generation_order(self, targets: list[str]) -> list[str]:
        graph = DependencyGraph()
        known = set(self.schema.attributes)
        for attr in self.schema.attributes.values():
            if attr.id in targets:
                graph.add_node(attr.id)
                # Only attribute dependencies participate in the graph. Other
                # dependencies (e.g. 'setting_year', 'locale') are supplied as
                # generation context and are not generated attributes.
                attr_deps = [d for d in attr.dependencies if d in known]
                graph.add_dependencies(attr.id, attr_deps)
                rule = self.rules.get(attr.id)
                if rule is not None:
                    rule_deps = [d for d in rule.depends_on if d in known]
                    graph.add_dependencies(attr.id, rule_deps)
        return graph.topological_order()

    def _generate_one(
        self,
        attr: AttributeDefinition,
        rng: SeededRNG,
        values: dict[str, Any],
        mode: str,
        context: Mapping[str, Any],
        current: dict[str, FieldState],
        coherence: str = "coherent",
    ) -> tuple[Any, Provenance]:
        gen = attr.generator or {}
        gen_type = gen.get("type", "uniform" if attr.dataset else "manual")

        if gen_type == "constant":
            return gen.get("value"), Provenance(Origin.GENERATED, generator="constant")
        if gen_type == "manual":
            return _UNSET, Provenance(Origin.UNSET)

        if gen_type in ("uniform", "weighted"):
            return self._select_dataset(attr, rng, values, mode, gen, context, current, coherence)

        if gen_type == "integer_range":
            return self._integer_range(attr, rng, gen, values)
        if gen_type == "decimal_range":
            return self._decimal_range(attr, rng, gen, values)
        if gen_type == "normal":
            return self._normal(attr, rng, gen, values)
        if gen_type == "multiple":
            return self._multiple(attr, rng, values, mode, gen, context, current, coherence)
        if gen_type == "derived":
            return self._derived(attr, values, gen)
        if gen_type == "template":
            return self._template(attr, values, gen)
        if gen_type == "map":
            return self._map_value(attr, values, gen)
        if gen_type == "record_map":
            return self._record_map_value(attr, values, gen)
        if gen_type == "char_at":
            return self._char_at(attr, values, gen)
        if gen_type == "range_map":
            return self._range_map(attr, rng, values, gen, coherence)
        if gen_type == "score_band":
            return self._score_band(attr, values, gen)
        if gen_type == "conditional":
            return self._conditional(attr, rng, values, mode, gen, context, current, coherence)

        raise ValidationError(f"unsupported generator type {gen_type!r} for {attr.id!r}")

    def _select_dataset(
        self,
        attr: AttributeDefinition,
        rng: SeededRNG,
        values: dict[str, Any],
        mode: str,
        gen: dict[str, Any],
        context: Mapping[str, Any],
        current: dict[str, FieldState],
        coherence: str = "coherent",
    ) -> tuple[Any, Provenance]:
        dataset_name = gen.get("dataset", attr.dataset)
        if not dataset_name:
            raise ValidationError(f"attribute {attr.id!r} requires a dataset")
        if not self.registry.has(dataset_name):
            raise ValidationError(f"attribute {attr.id!r} references unknown dataset {dataset_name!r}")

        locale = _resolve_ref(gen.get("locale"), values, context)
        year = _resolve_ref(gen.get("year"), values, context)
        genre = _resolve_ref(gen.get("genre"), values, context)
        tags = _resolve_list(gen.get("tags"), values, context)
        exclude_tags = _resolve_list(gen.get("exclude_tags"), values, context)

        # Map a source field value to additional filter tags (e.g. gender -> name tags).
        tag_map = gen.get("tag_map")
        if isinstance(tag_map, dict):
            from_field = tag_map.get("from")
            mapping = tag_map.get("mapping", {})
            source_value = values.get(from_field, context.get(from_field))
            mapped = mapping.get(source_value, [])
            if isinstance(mapped, str):
                mapped = [mapped]
            tags = list(tags) + [str(m) for m in mapped]

        # Apply conditional rules for this field.
        rule = self.rules.get(attr.id)
        if rule is not None:
            actions = rule.evaluate(values)
            exclude_tags = list(exclude_tags) + list(actions.get("exclude_tags", []))

        candidates = self.registry.eligible(
            self.registry.get(dataset_name),
            locale=locale,
            year=year,
            tags=tags,
            genre=genre,
            exclude_tags=exclude_tags,
        )
        if not candidates:
            raise ValidationError(
                f"no eligible records in dataset {dataset_name!r} for attribute {attr.id!r}")

        # Apply per-record weight overrides from rules (set_weight / weight_multiplier).
        if rule is not None:
            actions = rule.evaluate(values)
            set_weight = actions.get("set_weight", {})
            mult = actions.get("weight_multiplier", {})
            candidates = [
                _weighted_record(rec, set_weight, mult) for rec in candidates
            ]
            # Apply tag-based boosts/penalties (generic cross-framework coherence).
            boost_tags = actions.get("boost_tags", {})
            penalize_tags = actions.get("penalize_tags", {})
            if boost_tags or penalize_tags:
                candidates = [
                    _apply_tag_weight(rec, boost_tags, penalize_tags) for rec in candidates
                ]

        # Apply soft probabilistic associations (coherence), if configured.
        candidates = self._apply_associations(attr, gen, candidates, values, context, coherence)
        if candidates is None:
            # fallback: unset — leave the field unset rather than pick an
            # unrelated value.
            return _UNSET, Provenance(Origin.UNSET)

        weights = [(rec.value, rec.weight) for rec in candidates]
        value = rng.weighted_choice(weights, mode=mode)
        return value, Provenance(Origin.GENERATED, generator="weighted", dataset=dataset_name)

    def _apply_associations(
        self,
        attr: AttributeDefinition,
        gen: dict[str, Any],
        candidates: list[Any],
        values: dict[str, Any],
        context: Mapping[str, Any],
        coherence: str,
    ) -> list[Any] | None:
        """Apply soft probabilistic associations declared in ``gen.associate``.

        Returns the adjusted candidate list, or ``None`` to signal that the
        field should remain *unset* (``fallback: unset`` and no candidate
        matched the association). The caller turns ``None`` into an unset value.

        Each association entry supports one of three match modes (CG-003):

        - ``match: locale`` — candidate's ``locale`` equals the source record's
          ``locale`` (e.g. given name locale matches cultural locale).
        - ``match: tag_group`` with ``tag_prefix`` — candidate and source share
          at least one tag beginning ``<prefix>:`` (e.g. region tags).
        - ``value_key`` — candidate's ``associations[<value_key>]`` references
          the source field's *value* (e.g. a nickname's ``associations.given_name``
          lists which given names it derives from).

        ``strength`` (default from ``coherence_strength``, 3.0) is the
        multiplicative boost in ``coherent`` mode and penalty in
        ``contradictory`` mode. ``independent`` mode ignores associations
        entirely. A per-association ``strength`` overrides the global value.

        ``fallback`` (default ``keep``) controls what happens when no candidate
        matches: ``keep`` retains all candidates, ``unset`` leaves the field
        unset (returns ``None``). This is how preferred names and nicknames
        "remain unset rather than selecting unrelated names arbitrarily".

        ``exclude_unmatched`` (default false) is a *hard structural* association:
        non-matching candidates are excluded in every coherence mode (it
        expresses a derived relationship, e.g. a nickname derives from the given
        name). ``fallback: unset`` combined with ``exclude_unmatched`` means the
        field is left unset when nothing derives from the source.

        Only the weight boost/penalty varies with the coherence mode.
        """
        import dataclasses

        associations = gen.get("associate")
        if not isinstance(associations, list) or not associations:
            return candidates

        global_strength = float(gen.get("coherence_strength", 3.0))
        invert = coherence == "contradictory"
        boost_enabled = coherence != "independent"
        exclude_unmatched = bool(gen.get("exclude_unmatched", False))

        adjusted: list[Any] = []
        any_matched_global = False
        for rec in candidates:
            weight = rec.weight
            matched_any = False
            for assoc in associations:
                if not isinstance(assoc, dict):
                    continue
                from_field = assoc.get("from")
                if not from_field:
                    continue
                source_value = values.get(from_field, context.get(from_field))
                if source_value is None:
                    continue
                source_rec = self._recover_source_record(assoc, from_field, source_value)
                strength = float(assoc.get("strength", global_strength))
                matched = _candidate_matches(rec, assoc, source_rec, source_value)
                if matched:
                    matched_any = True
                    any_matched_global = True
                    if boost_enabled:
                        weight = weight * (strength if not invert else 1.0 / strength)
                else:
                    if boost_enabled and invert:
                        weight = weight * strength
                    if exclude_unmatched and not invert:
                        weight = 0.0
            adjusted.append(dataclasses.replace(rec, weight=weight))

        if adjusted and not any_matched_global:
            fallback = gen.get("fallback", "keep")
            if fallback == "unset":
                return None
        return adjusted

    def _recover_source_record(self, assoc: dict[str, Any], from_field: str, source_value: Any) -> Any:
        """Recover the source field's dataset record (for its metadata)."""
        dataset = assoc.get("dataset")
        if not dataset:
            return None
        if not self.registry.has(dataset):
            return None
        return self.registry.find_record(dataset, source_value)

    def _integer_range(self, attr, rng, gen, values: dict[str, Any] | None = None) -> tuple[Any, Provenance]:
        lo, hi = _range_bounds(gen, attr.id, values)
        if lo > hi:
            raise ValidationError(f"attribute {attr.id!r} range min > max")
        value = rng.randint(lo, hi)
        return value, Provenance(Origin.GENERATED, generator="integer_range")
    def _decimal_range(self, attr, rng, gen, values: dict[str, Any] | None = None) -> tuple[Any, Provenance]:
        lo, hi = _range_bounds(gen, attr.id, values)
        value = rng.uniform(lo, hi)
        precision = attr.precision if attr.precision is not None else gen.get("precision", 2)
        value = round(value, precision)
        return value, Provenance(Origin.GENERATED, generator="decimal_range")

    def _normal(self, attr, rng, gen, values: dict[str, Any] | None = None) -> tuple[Any, Provenance]:
        mean = float(_resolve_ref(gen.get("mean", 0), values or {}, {}))
        # Optional mean_formula computes the mean from other fields' values.
        mean_formula = gen.get("mean_formula")
        if mean_formula:
            mean = float(_evaluate_formula(str(mean_formula), values or {}, attr.id))
        stddev = float(gen.get("stddev", 1))
        lo = _resolve_ref(gen.get("min"), values or {}, {})
        hi = _resolve_ref(gen.get("max"), values or {}, {})
        if stddev <= 0:
            raise ValidationError(f"attribute {attr.id!r} normal stddev must be positive")
        for _ in range(MAX_RETRIES):
            value = rng.gauss(mean, stddev)
            if lo is not None and value < lo:
                continue
            if hi is not None and value > hi:
                continue
            precision = attr.precision if attr.precision is not None else gen.get("precision", 2)
            value = round(value, precision)
            return value, Provenance(Origin.GENERATED, generator="normal")
        # Fall back to a bounded midpoint to guarantee termination.
        lo = mean - 2 * stddev if lo is None else float(lo)
        hi = mean + 2 * stddev if hi is None else float(hi)
        value = round((lo + hi) / 2, attr.precision or 2)
        return value, Provenance(Origin.GENERATED, generator="normal")

    def _multiple(
        self,
        attr: AttributeDefinition,
        rng: SeededRNG,
        values: dict[str, Any],
        mode: str,
        gen: dict[str, Any],
        context: Mapping[str, Any],
        current: dict[str, FieldState],
        coherence: str = "coherent",
    ) -> tuple[Any, Provenance]:
        dataset_name = gen.get("dataset", attr.dataset)
        if not dataset_name or not self.registry.has(dataset_name):
            raise ValidationError(f"attribute {attr.id!r} requires a valid dataset for 'multiple'")

        # Resolve count: may be a fixed count, or a weighted count_distribution
        # {count: probability} (used for probabilistic cardinality, e.g. 0 or 1
        # additional nationalities).
        count_dist = gen.get("count_distribution")
        if isinstance(count_dist, dict) and count_dist:
            count = _weighted_int_choice(rng, count_dist)
        else:
            count = _resolve_ref(gen.get("count", 3), values, context)
            try:
                count = int(count)
            except (TypeError, ValueError) as exc:
                raise ValidationError(f"attribute {attr.id!r} multiple count invalid") from exc
        min_count = attr.min_count if attr.min_count is not None else gen.get("min", 1)
        max_count = attr.max_count if attr.max_count is not None else gen.get("max", count)
        count = max(min_count, min(count, max_count))

        exclude_tags = _resolve_list(gen.get("exclude_tags"), values, context)
        candidates = self.registry.eligible(
            self.registry.get(dataset_name), exclude_tags=exclude_tags)

        # Apply per-record weight overrides from rules (weight_multiplier).
        # Used for narrative causal associations (Phase 3).
        rule = self.rules.get(attr.id)
        if rule is not None:
            actions = rule.evaluate(values)
            set_weight = actions.get("set_weight", {})
            mult = actions.get("weight_multiplier", {})
            if set_weight or mult:
                candidates = [_weighted_record(rec, set_weight, mult) for rec in candidates]

        # Apply soft associations to bias the sampled pool toward related records.
        candidates = self._apply_associations(attr, gen, list(candidates), values, context, coherence)
        if candidates is None:
            # fallback: unset — no related candidates; leave unset rather than
            # selecting unrelated values.
            return _UNSET, Provenance(Origin.UNSET)

        if count <= 0:
            return [], Provenance(Origin.GENERATED, generator="multiple", dataset=dataset_name)

        # Weighted sample (distinct values), preferring associated records.
        values_pool = [rec.value for rec in candidates]
        weights = [rec.weight for rec in candidates]
        if len(values_pool) < count:
            raise ValidationError(
                f"attribute {attr.id!r} requires {count} distinct values but dataset "
                f"{dataset_name!r} has only {len(values_pool)} eligible records")
        sample = _weighted_sample(rng, values_pool, weights, count)
        return sample, Provenance(Origin.GENERATED, generator="multiple", dataset=dataset_name)

    def _derived(
        self, attr: AttributeDefinition, values: dict[str, Any], gen: dict[str, Any]
    ) -> tuple[Any, Provenance]:
        formula = gen.get("formula")
        if formula is None:
            raise ValidationError(f"attribute {attr.id!r} derived requires a 'formula'")
        # Supported formulas: {field} subtraction/addition of constants or fields.
        value = _evaluate_formula(formula, values, attr.id)
        parent = gen.get("from")
        return value, Provenance(Origin.DERIVED, generator="derived", parent=parent)

    def _template(
        self, attr: AttributeDefinition, values: dict[str, Any], gen: dict[str, Any]
    ) -> tuple[Any, Provenance]:
        template = gen.get("template")
        if not isinstance(template, str):
            raise ValidationError(f"attribute {attr.id!r} template requires a 'template' string")
        try:
            rendered = _render_template(template, values)
        except KeyError as exc:
            raise ValidationError(
                f"attribute {attr.id!r} template references unknown field {exc}") from exc
        return rendered, Provenance(Origin.DERIVED, generator="template")

    def _map_value(
        self, attr: AttributeDefinition, values: dict[str, Any], gen: dict[str, Any]
    ) -> tuple[Any, Provenance]:
        """Map a source field value through a ``mapping`` lookup table.

        ``gen`` shape: ``{type: map, from: source_field, mapping: {a: x, b: y},
        default: z}``. Useful for deriving pronouns from gender, etc.
        """
        source_field = gen.get("from")
        if not source_field:
            raise ValidationError(f"attribute {attr.id!r} 'map' requires a 'from' field")
        mapping = gen.get("mapping")
        if not isinstance(mapping, dict):
            raise ValidationError(f"attribute {attr.id!r} 'map' requires a 'mapping' table")
        source_value = values.get(source_field)
        if source_value in mapping:
            value = mapping[source_value]
        elif "default" in gen:
            value = gen["default"]
        else:
            raise ValidationError(
                f"attribute {attr.id!r} map has no entry for {source_value!r} "
                f"and no default")
        return value, Provenance(Origin.DERIVED, generator="map", parent=source_field)

    def _record_map_value(
        self, attr: AttributeDefinition, values: dict[str, Any], gen: dict[str, Any]
    ) -> tuple[Any, Provenance]:
        """Map a source field's value through its dataset record's associations.

        ``gen`` shape: ``{type: record_map, from: source_field, dataset: source
        dataset name, key: association key}``. Recovers the source value's
        dataset record and returns ``record.associations[key]``. This lets
        framework metadata (e.g. an Enneagram type's core desire, an MBTI
        type's description) be driven entirely by data, with no framework
        knowledge hard-coded in the engine.
        """
        source_field = gen.get("from")
        dataset = gen.get("dataset")
        key = gen.get("key")
        if not source_field or not dataset or not key:
            raise ValidationError(
                f"attribute {attr.id!r} 'record_map' requires 'from', 'dataset' and 'key'")
        source_value = values.get(source_field)
        if source_value is None:
            return _UNSET, Provenance(Origin.UNSET)
        rec = self.registry.find_record(dataset, source_value)
        if rec is None:
            raise ValidationError(
                f"attribute {attr.id!r} record_map could not find {source_value!r} "
                f"in dataset {dataset!r}")
        assoc_value = (rec.associations or {}).get(key)
        if assoc_value is None:
            return _UNSET, Provenance(Origin.UNSET)
        return assoc_value, Provenance(Origin.DERIVED, generator="record_map", parent=source_field)

    def _char_at(
        self, attr: AttributeDefinition, values: dict[str, Any], gen: dict[str, Any]
    ) -> tuple[Any, Provenance]:
        """Extract a single character from a source string at ``index``.

        ``gen``: ``{type: char_at, from: source_field, index: n}``. Generic;
        used to derive the four MBTI-style preference dimensions from a type
        string without the engine knowing anything about MBTI.
        """
        source_field = gen.get("from")
        index = gen.get("index", 0)
        source_value = values.get(source_field)
        if source_value is None or not isinstance(source_value, str):
            return _UNSET, Provenance(Origin.UNSET)
        try:
            char = source_value[int(index)]
        except IndexError:
            return _UNSET, Provenance(Origin.UNSET)
        return char, Provenance(Origin.DERIVED, generator="char_at", parent=source_field)

    def _range_map(
        self, attr: AttributeDefinition, rng: SeededRNG, values: dict[str, Any], gen: dict[str, Any],
        coherence: str = "coherent",
    ) -> tuple[Any, Provenance]:
        """Map a source field value to a numeric range via a lookup table.

        ``gen``: ``{type: range_map, from: source_field, mapping: {v: [min, max]},
        default: [min, max]}``. Generic: derives a continuous dimension's range
        from a categorical framework value (e.g. MBTI E/I → extraversion band)
        without the engine knowing anything about the framework.

        In ``independent``/``contradictory`` coherence modes the band is ignored
        (the full ``default`` range is used), preserving deliberately unusual
        combinations. In ``coherent`` mode the band applies.
        """
        source_field = gen.get("from")
        mapping = gen.get("mapping")
        if not source_field or not isinstance(mapping, dict):
            raise ValidationError(
                f"attribute {attr.id!r} 'range_map' requires 'from' and 'mapping'")
        source_value = values.get(source_field)
        band = None
        if coherence == "coherent" and source_value is not None:
            band = mapping.get(source_value)
        if band is None:
            band = gen.get("default")
        if band is None:
            return _UNSET, Provenance(Origin.UNSET)
        if not isinstance(band, (list, tuple)) or len(band) != 2:
            raise ValidationError(f"attribute {attr.id!r} range_map band must be [min, max]")
        lo, hi = float(band[0]), float(band[1])
        value = rng.uniform(lo, hi)
        if attr.type.value == "integer":
            value = int(round(value))
        else:
            precision = attr.precision if attr.precision is not None else gen.get("precision", 0)
            value = round(value, precision)
        return value, Provenance(Origin.DERIVED, generator="range_map", parent=source_field)

    def _score_band(
        self, attr: AttributeDefinition, values: dict[str, Any], gen: dict[str, Any]
    ) -> tuple[Any, Provenance]:
        """Map a numeric score to a human-readable band description.

        ``gen``: ``{type: score_band, from: source_field, bands: [{min, max,
        label, description}, ...]}`` or reference a dataset of bands via
        ``dataset`` + ``key``. Returns an object with ``label`` and
        ``description`` reflecting the actual score. Data-driven and
        configurable; the engine knows nothing about specific dimensions.
        """
        source_field = gen.get("from")
        source_value = values.get(source_field)
        if source_value is None:
            return _UNSET, Provenance(Origin.UNSET)
        try:
            score = float(source_value)
        except (TypeError, ValueError):
            return _UNSET, Provenance(Origin.UNSET)

        bands = gen.get("bands")
        if bands is None:
            # Bands supplied via a dataset: recover from registry.
            dataset = gen.get("dataset")
            key = gen.get("key", source_field)
            if dataset and self.registry.has(dataset):
                rec = self.registry.find_record(dataset, key)
                if rec is not None and isinstance(rec.associations, dict):
                    bands = rec.associations.get("bands")
        if not isinstance(bands, list) or not bands:
            return _UNSET, Provenance(Origin.UNSET)

        for band in bands:
            lo = band.get("min", -float("inf"))
            hi = band.get("max", float("inf"))
            if lo <= score <= hi:
                label = band.get("label", "")
                description = band.get("description", "")
                result = {"label": label, "description": description, "score": score}
                return result, Provenance(Origin.DERIVED, generator="score_band", parent=source_field)
        return _UNSET, Provenance(Origin.UNSET)

    def _conditional(
        self,
        attr: AttributeDefinition,
        rng: SeededRNG,
        values: dict[str, Any],
        mode: str,
        gen: dict[str, Any],
        context: Mapping[str, Any],
        current: dict[str, FieldState],
        coherence: str = "coherent",
    ) -> tuple[Any, Provenance]:
        # Conditional selection is dataset selection driven by rules; reuse.
        return self._select_dataset(attr, rng, values, mode, gen, context, current, coherence)


_UNSET = object()


def _hashable(value: Any) -> Any:
    try:
        hash(value)
        return value
    except TypeError:
        return repr(value)


def _weighted_int_choice(rng: SeededRNG, distribution: dict[Any, float]) -> int:
    """Pick a key from ``{value: weight}`` by weight; returns the chosen key."""
    items = [(int(k), float(v)) for k, v in distribution.items()]
    total = sum(v for _, v in items)
    if total <= 0:
        return 0
    r = rng.random() * total
    cumulative = 0.0
    for value, weight in items:
        cumulative += weight
        if r < cumulative:
            return value
    return items[-1][0]


def _weighted_sample(rng: SeededRNG, population: list[Any], weights: list[float], k: int) -> list[Any]:
    """Weighted sampling without replacement, in deterministic order.

    Uses repeated weighted selection, removing each chosen item. Weights are
    non-negative; zero/negative weights are treated as ineligible.
    """
    if k <= 0:
        return []
    pool = list(zip(population, weights))
    pool = [(v, w) for v, w in pool if w > 0]
    if len(pool) < k:
        raise ValidationError("insufficient weighted candidates for sampling")
    out: list[Any] = []
    working = list(pool)
    for _ in range(k):
        values = [v for v, _ in working]
        ws = [w for _, w in working]
        total = sum(ws)
        if total <= 0:
            break
        # Select by cumulative weight using a single random draw.
        r = rng.random() * total
        cumulative = 0.0
        chosen_idx = len(working) - 1
        for i, w in enumerate(ws):
            cumulative += w
            if r < cumulative:
                chosen_idx = i
                break
        chosen_value, _ = working.pop(chosen_idx)
        out.append(chosen_value)
    return out


def _resolve_ref(spec: Any, values: Mapping[str, Any], context: Mapping[str, Any]) -> Any:
    """Resolve a generator parameter that may be a literal or a field reference.

    Field references use a ``"$field"`` marker or a ``{"field": "x"}`` mapping.
    """
    if isinstance(spec, str) and spec.startswith("$"):
        name = spec[1:]
        return values.get(name, context.get(name))
    if isinstance(spec, dict) and "field" in spec and len(spec) == 1:
        name = spec["field"]
        return values.get(name, context.get(name))
    return spec


def _resolve_list(spec: Any, values: Mapping[str, Any], context: Mapping[str, Any]) -> list[str]:
    if spec is None:
        return []
    if isinstance(spec, str):
        return [str(_resolve_ref(spec, values, context))]
    if isinstance(spec, list):
        return [str(_resolve_ref(item, values, context)) for item in spec]
    return [str(spec)]


def _range_bounds(gen: dict[str, Any], attr_id: str, values: dict[str, Any] | None = None) -> tuple[int, int] | tuple[float, float]:
    lo = _resolve_ref(gen.get("min"), values or {}, {})
    hi = _resolve_ref(gen.get("max"), values or {}, {})
    if lo is None or hi is None:
        raise ValidationError(f"attribute {attr_id!r} range requires 'min' and 'max'")
    return lo, hi


def _candidate_matches(rec: Any, assoc: dict[str, Any], source_rec: Any, source_value: Any) -> bool:
    """Determine whether a candidate record is associated with a source field.

    Supports three association match modes (CG-003):

    - ``match: locale`` — record locales are equal (case-insensitive).
    - ``match: tag_group`` — records share at least one ``<prefix>:`` tag
      (prefix given by ``tag_prefix``). E.g. ``tag_prefix: region``.
    - ``value_key`` — the candidate's ``associations[<value_key>]`` is a list
      (or scalar) that contains the source field's *value*.

    Returns False if the source record could not be recovered or the mode is
    unknown.
    """
    match = assoc.get("match")
    value_key = assoc.get("value_key")

    if value_key is not None:
        assoc_value = (rec.associations or {}).get(value_key)
        if assoc_value is None:
            return False
        if isinstance(assoc_value, (list, tuple, set)):
            return source_value in assoc_value
        return str(assoc_value) == str(source_value)

    if match == "locale":
        a = getattr(rec, "locale", None)
        b = getattr(source_rec, "locale", None) if source_rec is not None else None
        if a is None or b is None:
            return False
        return str(a).lower() == str(b).lower()

    if match == "country":
        a = getattr(rec, "country", None)
        b = getattr(source_rec, "country", None) if source_rec is not None else None
        if a is None or b is None:
            return False
        return str(a).lower() == str(b).lower()

    if match == "tag_group":
        prefix = assoc.get("tag_prefix", "")
        def tags_with_prefix(tags):
            return {t for t in (tags or []) if t.startswith(prefix + ":")}
        a = tags_with_prefix(getattr(rec, "tags", None))
        b = tags_with_prefix(getattr(source_rec, "tags", None) if source_rec is not None else None)
        return bool(a.intersection(b))

    if match == "category":
        a = getattr(rec, "category", None)
        b = getattr(source_rec, "category", None) if source_rec is not None else None
        if a is None or b is None:
            return False
        return str(a).lower() == str(b).lower()

    return False


def _weighted_record(rec, set_weight: dict[str, float], mult: dict[str, float]):
    """Return a record with an adjusted weight according to rule actions."""
    import dataclasses

    key = rec.value
    weight = rec.weight
    if key in set_weight:
        weight = float(set_weight[key])
    if key in mult:
        weight = weight * float(mult[key])
    return dataclasses.replace(rec, weight=weight)


def _apply_tag_weight(
    rec,
    boost_tags: dict[str, float] | None,
    penalize_tags: dict[str, float] | None,
):
    """Adjust a record's weight by tag-based boost/penalty multipliers.

    Generic (no framework-specific logic): a record carrying any boosted tag has
    its weight multiplied by that tag's factor; a penalised tag divides it.
    Used for cross-framework coherence (CG-006) and any declarative tag-driven
    association.
    """
    import dataclasses

    weight = rec.weight
    tags = set(rec.tags or ())
    if boost_tags:
        for tag, factor in boost_tags.items():
            if tag in tags:
                weight = weight * float(factor)
    if penalize_tags:
        for tag, factor in penalize_tags.items():
            if tag in tags:
                factor = float(factor)
                if factor > 0:
                    weight = weight / factor
    return dataclasses.replace(rec, weight=weight)


def _evaluate_formula(formula: str, values: Mapping[str, Any], attr_id: str) -> Any:
    """Evaluate a restricted derived-value formula.

    Supported forms (declarative, never arbitrary code):

    - ``"$field"`` — copy another field's value
    - ``"$a - $b"`` — subtract two numeric field values
    - ``"$a + $b"`` — add two numeric field values
    - literal integer/float
    """
    stripped = formula.strip()
    if stripped.startswith("$") and " " not in stripped and len(stripped) > 1:
        return values[stripped[1:]]
    import re

    tokens = re.findall(r"\$[A-Za-z_][A-Za-z0-9_]*|-?\d+(?:\.\d+)?|[+\-]", stripped)
    if not tokens:
        raise ValidationError(f"derived formula {formula!r} for {attr_id!r} is invalid")

    # Resolve tokens to numbers where possible.
    resolved = []
    for tok in tokens:
        if tok.startswith("$"):
            name = tok[1:]
            if name not in values:
                raise ValidationError(
                    f"derived formula for {attr_id!r} references unknown field {name!r}")
            resolved.append(values[name])
        else:
            resolved.append(tok)

    # Simple evaluation: support value OP value where OP in + - .
    try:
        if len(resolved) == 1:
            return resolved[0]
        result = float(resolved[0])
        i = 1
        while i < len(resolved):
            op = resolved[i]
            operand = float(resolved[i + 1])
            if op == "+":
                result += operand
            elif op == "-":
                result -= operand
            else:
                raise ValidationError(
                    f"derived formula {formula!r} for {attr_id!r} has unsupported operator")
            i += 2
        if result == int(result):
            return int(result)
        return result
    except (ValueError, TypeError, IndexError) as exc:
        raise ValidationError(
            f"derived formula {formula!r} for {attr_id!r} could not be evaluated") from exc


def _render_template(template: str, values: Mapping[str, Any]) -> str:
    """Render a template string with ``{field_id}`` placeholders.

    Unknown placeholders raise KeyError (caller converts to ValidationError).
    Missing values render as empty string.
    """
    import re

    def replace(match: re.Match[str]) -> str:
        name = match.group(1)
        value = values.get(name)
        if value is None:
            return ""
        return str(value)

    return re.sub(r"\{([A-Za-z_][A-Za-z0-9_]*)\}", replace, template)


def load_rules(rules_data: dict[str, Any], schema: Schema) -> dict[str, Rule]:
    """Parse a rules document into Rule objects keyed by target field.

    Accepts either ``{"rules": [ ... ]}`` or a bare list ``[ ... ]``.
    """
    known = set(schema.attributes)
    result: dict[str, Rule] = {}
    if not isinstance(rules_data, dict):
        raise ValidationError("rules document must be a mapping")

    entries = rules_data.get("rules")
    if entries is None:
        # Allow a bare list at top level.
        entries = rules_data.get("rules") if "rules" in rules_data else rules_data.get("_items")
    if entries is None:
        # Fall back: whole document treated as a list of rules if it is one.
        if isinstance(rules_data, list):
            entries = rules_data
        else:
            entries = list(rules_data.values())

    if not isinstance(entries, list):
        raise ValidationError("rules document must contain a 'rules' list")

    for i, item in enumerate(entries):
        location = f"rules[{i}]"
        rule = parse_rule(item, location, known)
        if rule.field in result:
            raise ValidationError(f"duplicate rule for field {rule.field!r}", location)
        result[rule.field] = rule
    return result
