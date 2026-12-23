"""Value types, cardinality, field state and provenance.

A :class:`FieldState` wraps a typed value with lock/protection state and
provenance. An *unset* field is distinct from zero, false, an empty list or a
deliberately chosen blank string (specification §4.1).
"""

from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum
from typing import Any

from .errors import ValidationError


class AttrType(str, Enum):
    """Supported attribute value types."""

    STRING = "string"
    BOOLEAN = "boolean"
    INTEGER = "integer"
    DECIMAL = "decimal"
    YEAR = "year"
    DATE = "date"
    ENUM = "enumeration"
    LIST = "list"
    ENTITY = "structured_entity"
    REFERENCE = "entity_reference"

    def __str__(self) -> str:  # pragma: no cover - cosmetic
        return self.value


class Cardinality(str, Enum):
    """Field cardinality."""

    SINGLE = "single"      # exactly one when present
    OPTIONAL = "optional"  # zero or one
    REPEATED = "repeated"  # zero or more


class Origin(str, Enum):
    """How a field value came to be."""

    UNSET = "unset"
    MANUAL = "manual"
    GENERATED = "generated"
    IMPORTED = "imported"
    DERIVED = "derived"


@dataclass(frozen=True)
class Provenance:
    """Record of how a value was produced.

    ``generator``, ``dataset``, ``rule`` and ``parent`` are optional
    identifiers that describe the source of a generated/derived value. These
    are informational (reproducibility/explanations) and never influence
    generation itself.
    """

    origin: Origin = Origin.UNSET
    generator: str | None = None
    dataset: str | None = None
    rule: str | None = None
    parent: str | None = None

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {"origin": self.origin.value}
        for key in ("generator", "dataset", "rule", "parent"):
            value = getattr(self, key)
            if value is not None:
                data[key] = value
        return data

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "Provenance":
        origin = data.get("origin", Origin.UNSET.value)
        try:
            origin_enum = Origin(origin)
        except ValueError as exc:
            raise ValidationError(f"unknown provenance origin {origin!r}") from exc
        return cls(
            origin=origin_enum,
            generator=data.get("generator"),
            dataset=data.get("dataset"),
            rule=data.get("rule"),
            parent=data.get("parent"),
        )


@dataclass
class FieldState:
    """A single attribute value plus its lock state, provenance and review flag.

    ``locked`` means generation must never overwrite the value (a manual or
    protected value). ``stale`` marks a value that may need re-review because a
    dependency changed; generation never silently changes it.

    Lock model (Phase 1A, CG-002):

    - ``lock_kind`` distinguishes an *explicit* lock (author-applied) from an
      *inherited* lock (imposed by a derived composite attribute to preserve
      consistency). ``lock_kind`` is ``None`` when unlocked.
    - ``lock_sources`` records which composite attribute ids imposed an
      inherited lock. A constituent may be inherited-locked by several
      composites; it is only unlocked when every source has released it and no
      explicit lock remains.
    - ``locked`` remains the effective protection flag (True for both kinds).
    """

    value: Any = None
    locked: bool = False
    provenance: Provenance = field(default_factory=Provenance)
    stale: bool = False
    lock_kind: str | None = None
    lock_sources: list[str] = field(default_factory=list)

    # -- lock manipulation helpers -----------------------------------------

    def mark_explicit_lock(self) -> None:
        self.locked = True
        self.lock_kind = "explicit"
        self.lock_sources = []

    def mark_inherited_lock(self, source: str) -> None:
        self.locked = True
        if source not in self.lock_sources:
            self.lock_sources.append(source)
        # Preserve an explicit lock kind if one was already applied.
        if self.lock_kind != "explicit":
            self.lock_kind = "inherited"

    def release_inherited(self, source: str) -> None:
        """Remove one inherited-lock source; downgrade to unlocked if empty.

        An explicit lock is never released by this method; it remains locked.
        """
        if source in self.lock_sources:
            self.lock_sources.remove(source)
        if not self.lock_sources and self.lock_kind == "inherited":
            self.locked = False
            self.lock_kind = None

    def mark_unlocked(self) -> None:
        self.locked = False
        self.lock_kind = None
        self.lock_sources = []

    @property
    def is_set(self) -> bool:
        """True when the field has a value distinct from unset."""
        return self.provenance.origin is not Origin.UNSET

    @property
    def explicitly_locked(self) -> bool:
        return self.lock_kind == "explicit"

    def to_dict(self) -> dict[str, Any]:
        data = {
            "value": self.value,
            "locked": self.locked,
            "provenance": self.provenance.to_dict(),
            "stale": self.stale,
        }
        if self.lock_kind is not None:
            data["lock_kind"] = self.lock_kind
        if self.lock_sources:
            data["lock_sources"] = list(self.lock_sources)
        return data

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "FieldState":
        locked = bool(data.get("locked", False))
        lock_kind = data.get("lock_kind")
        if lock_kind is None and locked:
            # Backward compatibility: pre-1A persisted explicit locks.
            lock_kind = "explicit"
        if lock_kind not in (None, "explicit", "inherited"):
            raise ValidationError(f"unknown lock_kind {lock_kind!r}")
        return cls(
            value=data.get("value"),
            locked=locked,
            provenance=Provenance.from_dict(data.get("provenance", {})),
            stale=bool(data.get("stale", False)),
            lock_kind=lock_kind,
            lock_sources=list(data.get("lock_sources", []) or []),
        )

    def clone(self) -> "FieldState":
        return FieldState(
            value=self.value,
            locked=self.locked,
            provenance=self.provenance,
            stale=self.stale,
            lock_kind=self.lock_kind,
            lock_sources=list(self.lock_sources),
        )
