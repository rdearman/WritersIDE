"""Project model: generation profiles, settings and the character collection.

The Project owns the schema reference, generation settings (genre, year,
locale, seed, probability mode, depth), entities (characters) and relationships.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

import uuid

from .entity import Entity, Relationship, is_valid_id
from .errors import ValidationError

PROBABILITY_MODES = {"realistic", "balanced", "uniform", "unusual"}
COHERENCE_MODES = {"independent", "coherent", "contradictory"}
DEPTH_LEVELS = {"minimal", "basic", "standard", "detailed", "comprehensive", "custom"}
GENRES = {"contemporary", "historical", "fantasy", "science_fiction", "custom"}


@dataclass
class GenerationProfile:
    """Generation settings for a character (specification §6)."""

    depth: str = "standard"
    genre: str = "contemporary"
    setting_year: int | None = None
    locale: str | None = None
    probability_mode: str = "balanced"
    coherence_mode: str = "coherent"
    frameworks: list[str] = field(default_factory=list)
    seed: int | None = None
    age_min: int | None = None
    age_max: int | None = None
    gender: str | None = None
    fields: dict[str, Any] = field(default_factory=dict)  # author initial values/constraints

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {
            "depth": self.depth,
            "genre": self.genre,
            "probability_mode": self.probability_mode,
            "coherence_mode": self.coherence_mode,
        }
        if self.frameworks:
            data["frameworks"] = list(self.frameworks)
        if self.setting_year is not None:
            data["setting_year"] = self.setting_year
        if self.locale is not None:
            data["locale"] = self.locale
        if self.seed is not None:
            data["seed"] = self.seed
        if self.age_min is not None:
            data["age_min"] = self.age_min
        if self.age_max is not None:
            data["age_max"] = self.age_max
        if self.gender is not None:
            data["gender"] = self.gender
        if self.fields:
            data["fields"] = self.fields
        return data

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "GenerationProfile":
        if not isinstance(data, dict):
            raise ValidationError("profile must be a mapping")
        depth = data.get("depth", "standard")
        genre = data.get("genre", "contemporary")
        mode = data.get("probability_mode", "balanced")
        coherence = data.get("coherence_mode", "coherent")
        if depth not in DEPTH_LEVELS:
            raise ValidationError(f"unknown depth {depth!r}")
        if genre not in GENRES:
            raise ValidationError(f"unknown genre {genre!r}")
        if mode not in PROBABILITY_MODES:
            raise ValidationError(f"unknown probability mode {mode!r}")
        if coherence not in COHERENCE_MODES:
            raise ValidationError(f"unknown coherence mode {coherence!r}")
        seed = data.get("seed")
        if seed is not None and not isinstance(seed, int):
            raise ValidationError("profile seed must be an integer")
        return cls(
            depth=depth,
            genre=genre,
            setting_year=data.get("setting_year"),
            locale=data.get("locale"),
            probability_mode=mode,
            coherence_mode=coherence,
            frameworks=list(data.get("frameworks", []) or []),
            seed=seed,
            age_min=data.get("age_min"),
            age_max=data.get("age_max"),
            gender=data.get("gender"),
            fields=dict(data.get("fields", {}) or {}),
        )


@dataclass
class Project:
    """Top-level project document (versioned JSON interchange)."""

    format_version: str = "1"
    id: str = field(default_factory=lambda: str(uuid.uuid4()))
    name: str = "Untitled Project"
    schema_id: str = "basic"
    schema_version: str = "1"
    profile: GenerationProfile = field(default_factory=GenerationProfile)
    entities: list[Entity] = field(default_factory=list)
    relationships: list[Relationship] = field(default_factory=list)
    created: str | None = None

    # -- entity convenience -------------------------------------------------

    def character_ids(self) -> list[str]:
        return [e.id for e in self.entities if e.type == "character"]

    def get_entity(self, entity_id: str) -> Entity | None:
        for entity in self.entities:
            if entity.id == entity_id:
                return entity
        return None

    def add_entity(self, entity: Entity) -> None:
        if self.get_entity(entity.id) is not None:
            raise ValidationError(f"duplicate entity id {entity.id!r}")
        self.entities.append(entity)

    def remove_entity(self, entity_id: str) -> bool:
        """Remove an entity and any relationships that reference it."""
        if self.get_entity(entity_id) is None:
            return False
        self.entities = [e for e in self.entities if e.id != entity_id]
        self.relationships = [
            r for r in self.relationships
            if r.source_id != entity_id and r.target_id != entity_id
        ]
        return True

    def validate_references(self) -> list[str]:
        """Return a list of human-readable reference problems (empty if valid)."""
        known = {e.id for e in self.entities}
        problems: list[str] = []
        for rel in self.relationships:
            if rel.source_id not in known:
                problems.append(f"relationship {rel.id} source {rel.source_id} missing")
            if rel.target_id not in known:
                problems.append(f"relationship {rel.id} target {rel.target_id} missing")
        return problems

    def to_dict(self) -> dict[str, Any]:
        return {
            "format_version": self.format_version,
            "id": self.id,
            "name": self.name,
            "schema": {
                "id": self.schema_id,
                "version": self.schema_version,
            },
            "profile": self.profile.to_dict(),
            "entities": [e.to_dict() for e in self.entities],
            "relationships": [r.to_dict() for r in self.relationships],
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "Project":
        if not isinstance(data, dict):
            raise ValidationError("project document must be a mapping")
        format_version = str(data.get("format_version", "1"))
        schema = data.get("schema", {})
        if not isinstance(schema, dict):
            raise ValidationError("project 'schema' must be a mapping")
        profile = GenerationProfile.from_dict(data.get("profile", {}))
        entities_raw = data.get("entities", [])
        if not isinstance(entities_raw, list):
            raise ValidationError("project 'entities' must be a list")
        relationships_raw = data.get("relationships", [])
        if not isinstance(relationships_raw, list):
            raise ValidationError("project 'relationships' must be a list")

        project = cls(
            format_version=format_version,
            id=str(data.get("id", "")),
            name=str(data.get("name", "Untitled Project")),
            schema_id=str(schema.get("id", "basic")),
            schema_version=str(schema.get("version", "1")),
            profile=profile,
        )
        for entry in entities_raw:
            project.add_entity(Entity.from_dict(entry))
        for entry in relationships_raw:
            project.relationships.append(Relationship.from_dict(entry))
        return project
