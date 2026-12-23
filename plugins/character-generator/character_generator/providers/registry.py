"""Dataset registry: named datasets plus selection helpers.

The registry stores normalised records under stable names and exposes weighted
or uniform selection with tag/locale/year filtering. It is the single source
the engine consults for dataset-backed generation.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Iterable, Sequence

from ..models.errors import ValidationError
from .record import Record


@dataclass
class DatasetRegistry:
    """A mapping of dataset name -> records."""

    datasets: dict[str, list[Record]] = field(default_factory=dict)
    manifests: dict[str, Any] = field(default_factory=dict)

    def add(self, name: str, records: Iterable[Record]) -> None:
        recs = list(records)
        self.datasets[name] = recs

    def get(self, name: str) -> list[Record]:
        if name not in self.datasets:
            raise ValidationError(f"unknown dataset {name!r}")
        return self.datasets[name]

    def has(self, name: str) -> bool:
        return name in self.datasets

    def names(self) -> list[str]:
        return sorted(self.datasets)

    def record_count(self, name: str) -> int:
        return len(self.get(name))

    def find_record(self, name: str, value: Any) -> Record | None:
        """Return the first record in ``name`` whose value equals ``value``.

        Used by the coherence engine to recover a source field's record
        metadata (locale/tags/associations) from its generated value.
        """
        for rec in self.get(name):
            if rec.value == value:
                return rec
        return None

    # -- filtering ----------------------------------------------------------

    @staticmethod
    def eligible(
        records: Sequence[Record],
        locale: str | None = None,
        category: str | None = None,
        year: int | None = None,
        tags: Iterable[str] = (),
        genre: str | None = None,
        exclude_tags: Iterable[str] = (),
    ) -> list[Record]:
        required_tags = set(tags)
        excluded = set(exclude_tags)
        out: list[Record] = []
        for rec in records:
            if locale is not None and rec.locale is not None and rec.locale != locale:
                continue
            if category is not None and rec.category is not None and rec.category != category:
                continue
            if year is not None:
                if rec.year_from is not None and year < rec.year_from:
                    continue
                if rec.year_to is not None and year > rec.year_to:
                    continue
            if genre is not None and rec.genre is not None and rec.genre != genre:
                continue
            rec_tags = set(rec.tags or [])
            if required_tags and not required_tags.issubset(rec_tags):
                continue
            if excluded and excluded.intersection(rec_tags):
                continue
            out.append(rec)
        return out

    def select(
        self,
        name: str,
        rng,
        mode: str = "balanced",
        locale: str | None = None,
        category: str | None = None,
        year: int | None = None,
        tags: Iterable[str] = (),
        genre: str | None = None,
        exclude_tags: Iterable[str] = (),
    ) -> Record:
        """Select one record; raises ValidationError if none are eligible."""
        candidates = self.eligible(
            self.get(name), locale, category, year, tags, genre, exclude_tags)
        if not candidates:
            raise ValidationError(
                f"no eligible records in dataset {name!r} for the requested filters")
        return rng.weighted_choice(
            [(r.value, r.weight) for r in candidates], mode=mode)
