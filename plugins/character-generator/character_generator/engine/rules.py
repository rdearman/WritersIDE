"""Declarative rule language: conditions, hard/soft constraints.

The rule language uses whitelisted operators and field paths only. It never
evaluates Python expressions, shell commands or arbitrary code (specification
§5.3). Unknown fields/operators are rejected with a location.

Rule shape (YAML)::

    field: occupation
    depends_on: [age, education]
    conditions:
      - when: {field: age, operator: lt, value: 18}
        exclude_tags: [adult_only]
      - when: {field: education, operator: eq, value: doctorate}
        weight_multiplier: {academic: 5.0, research: 4.0}

Conditions evaluate against the *current* entity values. Actions influence
dataset selection (``exclude_tags``, ``weight_multiplier``, ``set_weight``).
Hard constraints (``constraint: hard``) reject invalid combinations; soft
constraints (``constraint: soft``) produce warnings or weight adjustments.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Callable, Mapping

from ..models.errors import ValidationError


def _lt(a: Any, b: Any) -> bool:
    return a < b


def _lte(a: Any, b: Any) -> bool:
    return a <= b


def _gt(a: Any, b: Any) -> bool:
    return a > b


def _gte(a: Any, b: Any) -> bool:
    return a >= b


def _eq(a: Any, b: Any) -> bool:
    return a == b


def _neq(a: Any, b: Any) -> bool:
    return a != b


def _in(a: Any, b: Any) -> bool:
    return a in b


def _not_in(a: Any, b: Any) -> bool:
    return a not in b


def _contains(a: Any, b: Any) -> bool:
    try:
        return b in a
    except TypeError:
        return False


OPERATORS: dict[str, Callable[[Any, Any], bool]] = {
    "lt": _lt,
    "lte": _lte,
    "gt": _gt,
    "gte": _gte,
    "eq": _eq,
    "neq": _neq,
    "in": _in,
    "not_in": _not_in,
    "contains": _contains,
}


@dataclass(frozen=True)
class Condition:
    """A single condition: ``when {field, operator, value}``."""

    field: str
    operator: str
    value: Any

    def evaluate(self, values: Mapping[str, Any]) -> bool:
        if self.field not in values:
            return False
        actual = values[self.field]
        op = OPERATORS[self.operator]
        try:
            return bool(op(actual, self.value))
        except (TypeError, ValueError):
            return False


@dataclass
class Rule:
    """A conditional selection rule for a target field."""

    field: str
    depends_on: list[str] = field(default_factory=list)
    conditions: list[tuple[Condition, dict[str, Any]]] = field(default_factory=list)

    def add_condition(self, cond: Condition, actions: dict[str, Any]) -> None:
        self.conditions.append((cond, actions))

    def evaluate(self, values: Mapping[str, Any]) -> dict[str, Any]:
        """Return merged actions from all conditions that match."""
        merged: dict[str, Any] = {}
        for cond, actions in self.conditions:
            if cond.evaluate(values):
                for key, value in actions.items():
                    if key == "exclude_tags":
                        merged.setdefault("exclude_tags", []).extend(value)
                    elif key == "weight_multiplier":
                        mult = merged.setdefault("weight_multiplier", {})
                        mult.update(value)
                    elif key == "set_weight":
                        merged.setdefault("set_weight", {}).update(value)
                    elif key == "boost_tags":
                        # Tag-based weight boosts (generic: applies to any record
                        # carrying the tag). Used for cross-framework coherence.
                        boost = merged.setdefault("boost_tags", {})
                        boost.update(value)
                    elif key == "penalize_tags":
                        # Tag-based weight penalties.
                        pen = merged.setdefault("penalize_tags", {})
                        pen.update(value)
                    else:
                        merged[key] = value
        return merged


def parse_rule(data: dict[str, Any], location: str, known_fields: set[str] | None = None) -> Rule:
    """Parse and validate a rule mapping. Returns a Rule or raises ValidationError."""
    if not isinstance(data, dict):
        raise ValidationError("rule must be a mapping", location)
    field = data.get("field")
    if not isinstance(field, str) or not field.strip():
        raise ValidationError("rule requires a 'field'", location)
    if known_fields is not None and field not in known_fields:
        raise ValidationError(f"rule field {field!r} is not a known attribute", location)

    depends_on = data.get("depends_on", [])
    if not isinstance(depends_on, list):
        raise ValidationError("rule 'depends_on' must be a list", f"{location}.depends_on")

    rule = Rule(field=field, depends_on=[str(d) for d in depends_on])

    conditions = data.get("conditions", [])
    if not isinstance(conditions, list):
        raise ValidationError("rule 'conditions' must be a list", f"{location}.conditions")

    valid_actions = {"exclude_tags", "weight_multiplier", "set_weight", "note",
                     "boost_tags", "penalize_tags"}
    for i, cond_block in enumerate(conditions):
        cloc = f"{location}.conditions[{i}]"
        if not isinstance(cond_block, dict):
            raise ValidationError("condition block must be a mapping", cloc)
        when = cond_block.get("when")
        if not isinstance(when, dict):
            raise ValidationError("condition block requires a 'when' mapping", cloc)
        cf = when.get("field")
        op = when.get("operator")
        if not isinstance(cf, str) or not cf.strip():
            raise ValidationError("condition 'when.field' is required", cloc)
        if op not in OPERATORS:
            raise ValidationError(
                f"unknown operator {op!r}; expected one of {sorted(OPERATORS)}",
                f"{cloc}.when.operator")
        if "value" not in when:
            raise ValidationError("condition 'when.value' is required", cloc)
        if known_fields is not None and cf not in known_fields:
            raise ValidationError(f"condition field {cf!r} is not a known attribute", cloc)

        cond = Condition(field=cf, operator=op, value=when["value"])
        actions = {k: v for k, v in cond_block.items() if k != "when"}
        for key in actions:
            if key not in valid_actions:
                raise ValidationError(
                    f"unknown rule action {key!r}; expected one of {sorted(valid_actions)}",
                    f"{cloc}.{key}")
        rule.add_condition(cond, actions)

    return rule
