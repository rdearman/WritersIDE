"""Application service layer: commands, transactions, undo/redo, session state.

The service drives the same engine used by the CLI and TUI. It owns the
character collection, editing operations, locking, regeneration, alternatives
and undo/redo as atomic operations (specification §5.5).
"""

from .session import Session  # noqa: F401

__all__ = ["Session"]
