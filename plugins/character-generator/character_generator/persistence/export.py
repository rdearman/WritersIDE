"""Structured exports: JSON, Markdown and plain text (specification §13.6, §14).

JSON export is lossless for supported character data and machine-readable.
Markdown and plain-text group user-facing labels and rendered values by
category. Canonical metric units are preserved in structured interchange;
display rendering (metric/imperial) is a presentation concern applied here
without mutating stored values.
"""

from __future__ import annotations

import json
from typing import Any

from ..models.entity import Entity
from ..models.project import Project
from ..models.schema import Schema
from ..models.units import format_measurement


def _render_value(value: Any, unit: str | None, precision: int | None) -> Any:
    """Render a value for human-readable export. Lists render as 'a, b, c'.

    Structured-entity values (e.g. personality score-band interpretations) are
    dicts with ``label``/``description``; they render as "Label — description".
    """
    if isinstance(value, dict) and "description" in value:
        label = value.get("label", "")
        description = value.get("description", "")
        if label:
            return f"{label} — {description}"
        return description
    if isinstance(value, list):
        return ", ".join(str(v) for v in value)
    if unit is not None and isinstance(value, (int, float)):
        return format_measurement(value, unit, precision)
    if value is None:
        return ""
    return value


def export_json(project: Project) -> str:
    """Lossless machine-readable JSON export (same shape as persistence)."""
    return json.dumps(project.to_dict(), ensure_ascii=False, indent=2, sort_keys=True)


def _group_by_category(entity: Entity, schema: Schema) -> list[tuple[str, list[tuple[str, Any, bool]]]]:
    """Return [(category_label, [(attr_label, rendered_value, locked), ...])]."""
    grouped: list[tuple[str, list[tuple[str, Any, bool]]]] = []
    for cat in schema.ordered_categories():
        rows: list[tuple[str, Any, bool]] = []
        for attr in schema.attributes_in_category(cat.id):
            state = entity.attributes.get(attr.id)
            if state is None or not state.is_set:
                continue
            rendered = _render_value(state.value, attr.unit, attr.precision)
            rows.append((attr.label, rendered, state.locked))
        if rows:
            grouped.append((cat.label, rows))
    return grouped


def _narrative_entities(project: Project | None, entity_id: str) -> list[Entity]:
    if project is None:
        return []
    return [e for e in project.entities if e.owner_id == entity_id and e.type != "character"]


def _render_narrative_markdown(entities: list[Entity]) -> list[str]:
    lines: list[str] = []
    if not entities:
        return lines
    lines.append("## Structured narrative entities")
    lines.append("")
    for ent in entities:
        title = ent.attributes.get("title")
        title_str = title.value if title is not None else ent.type
        lines.append(f"### {ent.type.title()}: {title_str}")
        lines.append("")
        for key, state in ent.attributes.items():
            if key == "title":
                continue
            value = state.value
            if isinstance(value, list):
                value = ", ".join(str(v) for v in value)
            value_str = str(value).replace("|", "\\|").replace("\n", "<br>")
            label = key.replace("_", " ").title()
            lines.append(f"- **{label}:** {value_str}")
        lines.append("")
    return lines


def _render_narrative_plain(entities: list[Entity]) -> list[str]:
    lines: list[str] = []
    if not entities:
        return lines
    lines.append("")
    lines.append("Structured narrative entities")
    lines.append("-----------------------------")
    for ent in entities:
        title = ent.attributes.get("title")
        title_str = title.value if title is not None else ent.type
        lines.append(f"  [{ent.type}] {title_str}")
        for key, state in ent.attributes.items():
            if key == "title":
                continue
            value = state.value
            if isinstance(value, list):
                value = ", ".join(str(v) for v in value)
            label = key.replace("_", " ").title()
            lines.append(f"    {label}: {value}")
        lines.append("")
    return lines


def export_markdown(entity: Entity, schema: Schema, title: str | None = None,
                    project: Project | None = None) -> str:
    """Human-readable Markdown export grouped by category."""
    name = title or entity.attributes.get("full_name")
    name_str = name.value if hasattr(name, "value") else name
    lines: list[str] = []
    heading = name_str if name_str else "Character"
    lines.append(f"# {heading}")
    lines.append("")
    for cat_label, rows in _group_by_category(entity, schema):
        lines.append(f"## {cat_label}")
        lines.append("")
        lines.append("| Attribute | Value | Locked |")
        lines.append("| --- | --- | --- |")
        for label, value, locked in rows:
            value_str = str(value).replace("|", "\\|").replace("\n", "<br>")
            lines.append(f"| {label} | {value_str} | {'Yes' if locked else ''} |")
        lines.append("")
    # Append structured narrative entities as headings (Phase 3).
    narrative = _narrative_entities(project, entity.id)
    lines.extend(_render_narrative_markdown(narrative))
    return "\n".join(lines)


def export_plain_text(entity: Entity, schema: Schema, title: str | None = None,
                      project: Project | None = None) -> str:
    """Human-readable plain-text export grouped by category."""
    name = title or entity.attributes.get("full_name")
    name_str = name.value if hasattr(name, "value") else name
    lines: list[str] = []
    heading = name_str if name_str else "Character"
    lines.append(heading)
    lines.append("=" * len(heading))
    for cat_label, rows in _group_by_category(entity, schema):
        lines.append("")
        lines.append(cat_label)
        lines.append("-" * len(cat_label))
        for label, value, locked in rows:
            suffix = " [locked]" if locked else ""
            lines.append(f"  {label}: {value}{suffix}")
    narrative = _narrative_entities(project, entity.id)
    lines.extend(_render_narrative_plain(narrative))
    return "\n".join(lines) + "\n"
