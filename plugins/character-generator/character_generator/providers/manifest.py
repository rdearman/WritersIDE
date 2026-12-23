"""Dataset manifest: provenance, licence and coverage metadata."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

from ..models.errors import ValidationError


@dataclass
class DatasetManifest:
    """Metadata describing a dataset directory (specification §12.2)."""

    id: str
    name: str = ""
    description: str = ""
    version: str = "1"
    source: str = ""
    licence: str = ""
    attribution: str = ""
    records: int = 0
    files: list[str] = field(default_factory=list)
    notes: str = ""

    def to_dict(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "description": self.description,
            "version": self.version,
            "source": self.source,
            "licence": self.licence,
            "attribution": self.attribution,
            "records": self.records,
            "files": self.files,
            "notes": self.notes,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "DatasetManifest":
        if not isinstance(data, dict):
            raise ValidationError("manifest must be a mapping")
        manifest_id = data.get("id")
        if not isinstance(manifest_id, str) or not manifest_id:
            raise ValidationError("manifest requires an 'id'")
        return cls(
            id=manifest_id,
            name=str(data.get("name", "")),
            description=str(data.get("description", "")),
            version=str(data.get("version", "1")),
            source=str(data.get("source", "")),
            licence=str(data.get("licence", "")),
            attribution=str(data.get("attribution", "")),
            records=int(data.get("records", 0)),
            files=list(data.get("files", []) or []),
            notes=str(data.get("notes", "")),
        )
