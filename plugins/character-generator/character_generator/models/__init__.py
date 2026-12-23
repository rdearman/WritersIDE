"""Typed data models for the character generator.

These models are plain dataclasses with explicit ``to_dict``/``from_dict``
serialisation so that persistence, export and future WIDE interchange all share
one canonical representation. No Textual or WIDE imports appear here.
"""

from .values import AttrType, Cardinality, FieldState, Provenance  # noqa: F401
from .schema import (  # noqa: F401
    AttributeDefinition,
    CategoryDefinition,
    Schema,
)
from .entity import Entity, Relationship  # noqa: F401
from .project import GenerationProfile, Project  # noqa: F401
from .units import (  # noqa: F401
    convert_to_display,
    display_value,
    format_measurement,
)
from .errors import ModelError, ValidationError  # noqa: F401

__all__ = [
    "AttrType",
    "Cardinality",
    "FieldState",
    "Provenance",
    "AttributeDefinition",
    "CategoryDefinition",
    "Schema",
    "Entity",
    "Relationship",
    "GenerationProfile",
    "Project",
    "convert_to_display",
    "display_value",
    "format_measurement",
    "ModelError",
    "ValidationError",
]
