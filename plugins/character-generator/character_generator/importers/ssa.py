"""US Social Security Administration national baby names importer.

Source format (https://www.ssa.gov/oact/babynames/limits.html and the national
data file at https://www.ssa.gov/oact/babynames/names.zip):

    Each line is comma-separated: ``name,sex,count`` (UTF-8, no header).

``sex`` is ``M`` or ``F``. ``count`` is the number of births in that year for
that name/sex. The importer normalises these into weighted :class:`Record`
objects with ``locale=en-US``, ``category=given_name``, ``name_gender`` tag and
a source annotation.

Licence note: SSA baby names are United States government public-domain data
(public domain under US law; the SSA provides the data for public use). See
DATA_SOURCES.md for acquisition instructions and attribution.
"""

from __future__ import annotations

import csv
import io
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from ..models.errors import ValidationError
from ..providers.record import Record

MAX_LINE_BYTES = 50 * 1024 * 1024


@dataclass
class SSAImporter:
    """Import SSA national name files (name,sex,count)."""

    locale: str = "en-US"
    source: str = "US Social Security Administration (ssa.gov/oact/babynames)"
    year: int | None = None

    def import_text(self, text: str) -> list[Record]:
        if len(text.encode("utf-8")) > MAX_LINE_BYTES:
            raise ValidationError("SSA file exceeds size limit")
        reader = csv.reader(io.StringIO(text))
        records: list[Record] = []
        seen_ids: set[str] = set()
        for line_no, row in enumerate(reader, start=1):
            if not row or not any(cell.strip() for cell in row):
                continue
            if len(row) != 3:
                raise ValidationError(
                    f"SSA line {line_no}: expected 3 columns (name,sex,count), got {len(row)}")
            name, sex, count_str = (cell.strip() for cell in row)
            sex = sex.upper()
            if sex not in ("M", "F"):
                raise ValidationError(
                    f"SSA line {line_no}: sex must be M or F, got {sex!r}")
            try:
                count = int(count_str)
            except ValueError as exc:
                raise ValidationError(
                    f"SSA line {line_no}: count must be an integer") from exc
            if count < 0:
                raise ValidationError(
                    f"SSA line {line_no}: count must not be negative")
            gender = "male" if sex == "M" else "female"
            rec_id = f"ssa_{name.lower()}_{sex.lower()}"
            if rec_id in seen_ids:
                # Duplicate name/sex across years: aggregate weights.
                existing = records[-1]
                # find and merge
                for rec in records:
                    if rec.id == rec_id:
                        rec.weight += count
                        break
                continue
            seen_ids.add(rec_id)
            records.append(Record(
                value=name,
                weight=float(count),
                id=rec_id,
                locale=self.locale,
                category="given_name",
                year_from=self.year,
                year_to=self.year,
                tags=[f"name_gender:{gender}"],
                source=self.source,
            ))
        if not records:
            raise ValidationError("SSA file contained no valid records")
        return records

    def import_file(self, path: str | Path) -> list[Record]:
        path = Path(path)
        if not path.is_file():
            raise ValidationError(f"SSA file {str(path)!r} does not exist")
        text = path.read_text(encoding="utf-8-sig")
        return self.import_text(text)


def import_ssa_file(path: str | Path, year: int | None = None) -> list[Record]:
    """Convenience: import an SSA name file from disk."""
    return SSAImporter(year=year).import_file(path)
