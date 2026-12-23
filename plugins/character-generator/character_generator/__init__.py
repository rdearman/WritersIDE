"""WritersIDE standalone character generator.

A data-driven, offline random character generator for fiction authors.
This package exposes a typed Python API that drives the same engine used by the
CLI and the Textual TUI. It has no dependency on WritersIDE (WIDE) or on Textual
at the engine level: importing :mod:`character_generator.engine` and
:mod:`character_generator.service` must not import Textual.
"""

from __future__ import annotations

__version__ = "0.1.0"

# Public API surface (kept minimal and stable). Importing this top-level module
# must not import Textual, so the TUI is deliberately excluded.
from .models import (  # noqa: F401
    AttributeDefinition,
    CategoryDefinition,
    Entity,
    FieldState,
    GenerationProfile,
    Project,
    Provenance,
    Relationship,
    Schema,
)
from .service import Session  # noqa: F401

__all__ = [
    "__version__",
    "AttributeDefinition",
    "CategoryDefinition",
    "Entity",
    "FieldState",
    "GenerationProfile",
    "Project",
    "Provenance",
    "Relationship",
    "Schema",
    "Session",
]
