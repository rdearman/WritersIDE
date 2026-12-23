"""Schema definitions: categories, attributes, and the assembled Schema.

The schema is data-driven: authors extend it through YAML files without any
Python code changes. Attribute generation methods are declared declaratively
via a ``generator`` mapping interpreted by the engine.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

from .errors import ValidationError
from .values import AttrType, Cardinality

# Allowed generator mechanism names (whitelist; engine validates parameters).
GENERATOR_TYPES = {
    "uniform",        # uniform selection from a dataset
    "weighted",       # weighted selection from a dataset
    "integer_range",  # uniform integer in [min, max]
    "decimal_range",  # uniform decimal in [min, max]
    "normal",         # bounded normal distribution
    "conditional",    # selection conditioned on other fields (rules)
    "multiple",       # repeated selection of distinct records
    "derived",        # value derived from other fields
    "template",       # compose values from other fields into a string
    "map",            # map another field's value through a lookup table
    "record_map",     # map a source field's value via its dataset record's associations
    "char_at",        # extract a character from a source string at an index
    "range_map",      # map a source field value to a numeric [min,max] via a lookup table
    "score_band",     # map a numeric score to a description via configurable bands
    "manual",         # author-supplied only (no auto generation)
    "constant",       # fixed value
}

TYPE_ALIASES = {
    "str": AttrType.STRING,
    "string": AttrType.STRING,
    "text": AttrType.STRING,
    "bool": AttrType.BOOLEAN,
    "boolean": AttrType.BOOLEAN,
    "int": AttrType.INTEGER,
    "integer": AttrType.INTEGER,
    "decimal": AttrType.DECIMAL,
    "float": AttrType.DECIMAL,
    "number": AttrType.DECIMAL,
    "year": AttrType.YEAR,
    "date": AttrType.DATE,
    "enum": AttrType.ENUM,
    "enumeration": AttrType.ENUM,
    "list": AttrType.LIST,
    "structured_entity": AttrType.ENTITY,
    "entity": AttrType.ENTITY,
    "entity_reference": AttrType.REFERENCE,
    "reference": AttrType.REFERENCE,
}

CARDINALITY_ALIASES = {
    "single": Cardinality.SINGLE,
    "optional": Cardinality.OPTIONAL,
    "repeated": Cardinality.REPEATED,
    "many": Cardinality.REPEATED,
    "list": Cardinality.REPEATED,
}


def _as_attr_type(value: Any, location: str) -> AttrType:
    if isinstance(value, AttrType):
        return value
    if not isinstance(value, str):
        raise ValidationError("attribute type must be a string", location)
    key = value.strip().lower()
    if key not in TYPE_ALIASES:
        raise ValidationError(
            f"unknown attribute type {value!r}; expected one of "
            f"{sorted(set(TYPE_ALIASES))}", location)
    return TYPE_ALIASES[key]


def _as_cardinality(value: Any, location: str) -> Cardinality:
    if isinstance(value, Cardinality):
        return value
    if value is None:
        return Cardinality.OPTIONAL
    if not isinstance(value, str):
        raise ValidationError("cardinality must be a string", location)
    key = value.strip().lower()
    if key not in CARDINALITY_ALIASES:
        raise ValidationError(
            f"unknown cardinality {value!r}; expected single, optional or repeated",
            location)
    return CARDINALITY_ALIASES[key]


@dataclass
class CategoryDefinition:
    """A UI/export grouping for attributes."""

    id: str
    label: str
    description: str = ""
    order: int = 0

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"id": self.id, "label": self.label, "order": self.order}
        if self.description:
            data["description"] = self.description
        return data

    @classmethod
    def from_dict(cls, data: dict[str, Any], location: str = "") -> "CategoryDefinition":
        cat_id = data.get("id")
        label = data.get("label")
        if not isinstance(cat_id, str) or not cat_id.strip():
            raise ValidationError("category requires a non-empty 'id'", location)
        if not isinstance(label, str) or not label.strip():
            raise ValidationError(f"category {cat_id!r} requires a 'label'", location)
        order = data.get("order", 0)
        if not isinstance(order, int):
            raise ValidationError(f"category {cat_id!r} 'order' must be an integer", location)
        return cls(
            id=cat_id,
            label=label,
            description=str(data.get("description", "")),
            order=order,
        )


@dataclass
class AttributeDefinition:
    """An attribute definition (see specification §4.1)."""

    id: str
    label: str
    type: AttrType
    category: str
    description: str = ""
    order: int = 0
    cardinality: Cardinality = Cardinality.OPTIONAL
    min_count: int | None = None
    max_count: int | None = None
    nullable: bool = True
    default: Any = None
    unit: str | None = None
    precision: int | None = None
    display_units: list[str] = field(default_factory=list)
    enum_values: list[Any] | None = None
    generator: dict[str, Any] | None = None
    dataset: str | None = None
    dependencies: list[str] = field(default_factory=list)
    constraints: list[dict[str, Any]] = field(default_factory=list)
    tags: list[str] = field(default_factory=list)
    depth: dict[str, bool] = field(default_factory=dict)
    applicable: bool = True
    composite: bool = False
    constituents: list[str] = field(default_factory=list)
    framework: str | None = None

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {
            "id": self.id,
            "label": self.label,
            "type": self.type.value,
            "category": self.category,
            "order": self.order,
            "cardinality": self.cardinality.value,
        }
        if self.description:
            data["description"] = self.description
        if self.min_count is not None:
            data["min_count"] = self.min_count
        if self.max_count is not None:
            data["max_count"] = self.max_count
        if not self.nullable:
            data["nullable"] = False
        if self.default is not None:
            data["default"] = self.default
        if self.unit is not None:
            data["unit"] = self.unit
        if self.precision is not None:
            data["precision"] = self.precision
        if self.display_units:
            data["display_units"] = self.display_units
        if self.enum_values is not None:
            data["enum_values"] = self.enum_values
        if self.generator is not None:
            data["generator"] = self.generator
        if self.dataset is not None:
            data["dataset"] = self.dataset
        if self.dependencies:
            data["dependencies"] = self.dependencies
        if self.constraints:
            data["constraints"] = self.constraints
        if self.tags:
            data["tags"] = self.tags
        if self.depth:
            data["depth"] = self.depth
        if not self.applicable:
            data["applicable"] = False
        if self.composite:
            data["composite"] = True
        if self.constituents:
            data["constituents"] = self.constituents
        if self.framework is not None:
            data["framework"] = self.framework
        return data

    @classmethod
    def from_dict(cls, data: dict[str, Any], location: str = "") -> "AttributeDefinition":
        attr_id = data.get("id")
        if not isinstance(attr_id, str) or not attr_id.strip():
            raise ValidationError("attribute requires a non-empty 'id'", location)
        label = data.get("label", attr_id)
        attr_type = _as_attr_type(data.get("type"), f"{location}.{attr_id}.type")
        category = data.get("category")
        if not isinstance(category, str) or not category.strip():
            raise ValidationError(
                f"attribute {attr_id!r} requires a 'category' id", f"{location}.{attr_id}")

        cardinality = _as_cardinality(
            data.get("cardinality"), f"{location}.{attr_id}.cardinality")

        def _opt_int(key: str) -> int | None:
            value = data.get(key)
            if value is None:
                return None
            if isinstance(value, bool) or not isinstance(value, int):
                raise ValidationError(
                    f"attribute {attr_id!r} {key!r} must be an integer",
                    f"{location}.{attr_id}.{key}")
            return value

        order = data.get("order", 0)
        if isinstance(order, bool) or not isinstance(order, int):
            raise ValidationError(
                f"attribute {attr_id!r} 'order' must be an integer",
                f"{location}.{attr_id}.order")

        generator = data.get("generator")
        if generator is not None and not isinstance(generator, dict):
            raise ValidationError(
                f"attribute {attr_id!r} 'generator' must be a mapping",
                f"{location}.{attr_id}.generator")

        gen_type = generator.get("type") if isinstance(generator, dict) else None
        if gen_type is not None and gen_type not in GENERATOR_TYPES:
            raise ValidationError(
                f"attribute {attr_id!r} has unknown generator type {gen_type!r}; "
                f"expected one of {sorted(GENERATOR_TYPES)}",
                f"{location}.{attr_id}.generator.type")

        return cls(
            id=attr_id,
            label=str(label),
            type=attr_type,
            category=category,
            description=str(data.get("description", "")),
            order=order,
            cardinality=cardinality,
            min_count=_opt_int("min_count"),
            max_count=_opt_int("max_count"),
            nullable=bool(data.get("nullable", True)),
            default=data.get("default"),
            unit=data.get("unit"),
            precision=_opt_int("precision"),
            display_units=list(data.get("display_units", []) or []),
            enum_values=data.get("enum_values"),
            generator=generator,
            dataset=data.get("dataset"),
            dependencies=list(data.get("dependencies", []) or []),
            constraints=list(data.get("constraints", []) or []),
            tags=list(data.get("tags", []) or []),
            depth=dict(data.get("depth", {}) or {}),
            applicable=bool(data.get("applicable", True)),
            composite=bool(data.get("composite", False)),
            constituents=list(data.get("constituents", []) or []),
            framework=data.get("framework"),
        )


@dataclass
class Schema:
    """An assembled schema: ordered categories and attributes keyed by id."""

    id: str
    version: str = "1"
    categories: dict[str, CategoryDefinition] = field(default_factory=dict)
    attributes: dict[str, AttributeDefinition] = field(default_factory=dict)

    def ordered_categories(self) -> list[CategoryDefinition]:
        return sorted(self.categories.values(), key=lambda c: (c.order, c.label))

    def attributes_in_category(self, category_id: str) -> list[AttributeDefinition]:
        attrs = [a for a in self.attributes.values() if a.category == category_id]
        return sorted(attrs, key=lambda a: (a.order, a.label))

    def get(self, attr_id: str) -> AttributeDefinition:
        try:
            return self.attributes[attr_id]
        except KeyError as exc:
            raise ValidationError(f"unknown attribute {attr_id!r}") from exc

    def to_dict(self) -> dict[str, Any]:
        return {
            "schema": {
                "id": self.id,
                "version": self.version,
                "categories": [
                    c.to_dict() for c in self.ordered_categories()
                ],
                "attributes": [
                    self.attributes[a].to_dict()
                    for a in sorted(self.attributes, key=lambda k: (self.attributes[k].order, self.attributes[k].label))
                ],
            }
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "Schema":
        root = data.get("schema", data)
        if not isinstance(root, dict):
            raise ValidationError("schema document must be a mapping")
        schema_id = root.get("id")
        if not isinstance(schema_id, str) or not schema_id.strip():
            raise ValidationError("schema requires an 'id'")
        version = str(root.get("version", "1"))

        categories: dict[str, CategoryDefinition] = {}
        for i, cat in enumerate(root.get("categories", []) or []):
            location = f"{schema_id}.categories[{i}]"
            if not isinstance(cat, dict):
                raise ValidationError("category entry must be a mapping", location)
            cdef = CategoryDefinition.from_dict(cat, location)
            if cdef.id in categories:
                raise ValidationError(f"duplicate category id {cdef.id!r}", location)
            categories[cdef.id] = cdef

        attributes: dict[str, AttributeDefinition] = {}
        for i, attr in enumerate(root.get("attributes", []) or []):
            location = f"{schema_id}.attributes[{i}]"
            if not isinstance(attr, dict):
                raise ValidationError("attribute entry must be a mapping", location)
            adef = AttributeDefinition.from_dict(attr, location)
            if adef.id in attributes:
                raise ValidationError(f"duplicate attribute id {adef.id!r}", location)
            if adef.category not in categories:
                raise ValidationError(
                    f"attribute {adef.id!r} references unknown category {adef.category!r}",
                    f"{location}.category")
            attributes[adef.id] = adef

        return cls(id=schema_id, version=version, categories=categories, attributes=attributes)
