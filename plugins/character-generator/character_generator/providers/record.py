"""A single normalised dataset record (specification §12.2)."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

from ..models.errors import ValidationError


@dataclass
class Record:
    """One selectable value within a dataset.

    ``weight`` defaults to 1.0. Tags/filters (locale, category, tags, year
    range, genre, associations) are optional eligibility metadata used by the
    engine's selection filtering.
    """

    value: Any
    weight: float = 1.0
    id: str | None = None
    locale: str | None = None
    category: str | None = None
    country: str | None = None
    year_from: int | None = None
    year_to: int | None = None
    tags: list[str] = field(default_factory=list)
    genre: str | None = None
    source: str | None = None
    associations: dict[str, Any] = field(default_factory=dict)

    def __post_init__(self) -> None:
        if not isinstance(self.weight, (int, float)) or isinstance(self.weight, bool):
            raise ValidationError(f"record {self.id!r} weight must be numeric")
        import math

        if not math.isfinite(float(self.weight)):
            raise ValidationError(f"record {self.id!r} weight must be finite")
        if float(self.weight) < 0:
            raise ValidationError(f"record {self.id!r} weight must not be negative")

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"value": self.value, "weight": self.weight}
        if self.id is not None:
            data["id"] = self.id
        if self.locale is not None:
            data["locale"] = self.locale
        if self.category is not None:
            data["category"] = self.category
        if self.country is not None:
            data["country"] = self.country
        if self.year_from is not None:
            data["year_from"] = self.year_from
        if self.year_to is not None:
            data["year_to"] = self.year_to
        if self.tags:
            data["tags"] = self.tags
        if self.genre is not None:
            data["genre"] = self.genre
        if self.source is not None:
            data["source"] = self.source
        if self.associations:
            data["associations"] = self.associations
        return data

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "Record":
        if not isinstance(data, dict):
            raise ValidationError("dataset record must be a mapping")
        if "value" not in data:
            raise ValidationError("dataset record requires a 'value'")
        weight = data.get("weight", 1.0)
        return cls(
            value=data["value"],
            weight=float(weight),
            id=data.get("id"),
            locale=data.get("locale"),
            category=data.get("category"),
            country=data.get("country"),
            year_from=data.get("year_from"),
            year_to=data.get("year_to"),
            tags=list(data.get("tags", []) or []),
            genre=data.get("genre"),
            source=data.get("source"),
            associations=dict(data.get("associations", {}) or {}),
        )
