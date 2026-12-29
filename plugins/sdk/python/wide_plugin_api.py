"""Small standard-library client for the WIDE external plugin protocol v1.

This helper implements one JSON request and one JSON response per process.
It does not expose database or filesystem handles. Plugins must still declare
and receive WIDE capabilities in their manifest before context is supplied.
"""

from __future__ import annotations

import json
import sys
import traceback
from collections.abc import Callable, Mapping, Sequence
from typing import Any, TextIO

API_VERSION = 1
MAX_REQUEST_BYTES = 256 * 1024


class ProtocolError(ValueError):
    """The host request is malformed or uses an unsupported API version."""


def parse_request(line: str | bytes) -> dict[str, Any]:
    """Decode one host request, rejecting invalid or oversized input."""
    try:
        encoded = line.encode("utf-8") if isinstance(line, str) else line
    except UnicodeEncodeError as error:
        raise ProtocolError("request string is not valid UTF-8") from error
    if len(encoded) > MAX_REQUEST_BYTES:
        raise ProtocolError("request exceeds the 256 KiB protocol limit")
    try:
        request = json.loads(encoded)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ProtocolError(f"request is not valid UTF-8 JSON: {error}") from error
    if not isinstance(request, dict):
        raise ProtocolError("request must be a JSON object")
    if request.get("api_version") != API_VERSION:
        raise ProtocolError("request API version is unsupported")
    for field in ("invocation_id", "command_id", "parameters", "context"):
        if field not in request:
            raise ProtocolError(f"request is missing {field!r}")
    if not isinstance(request["parameters"], dict) or not isinstance(request["context"], dict):
        raise ProtocolError("parameters and context must be JSON objects")
    return request


def response(
    *, status: str = "ok", message: str | None = None, proposals: list[Mapping[str, Any]] | None = None
) -> dict[str, Any]:
    """Build a versioned response object for WIDE."""
    if status not in {"ok", "cancelled", "error"}:
        raise ValueError("status must be 'ok', 'cancelled', or 'error'")
    proposal_list = [dict(proposal) for proposal in (proposals or [])]
    if message is not None and not isinstance(message, str):
        raise ValueError("message must be a string")
    if status != "ok" and proposal_list:
        raise ValueError("cancelled/error responses cannot contain proposals")
    result: dict[str, Any] = {
        "api_version": API_VERSION,
        "status": status,
        "proposals": proposal_list,
    }
    if message is not None:
        result["message"] = message
    return result


def project_plotlines(request: Mapping[str, Any]) -> list[dict[str, Any]]:
    """Return the explicitly granted, bounded current-project plotline list.

    Each row contains WIDE's stable plotline ID, display name and the number
    of associated Scenes. The helper does not request access; the manifest
    must declare ``plotline.read/current_project`` and WIDE must grant it.
    """
    context = request.get("context")
    values = context.get("values") if isinstance(context, Mapping) else None
    payload = values.get("plotlines") if isinstance(values, Mapping) else None
    if not isinstance(payload, Mapping) or payload.get("schema_version") != 1:
        raise ProtocolError("request has no supported plotline context")
    rows = payload.get("plotlines")
    if not isinstance(rows, list):
        raise ProtocolError("plotline context has no plotline list")
    result: list[dict[str, Any]] = []
    for index, row in enumerate(rows):
        if not isinstance(row, Mapping):
            raise ProtocolError(f"plotline row {index + 1} must be an object")
        identity = row.get("id")
        name = row.get("name")
        scene_count = row.get("scene_count")
        if (
            not isinstance(identity, str)
            or not identity
            or not isinstance(name, str)
            or type(scene_count) is not int
            or scene_count < 0
        ):
            raise ProtocolError(f"plotline row {index + 1} has invalid fields")
        result.append({"id": identity, "name": name, "scene_count": scene_count})
    return result


def _context_value(request: Mapping[str, Any], name: str) -> Any:
    context = request.get("context")
    values = context.get("values") if isinstance(context, Mapping) else None
    if not isinstance(values, Mapping) or name not in values:
        raise ProtocolError(f"request has no authorised {name} context")
    return values[name]


def project_characters(request: Mapping[str, Any]) -> list[dict[str, Any]]:
    """Return the explicitly granted current-project Character records.

    WIDE supplies stable IDs and dossier fields only after the manifest's
    ``character.read/current_project`` grant. This helper neither requests
    access nor exposes manuscript buffers.
    """
    rows = _context_value(request, "characters")
    if not isinstance(rows, list):
        raise ProtocolError("Character context must be a list")
    result: list[dict[str, Any]] = []
    for index, row in enumerate(rows):
        if not isinstance(row, Mapping):
            raise ProtocolError(f"Character row {index + 1} must be an object")
        identity = row.get("id")
        name = row.get("full_name")
        if not isinstance(identity, str) or not identity or not isinstance(name, str) or not name:
            raise ProtocolError(f"Character row {index + 1} has invalid identity or name")
        result.append(dict(row))
    return result


def project_relationships(request: Mapping[str, Any]) -> list[dict[str, Any]]:
    """Return sparse directed relationships covered by the separate grant."""
    rows = _context_value(request, "relationships")
    if not isinstance(rows, list):
        raise ProtocolError("relationship context must be a list")
    result: list[dict[str, Any]] = []
    for index, row in enumerate(rows):
        if not isinstance(row, Mapping):
            raise ProtocolError(f"relationship row {index + 1} must be an object")
        source = row.get("source_character_id")
        target = row.get("target_character_id")
        trust = row.get("trust")
        if (
            not isinstance(source, str) or not source
            or not isinstance(target, str) or not target or source == target
            or (trust is not None and (type(trust) is not int or not -100 <= trust <= 100))
        ):
            raise ProtocolError(f"relationship row {index + 1} has invalid direction or trust")
        result.append(dict(row))
    return result


def active_scene(request: Mapping[str, Any]) -> dict[str, Any]:
    """Return the bounded, explicitly granted active Scene planning record."""
    value = _context_value(request, "scene")
    if not isinstance(value, Mapping) or not isinstance(value.get("scene"), Mapping):
        raise ProtocolError("active Scene context must contain a Scene record")
    identity = value["scene"].get("id")
    if not isinstance(identity, str) or not identity:
        raise ProtocolError("active Scene context has no stable Scene identity")
    return dict(value)


def project_outline(request: Mapping[str, Any]) -> list[dict[str, Any]]:
    """Return the versioned flat outline projection, without manuscript prose."""
    value = _context_value(request, "outline")
    if not isinstance(value, Mapping) or value.get("schema_version") != 1:
        raise ProtocolError("request has no supported outline context")
    rows = value.get("items")
    if not isinstance(rows, list):
        raise ProtocolError("outline context has no item list")
    result: list[dict[str, Any]] = []
    for index, row in enumerate(rows):
        parent = row.get("parent") if isinstance(row, Mapping) else None
        if (
            not isinstance(row, Mapping)
            or not isinstance(row.get("id"), str) or not row["id"]
            or row.get("type") not in {"structural", "scene"}
            or not isinstance(row.get("title"), str) or not row["title"]
            or ("synopsis" in row and row["synopsis"] is not None and not isinstance(row["synopsis"], str))
            or not isinstance(parent, Mapping)
            or parent.get("type") not in {"book", "structural", "scene"}
            or not isinstance(parent.get("id"), str) or not parent["id"]
            or type(row.get("position")) is not int or row["position"] < 0
            or ("planned_words" in row and row["planned_words"] is not None
                and (type(row["planned_words"]) is not int or row["planned_words"] < 0))
            or (row.get("type") == "structural" and row.get("kind") not in {"section", "chapter"})
            or (row.get("type") == "scene" and "actual_words" in row
                and (type(row["actual_words"]) is not int or row["actual_words"] < 0))
        ):
            raise ProtocolError(f"outline item {index + 1} has invalid identity, title, planning values, parent, or position")
        result.append(dict(row))
    return result


def selected_custom_metadata(request: Mapping[str, Any]) -> list[list[Any]]:
    """Return typed field-definition/value pairs for the selected entity."""
    rows = _context_value(request, "custom_metadata")
    if not isinstance(rows, list):
        raise ProtocolError("custom metadata context must be a list")
    result: list[list[Any]] = []
    for index, pair in enumerate(rows):
        if not isinstance(pair, (list, tuple)) or len(pair) != 2:
            raise ProtocolError(f"custom metadata pair {index + 1} must contain definition and value")
        definition, value = pair
        if not isinstance(definition, Mapping) or not isinstance(value, Mapping):
            raise ProtocolError(f"custom metadata pair {index + 1} has invalid typed values")
        if not isinstance(definition.get("id"), str) or not definition["id"]:
            raise ProtocolError(f"custom metadata pair {index + 1} has no field identity")
        result.append([dict(definition), dict(value)])
    return result


def _required_text(value: Any, field: str, *, maximum: int = 4096) -> str:
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"{field} must be non-empty text")
    if "\x00" in value or len(value.encode("utf-8")) > maximum:
        raise ValueError(f"{field} contains NUL or exceeds {maximum} UTF-8 bytes")
    return value


def insert_text(
    *, project_id: str, expected_project_revision: str, buffer_id: str,
    expected_revision: str, byte_offset: int, text: str
) -> dict[str, Any]:
    """Build a revision-bound insertion proposal for WIDE to preview."""
    if type(byte_offset) is not int or byte_offset < 0:
        raise ValueError("byte_offset must be a non-negative integer")
    return {
        "type": "insert_text",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(expected_project_revision, "expected_project_revision"),
        "buffer_id": _required_text(buffer_id, "buffer_id"),
        "expected_revision": _required_text(expected_revision, "expected_revision"),
        "byte_offset": byte_offset,
        "text": _required_text(text, "text", maximum=256 * 1024),
    }


def replace_text(
    *, project_id: str, expected_project_revision: str, buffer_id: str,
    expected_revision: str, start_byte: int, end_byte: int, text: str
) -> dict[str, Any]:
    """Build an exact-selection replacement proposal bound to captured revisions."""
    if type(start_byte) is not int or type(end_byte) is not int or not 0 <= start_byte < end_byte:
        raise ValueError("replacement byte range must be non-empty and non-negative")
    return {
        "type": "replace_text",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(expected_project_revision, "expected_project_revision"),
        "buffer_id": _required_text(buffer_id, "buffer_id"),
        "expected_revision": _required_text(expected_revision, "expected_revision"),
        "start_byte": start_byte,
        "end_byte": end_byte,
        "text": _required_text(text, "text", maximum=256 * 1024),
    }


def create_character(
    *, project_id: str, expected_project_revision: str, name: str,
    fields: Mapping[str, Any] | None = None
) -> dict[str, Any]:
    """Build one validated-dossier Character creation proposal."""
    if fields is not None and (not isinstance(fields, Mapping) or any(not isinstance(key, str) for key in fields)):
        raise ValueError("Character fields must be a mapping with text keys")
    return {
        "type": "create_character",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(expected_project_revision, "expected_project_revision"),
        "name": _required_text(name, "name", maximum=256),
        "fields": dict(fields or {}),
    }


def update_character(
    *, project_id: str, expected_project_revision: str, character_id: str,
    fields: Mapping[str, Any]
) -> dict[str, Any]:
    """Build a revision-bound proposal to update one existing Character.

    WIDE resolves the stable Character ID, validates the approved dossier
    fields, previews the changes and applies them through its application
    services. This helper does not grant access or bypass author consent.
    """
    if not isinstance(fields, Mapping) or not fields or any(not isinstance(key, str) for key in fields):
        raise ValueError("Character fields must be a non-empty mapping with text keys")
    return {
        "type": "update_character",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(expected_project_revision, "expected_project_revision"),
        "character_id": _required_text(character_id, "character_id", maximum=64),
        "fields": dict(fields),
    }


def set_custom_metadata(
    *, project_id: str, expected_project_revision: str, owner_kind: str,
    owner_id: str, field_id: str, value: Any | None
) -> dict[str, Any]:
    """Build a proposal to set or clear one applicable custom metadata value.

    ``value`` uses WIDE's JSON representation of ``story_core::FieldValue``;
    use ``None`` only to clear an optional field. WIDE validates the definition,
    value type, applicability, captured entity and revision before previewing.
    """
    if owner_kind not in {"book", "section", "chapter", "scene", "character"}:
        raise ValueError("owner_kind must identify a supported WIDE entity")
    if value is not None:
        try:
            encoded = json.dumps(value, ensure_ascii=False, allow_nan=False).encode("utf-8")
        except (TypeError, ValueError, UnicodeEncodeError) as error:
            raise ValueError("metadata value must be finite JSON data") from error
        if len(encoded) > 16 * 1024:
            raise ValueError("metadata value exceeds 16 KiB")
    return {
        "type": "set_custom_metadata",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(expected_project_revision, "expected_project_revision"),
        "owner_kind": owner_kind,
        "owner_id": _required_text(owner_id, "owner_id", maximum=64),
        "field_id": _required_text(field_id, "field_id", maximum=64),
        "value": value,
    }


def create_character_batch(
    *, project_id: str, expected_project_revision: str,
    characters: Sequence[Mapping[str, Any]]
) -> list[dict[str, Any]]:
    """Build one atomic WIDE proposal group containing up to 100 Characters."""
    if isinstance(characters, (str, bytes)) or not isinstance(characters, Sequence):
        raise ValueError("characters must be a sequence of Character mappings")
    if not 1 <= len(characters) <= 100:
        raise ValueError("a Character batch must contain between 1 and 100 records")
    proposals = []
    for index, character in enumerate(characters):
        if not isinstance(character, Mapping):
            raise ValueError(f"Character {index + 1} must be a mapping")
        proposals.append(
            create_character(
                project_id=project_id,
                expected_project_revision=expected_project_revision,
                name=character.get("name"),
                fields=character.get("fields"),
            )
        )
    return proposals


def set_character_relationship(
    *, project_id: str, expected_project_revision: str,
    source_character_id: str, target_character_id: str,
    public_relationship: str = "", private_attitude: str = "",
    hidden_agenda: str = "", leverage: str = "", trust: int | None = None,
    notes: str = ""
) -> dict[str, Any]:
    """Build one directed relationship proposal for WIDE's review."""
    if source_character_id == target_character_id:
        raise ValueError("a Character cannot have a relationship with itself")
    fields = {
        "public_relationship": public_relationship,
        "private_attitude": private_attitude,
        "hidden_agenda": hidden_agenda,
        "leverage": leverage,
        "notes": notes,
    }
    if any(not isinstance(value, str) or len(value.encode("utf-8")) > 64 * 1024 or "\x00" in value for value in fields.values()):
        raise ValueError("relationship fields must be text of at most 64 KiB without NUL")
    if trust is not None and (isinstance(trust, bool) or not isinstance(trust, int) or not -100 <= trust <= 100):
        raise ValueError("trust must be an integer from -100 to 100")
    return {
        "type": "set_character_relationship",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(expected_project_revision, "expected_project_revision"),
        "source_character_id": _required_text(source_character_id, "source_character_id"),
        "target_character_id": _required_text(target_character_id, "target_character_id"),
        **fields,
        "trust": trust,
    }


def set_character_relationship_batch(
    *, project_id: str, expected_project_revision: str,
    relationships: Sequence[Mapping[str, Any]]
) -> list[dict[str, Any]]:
    """Build one atomic WIDE proposal group of up to 100 directed edges."""
    if isinstance(relationships, (str, bytes)) or not isinstance(relationships, Sequence):
        raise ValueError("relationships must be a sequence of relationship mappings")
    if not 1 <= len(relationships) <= 100:
        raise ValueError("a relationship batch must contain between 1 and 100 records")
    proposals = []
    for index, relationship in enumerate(relationships):
        if not isinstance(relationship, Mapping):
            raise ValueError(f"relationship {index + 1} must be a mapping")
        proposals.append(
            set_character_relationship(
                project_id=project_id,
                expected_project_revision=expected_project_revision,
                source_character_id=relationship.get("source_character_id"),
                target_character_id=relationship.get("target_character_id"),
                public_relationship=relationship.get("public_relationship", ""),
                private_attitude=relationship.get("private_attitude", ""),
                hidden_agenda=relationship.get("hidden_agenda", ""),
                leverage=relationship.get("leverage", ""),
                trust=relationship.get("trust"),
                notes=relationship.get("notes", ""),
            )
        )
    return proposals


def associate_characters_with_scene(
    *, project_id: str, expected_project_revision: str, scene_id: str,
    character_ids: Sequence[str]
) -> dict[str, Any]:
    """Build one WIDE-reviewed association batch for the captured Scene."""
    if isinstance(character_ids, (str, bytes)) or not isinstance(character_ids, Sequence):
        raise ValueError("character_ids must be a sequence of Character IDs")
    if not 1 <= len(character_ids) <= 100:
        raise ValueError("an association batch must contain between 1 and 100 Character IDs")
    ids = [_required_text(value, "character_id", maximum=64) for value in character_ids]
    if len(set(ids)) != len(ids):
        raise ValueError("Character IDs in an association batch must be unique")
    return {
        "type": "associate_characters",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(expected_project_revision, "expected_project_revision"),
        "scene_id": _required_text(scene_id, "scene_id", maximum=64),
        "character_ids": ids,
    }


def create_outline_item(
    *, project_id: str, expected_project_revision: str, parent_id: str,
    kind: str, title: str, synopsis: str | None = None
) -> dict[str, Any]:
    """Build a Section/Chapter proposal for WIDE's selected-parent transaction."""
    if kind not in {"section", "chapter"}:
        raise ValueError("kind must be 'section' or 'chapter'")
    if synopsis is not None and (not isinstance(synopsis, str) or len(synopsis.encode("utf-8")) > 64 * 1024 or "\x00" in synopsis):
        raise ValueError("synopsis must be text of at most 64 KiB without NUL")
    return {
        "type": "create_outline_item",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(expected_project_revision, "expected_project_revision"),
        "parent_id": _required_text(parent_id, "parent_id"),
        "kind": kind,
        "title": _required_text(title, "title", maximum=256),
        "synopsis": synopsis,
    }


def create_outline_batch(
    *, project_id: str, expected_project_revision: str, parent_id: str,
    kind: str, items: Sequence[Mapping[str, Any]]
) -> list[dict[str, Any]]:
    """Build a homogeneous atomic Section or Chapter proposal group for WIDE."""
    if isinstance(items, (str, bytes)) or not isinstance(items, Sequence):
        raise ValueError("outline items must be a sequence of item mappings")
    if not 1 <= len(items) <= 100:
        raise ValueError("an outline batch must contain between 1 and 100 items")
    proposals: list[dict[str, Any]] = []
    for index, item in enumerate(items):
        if not isinstance(item, Mapping):
            raise ValueError(f"outline item {index + 1} must be a mapping")
        if set(item) - {"title", "synopsis"}:
            raise ValueError(f"outline item {index + 1} contains unsupported fields")
        proposals.append(
            create_outline_item(
                project_id=project_id,
                expected_project_revision=expected_project_revision,
                parent_id=parent_id,
                kind=kind,
                title=item.get("title"),
                synopsis=item.get("synopsis"),
            )
        )
    return proposals


def create_outline_items(
    *, project_id: str, expected_project_revision: str, parent_id: str,
    items: Sequence[Mapping[str, Any]]
) -> list[dict[str, Any]]:
    """Build one atomic mixed Section/Chapter sibling batch for WIDE.

    WIDE validates each parent/child relationship and applies the entire
    sequence through its structural storage transaction and guarded undo.
    """
    if isinstance(items, (str, bytes)) or not isinstance(items, Sequence):
        raise ValueError("outline items must be a sequence of item mappings")
    if not 1 <= len(items) <= 100:
        raise ValueError("an outline batch must contain between 1 and 100 items")
    proposals: list[dict[str, Any]] = []
    for index, item in enumerate(items):
        if not isinstance(item, Mapping):
            raise ValueError(f"outline item {index + 1} must be a mapping")
        if set(item) - {"kind", "title", "synopsis"}:
            raise ValueError(f"outline item {index + 1} contains unsupported fields")
        proposals.append(
            create_outline_item(
                project_id=project_id,
                expected_project_revision=expected_project_revision,
                parent_id=parent_id,
                kind=item.get("kind"),
                title=item.get("title"),
                synopsis=item.get("synopsis"),
            )
        )
    return proposals


def move_outline_item(
    *, project_id: str, expected_project_revision: str,
    selected_item_id: str, direction: str
) -> dict[str, str]:
    """Build a one-step move for the exact item WIDE captured at invocation.

    WIDE rejects a changed selection or project revision, previews the move,
    and applies the existing Outline movement service with Undo/Redo.
    """
    if direction not in {"earlier", "later"}:
        raise ValueError("direction must be 'earlier' or 'later'")
    kind, separator, identity = selected_item_id.partition(":")
    if not separator or kind not in {"section", "chapter", "scene"}:
        raise ValueError("selected_item_id must identify a Section, Chapter, or Scene")
    try:
        import uuid
        uuid.UUID(identity)
    except (ValueError, AttributeError) as exc:
        raise ValueError("selected_item_id must contain a WIDE UUID") from exc
    return {
        "type": "move_outline_selection",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(
            expected_project_revision, "expected_project_revision"
        ),
        "item_id": selected_item_id,
        "direction": direction,
    }


def duplicate_outline_subtree(
    *, project_id: str, expected_project_revision: str, selected_item_id: str
) -> dict[str, str]:
    """Build a revision-bound duplicate proposal for a selected Section/Chapter.

    WIDE captures and validates the selected identity, presents the duplication
    for confirmation, and calls its managed recursive duplicate service. The
    resulting subtree is one guarded structural Undo/Redo operation.
    """
    kind, separator, identity = selected_item_id.partition(":")
    if not separator or kind not in {"section", "chapter"}:
        raise ValueError("selected_item_id must identify a Section or Chapter")
    try:
        import uuid
        uuid.UUID(identity)
    except (ValueError, AttributeError) as exc:
        raise ValueError("selected_item_id must contain a WIDE UUID") from exc
    return {
        "type": "duplicate_outline_selection",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(
            expected_project_revision, "expected_project_revision"
        ),
        "item_id": selected_item_id,
    }


def convert_outline_subtree(
    *, project_id: str, expected_project_revision: str,
    selected_item_id: str, target_kind: str,
) -> dict[str, str]:
    """Build a revision-bound Section/Chapter subtree conversion proposal.

    WIDE verifies that this is still the exact captured selection, presents the
    target type for confirmation, and performs the atomic conversion through
    its existing application service with guarded structural Undo/Redo.
    """
    kind, separator, identity = selected_item_id.partition(":")
    if not separator or kind not in {"section", "chapter"}:
        raise ValueError("selected_item_id must identify a Section or Chapter")
    if target_kind not in {"section", "chapter"} or target_kind == kind:
        raise ValueError("target_kind must be a different Section or Chapter kind")
    try:
        import uuid
        uuid.UUID(identity)
    except (ValueError, AttributeError) as exc:
        raise ValueError("selected_item_id must contain a WIDE UUID") from exc
    return {
        "type": "convert_outline_selection",
        "project_id": _required_text(project_id, "project_id"),
        "expected_project_revision": _required_text(
            expected_project_revision, "expected_project_revision"
        ),
        "item_id": selected_item_id,
        "target_kind": target_kind,
    }


def ai_generate(*, model: str, instruction: str, source_text: str) -> dict[str, str]:
    """Build a WIDE-brokered local AI proposal.

    This only describes a request. WIDE shows its destination and source to
    the author and sends it to the local provider only after confirmation.
    Plugins do not receive provider credentials or select a network endpoint.
    """
    if not isinstance(model, str) or not model.strip() or len(model.encode("utf-8")) > 128:
        raise ValueError("model must be a non-empty label of at most 128 UTF-8 bytes")
    if not isinstance(instruction, str) or not instruction.strip():
        raise ValueError("instruction must be non-empty text")
    if len(instruction.encode("utf-8")) > 16 * 1024:
        raise ValueError("instruction exceeds the 16 KiB limit")
    if not isinstance(source_text, str) or len(source_text.encode("utf-8")) > 192 * 1024:
        raise ValueError("source_text must be text of at most 192 KiB")
    if any("\x00" in value for value in (model, instruction, source_text)):
        raise ValueError("AI request fields may not contain NUL")
    return {
        "type": "ai_generate",
        "model": model,
        "instruction": instruction,
        "source_text": source_text,
    }


def serve(
    handler: Callable[[dict[str, Any]], Mapping[str, Any] | None],
    *,
    stdin: TextIO | None = None,
    stdout: TextIO | None = None,
    stderr: TextIO | None = None,
) -> int:
    """Read one request, call ``handler``, emit one response and exit status.

    Plugin diagnostics and tracebacks go to stderr only. Protocol JSON is the
    sole stdout line. A protocol or plugin exception becomes a versioned error
    response so WIDE can report the failure without treating it as malformed
    transport.
    """
    stdin = stdin or sys.stdin
    stdout = stdout or sys.stdout
    stderr = stderr or sys.stderr
    try:
        line = stdin.buffer.readline(MAX_REQUEST_BYTES + 1) if hasattr(stdin, "buffer") else stdin.readline()
        request = parse_request(line)
        result = handler(request)
        if result is None:
            result = {}
        if not isinstance(result, Mapping):
            raise ProtocolError("plugin handler must return a response mapping or None")
        status = result.get("status", "ok")
        message = result.get("message")
        proposals = result.get("proposals", [])
        if not isinstance(proposals, list):
            raise ProtocolError("response proposals must be a list")
        output = response(status=status, message=message, proposals=proposals)
        exit_code = 0
    except Exception as error:  # plugin boundary: convert failures to protocol data
        traceback.print_exc(file=stderr)
        output = response(status="error", message=str(error) or error.__class__.__name__)
        exit_code = 0
    try:
        wire = json.dumps(output, ensure_ascii=False, separators=(",", ":"))
    except (TypeError, ValueError) as error:
        traceback.print_exc(file=stderr)
        wire = json.dumps(
            response(status="error", message=f"plugin response could not be encoded: {error}")
        )
    stdout.write(wire + "\n")
    stdout.flush()
    return exit_code
