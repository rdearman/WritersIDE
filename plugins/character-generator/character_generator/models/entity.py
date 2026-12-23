"""Entities and relationships (specification §4.2).

Entities hold dynamically defined attributes; relationships are typed links
between entity IDs. Stable UUIDs are used everywhere; a character's mutable
name is never used as a reference.
"""

from __future__ import annotations

import uuid
from dataclasses import dataclass, field
from typing import Any

from .errors import ValidationError
from .values import FieldState


def new_id() -> str:
    """Return a new stable entity identifier (UUID4 string)."""
    return str(uuid.uuid4())


def is_valid_id(value: Any) -> bool:
    if not isinstance(value, str) or not value:
        return False
    try:
        uuid.UUID(value)
    except (ValueError, AttributeError):
        return False
    return True


@dataclass
class Entity:
    """An object with a stable ID, type and dynamically defined attributes."""

    id: str
    type: str = "character"
    attributes: dict[str, FieldState] = field(default_factory=dict)
    owner_id: str | None = None

    def __post_init__(self) -> None:
        if not is_valid_id(self.id):
            raise ValidationError(f"invalid entity id {self.id!r}")
        if self.owner_id is not None and not is_valid_id(self.owner_id):
            raise ValidationError(f"invalid owner id {self.owner_id!r}")

    def get(self, attr_id: str) -> FieldState | None:
        return self.attributes.get(attr_id)

    def to_dict(self) -> dict[str, Any]:
        data = {
            "id": self.id,
            "type": self.type,
            "attributes": {
                key: value.to_dict() for key, value in self.attributes.items()
            },
        }
        if self.owner_id is not None:
            data["owner_id"] = self.owner_id
        return data

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "Entity":
        if not isinstance(data, dict):
            raise ValidationError("entity must be a mapping")
        entity_id = data.get("id")
        if not is_valid_id(entity_id):
            raise ValidationError(f"entity has invalid or missing id {entity_id!r}")
        attributes: dict[str, FieldState] = {}
        raw = data.get("attributes", {})
        if not isinstance(raw, dict):
            raise ValidationError(f"entity {entity_id!r} attributes must be a mapping")
        for key, value in raw.items():
            if not isinstance(value, dict):
                raise ValidationError(
                    f"entity {entity_id!r} attribute {key!r} must be a mapping")
            attributes[key] = FieldState.from_dict(value)
        return cls(
            id=entity_id,
            type=str(data.get("type", "character")),
            attributes=attributes,
            owner_id=data.get("owner_id"),
        )

    def clone_with_new_id(self) -> "Entity":
        """Duplicate the entity with a fresh ID and copied (not shared) state."""
        new = Entity(id=new_id(), type=self.type, owner_id=self.owner_id)
        new.attributes = {k: v.clone() for k, v in self.attributes.items()}
        return new


@dataclass
class Relationship:
    """A typed, optionally directional link between two entity IDs."""

    id: str
    type: str
    source_id: str
    target_id: str
    attributes: dict[str, FieldState] = field(default_factory=dict)

    def __post_init__(self) -> None:
        if not is_valid_id(self.id):
            raise ValidationError(f"invalid relationship id {self.id!r}")
        if not is_valid_id(self.source_id):
            raise ValidationError(f"invalid relationship source id {self.source_id!r}")
        if not is_valid_id(self.target_id):
            raise ValidationError(f"invalid relationship target id {self.target_id!r}")

    def to_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "type": self.type,
            "source_id": self.source_id,
            "target_id": self.target_id,
            "attributes": {
                key: value.to_dict() for key, value in self.attributes.items()
            },
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "Relationship":
        if not isinstance(data, dict):
            raise ValidationError("relationship must be a mapping")
        rel_id = data.get("id")
        if not is_valid_id(rel_id):
            raise ValidationError(f"relationship has invalid or missing id {rel_id!r}")
        attributes: dict[str, FieldState] = {}
        raw = data.get("attributes", {})
        if not isinstance(raw, dict):
            raise ValidationError(f"relationship {rel_id!r} attributes must be a mapping")
        for key, value in raw.items():
            if not isinstance(value, dict):
                raise ValidationError(
                    f"relationship {rel_id!r} attribute {key!r} must be a mapping")
            attributes[key] = FieldState.from_dict(value)
        return cls(
            id=rel_id,
            type=str(data.get("type", "related")),
            source_id=str(data.get("source_id", "")),
            target_id=str(data.get("target_id", "")),
            attributes=attributes,
        )
