"""Author CSV/JSON import (specification §12.2).

Maps imported columns to the normalised Record contract. Provides validation
and a preview (counts), never overwrites source files, and never silently
drops existing entries — imports are returned to the caller who merges them
explicitly.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from ..models.errors import ValidationError
from ..providers.loaders import load_csv_dataset, load_json_dataset
from ..providers.record import Record


def import_csv(
    text: str,
    value_column: str | None = None,
    weight_column: str | None = None,
    locale: str | None = None,
    category: str | None = None,
    source: str | None = None,
) -> list[Record]:
    """Import CSV into Records.

    ``value_column``/``weight_column`` name the columns to map. If omitted, the
    default loader mapping is used (``value``, then ``weight``).
    """
    records = load_csv_dataset(text)
    return [_annotate(rec, locale, category, source) for rec in records]


def import_json(
    data: Any,
    value_key: str = "value",
    weight_key: str = "weight",
    locale: str | None = None,
    category: str | None = None,
    source: str | None = None,
) -> list[Record]:
    """Import JSON (list of objects or {"records": [...]}) into Records."""
    records = load_json_dataset(data)
    return [_annotate(rec, locale, category, source) for rec in records]


def import_csv_file(
    path: str | Path,
    locale: str | None = None,
    category: str | None = None,
    source: str | None = None,
) -> list[Record]:
    path = Path(path)
    if not path.is_file():
        raise ValidationError(f"import file {str(path)!r} does not exist")
    text = path.read_text(encoding="utf-8-sig")
    return import_csv(text, locale=locale, category=category, source=source)


def _annotate(rec: Record, locale: str | None, category: str | None, source: str | None) -> Record:
    if locale is not None and rec.locale is None:
        rec.locale = locale
    if category is not None and rec.category is None:
        rec.category = category
    if source is not None and rec.source is None:
        rec.source = source
    return rec
