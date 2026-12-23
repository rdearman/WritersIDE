"""Base model errors with stable, machine-friendly contracts."""

from __future__ import annotations


class ModelError(Exception):
    """Base class for all model-level errors raised by this package."""


class ValidationError(ModelError):
    """A definition or value failed validation.

    ``location`` is a dotted path (e.g. ``schemas.basic.attributes.height``)
    and ``detail`` is a human-readable explanation.
    """

    def __init__(self, detail: str, location: str | None = None) -> None:
        self.detail = detail
        self.location = location
        message = detail if location is None else f"{location}: {detail}"
        super().__init__(message)
