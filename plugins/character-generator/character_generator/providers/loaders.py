"""Dataset loaders for CSV, JSON and YAML files."""

from __future__ import annotations

import csv
import io
import json
from pathlib import Path
from typing import Any

from ..models.errors import ValidationError
from .record import Record

MAX_CSV_BYTES = 50 * 1024 * 1024  # 50 MiB guard


def _decode_bytes(raw: bytes, path: str) -> str:
    for encoding in ("utf-8", "utf-8-sig", "latin-1"):
        try:
            return raw.decode(encoding)
        except UnicodeDecodeError:
            continue
    raise ValidationError(f"could not decode {path!r} as UTF-8")


def load_csv_dataset(text: str, path: str = "<csv>") -> list[Record]:
    """Parse a simple CSV into Records.

    Recognises the following column sets:

    - single column ``value`` (weight defaults to 1)
    - ``value,weight``
    - ``value,weight,locale`` (and optionally ``category``, ``tags``)
    - ``value,weight,id,...`` with a header row

    A header row is detected when the first cell of the first row is a non-empty
    non-numeric string that is not a plausible value (i.e. looks like a header).
    """
    if len(text.encode("utf-8")) > MAX_CSV_BYTES:
        raise ValidationError(f"CSV {path!r} exceeds size limit")

    reader = csv.reader(io.StringIO(text))
    rows = [row for row in reader if any(cell.strip() for cell in row)]
    if not rows:
        raise ValidationError(f"CSV {path!r} is empty")

    header: list[str] | None = None
    first = rows[0]
    # Heuristic: header if every cell in first row is alphabetic and doesn't look like a value
    if all(_looks_like_header(cell) for cell in first):
        header = [c.strip().lower() for c in first]
        rows = rows[1:]
        if not rows:
            raise ValidationError(f"CSV {path!r} has a header but no data rows")

    records: list[Record] = []
    for i, row in enumerate(rows, start=1):
        if not any(cell.strip() for cell in row):
            continue
        if header is not None:
            if len(row) != len(header):
                raise ValidationError(
                    f"CSV {path!r} row {i} has {len(row)} columns, expected {len(header)}")
            mapped = dict(zip(header, row))
            records.append(_record_from_mapping(mapped, path, i))
        else:
            records.append(_record_from_positional(row, path, i))
    return records


def _looks_like_header(cell: str) -> bool:
    stripped = cell.strip()
    if not stripped:
        return True  # empty header cell allowed
    lowered = stripped.lower()
    header_tokens = {
        "value", "weight", "id", "locale", "culture", "category", "country",
        "year_from", "year_to", "tags", "genre", "source", "name", "given_name",
        "surname", "sex", "gender", "count", "frequency", "association",
        "associations", "region", "tier", "era", "body",
    }
    # Only recognised column names (or empty) are treated as a header cell.
    # An arbitrary data value like "apple" must NOT be mistaken for a header.
    return lowered in header_tokens


def _record_from_mapping(mapped: dict[str, str], path: str, line: int) -> Record:
    # "value" is the canonical column; "name" is accepted as an alias.
    raw_value = mapped.get("value", mapped.get("name"))
    if raw_value is None:
        raise ValidationError(
            f"CSV {path!r} row {line} has no 'value' column")
    try:
        return Record(
            value=_coerce_scalar(raw_value),
            weight=float(mapped.get("weight", "1") or 1),
            id=mapped.get("id") or None,
            locale=mapped.get("locale") or mapped.get("culture") or None,
            category=mapped.get("category") or None,
            country=mapped.get("country") or None,
            year_from=_opt_int(mapped.get("year_from")),
            year_to=_opt_int(mapped.get("year_to")),
            tags=_opt_list(mapped.get("tags")),
            genre=mapped.get("genre") or None,
            source=mapped.get("source") or None,
            associations=_opt_associations(mapped.get("associations")),
        )
    except (ValueError, ValidationError) as exc:
        raise ValidationError(f"CSV {path!r} row {line}: {exc}") from exc


def _record_from_positional(row: list[str], path: str, line: int) -> Record:
    try:
        if len(row) == 1:
            return Record(value=_coerce_scalar(row[0]))
        value = _coerce_scalar(row[0])
        weight = float(row[1])
        locale = row[2].strip() if len(row) > 2 and row[2].strip() else None
        category = row[3].strip() if len(row) > 3 and row[3].strip() else None
        return Record(value=value, weight=weight, locale=locale, category=category)
    except (ValueError, ValidationError) as exc:
        raise ValidationError(f"CSV {path!r} row {line}: {exc}") from exc


def _coerce_scalar(value: str) -> Any:
    stripped = value.strip()
    if stripped.lower() in ("true",):
        return True
    if stripped.lower() in ("false",):
        return False
    # try int, then float, else leave as string
    try:
        return int(stripped)
    except ValueError:
        pass
    try:
        return float(stripped)
    except ValueError:
        return value.strip()


def _opt_int(value: str | None) -> int | None:
    if value is None or not value.strip():
        return None
    return int(value.strip())


def _opt_list(value: str | None) -> list[str]:
    if value is None or not value.strip():
        return []
    return [part.strip() for part in value.split(";") if part.strip()]


def _opt_associations(value: str | None) -> dict[str, Any]:
    """Parse an ``associations`` CSV cell into a dict.

    Supports two compact forms (CG-003):

    - JSON object: ``{"given_name": ["Margaret","Maggie"]}``
    - ``key=val1,val2;key2=val3`` pairs.
    """
    import json

    if value is None or not value.strip():
        return {}
    stripped = value.strip()
    if stripped.startswith("{"):
        try:
            parsed = json.loads(stripped)
            return parsed if isinstance(parsed, dict) else {}
        except json.JSONDecodeError as exc:
            raise ValidationError(f"invalid associations JSON: {exc}") from exc
    result: dict[str, Any] = {}
    for pair in stripped.split(";"):
        pair = pair.strip()
        if not pair or "=" not in pair:
            continue
        key, _, vals = pair.partition("=")
        key = key.strip()
        raw_vals = [v.strip() for v in vals.split(",") if v.strip()]
        parsed_vals = [_coerce_scalar(v) for v in raw_vals]
        if key in result:
            # Duplicate key: merge into a list.
            existing = result[key]
            if isinstance(existing, list):
                existing.extend(parsed_vals)
            else:
                result[key] = [existing] + parsed_vals
        else:
            result[key] = parsed_vals[0] if len(parsed_vals) == 1 else parsed_vals
    return result


def load_json_dataset(data: Any, path: str = "<json>") -> list[Record]:
    """Parse a JSON dataset.

    Accepts either a list of record objects or a ``{"records": [...]}`` mapping.
    """
    if isinstance(data, dict) and "records" in data:
        data = data["records"]
    if not isinstance(data, list):
        raise ValidationError(f"JSON dataset {path!r} must be a list or {{records: [...]}}")
    records: list[Record] = []
    for i, entry in enumerate(data, start=1):
        if isinstance(entry, dict):
            records.append(Record.from_dict(entry))
        else:
            records.append(Record(value=entry))
    return records


def load_yaml_dataset(data: Any, path: str = "<yaml>") -> list[Record]:
    """Parse a YAML dataset (same shape as JSON)."""
    return load_json_dataset(data, path)


def discover_datasets(directory: str | Path) -> dict[str, list[Record]]:
    """Load all *.csv, *.json, *.yaml files in a directory keyed by stem name."""
    directory = Path(directory)
    result: dict[str, list[Record]] = {}
    if not directory.is_dir():
        raise ValidationError(f"dataset directory {str(directory)!r} does not exist")
    for ext, loader in ((".csv", "csv"), (".json", "json"), (".yaml", "yaml"), (".yml", "yaml")):
        for path in sorted(directory.glob(f"*{ext}")):
            name = path.stem
            text = path.read_text(encoding="utf-8")
            if loader == "csv":
                records = load_csv_dataset(text, str(path))
            elif loader == "json":
                records = load_json_dataset(json.loads(text), str(path))
            else:
                records = load_yaml_dataset(_load_yaml(text), str(path))
            result[name] = records
    return result


def _load_yaml(text: str) -> Any:
    import yaml

    return yaml.safe_load(text)
