"""Minimal read-only WIDE API v1 example; stdout is reserved for one JSON response."""

import json
import sys


def main() -> int:
    try:
        request = json.loads(sys.stdin.readline())
        if request.get("api_version") != 1:
            raise ValueError("WIDE API v1 is required")
        context = request.get("context", {})
        values = context.get("values", {})
        selected = values.get("selected_text")
        if not isinstance(selected, str) or not selected:
            raise ValueError("WIDE did not provide a selected passage")
        command_id = request.get("command_id")
        if command_id == "count-selection":
            count = len(selected.split())
            message = f"Selected passage: {count} words"
            proposals = []
        elif command_id == "uppercase-selection":
            start = values.get("selection_start_byte")
            end = values.get("selection_end_byte")
            project_id = context.get("project_id")
            project_revision = context.get("project_revision")
            buffer_id = context.get("buffer_id")
            document_revision = context.get("document_revision")
            if not all(isinstance(value, str) and value for value in (
                project_id, project_revision, buffer_id, document_revision
            )):
                raise ValueError("WIDE did not provide a stable selected-buffer identity")
            if not isinstance(start, int) or not isinstance(end, int) or start >= end:
                raise ValueError("WIDE did not provide a valid selected byte range")
            if end - start != len(selected.encode("utf-8")):
                raise ValueError("selected text and captured byte range do not agree")
            message = "Prepared an uppercase replacement for WIDE review"
            proposals = [{
                "type": "replace_text",
                "project_id": project_id,
                "expected_project_revision": project_revision,
                "buffer_id": buffer_id,
                "expected_revision": document_revision,
                "start_byte": start,
                "end_byte": end,
                "text": selected.upper(),
            }]
        else:
            raise ValueError("unsupported example command")
        response = {
            "api_version": 1,
            "status": "ok",
            "message": message,
            "proposals": proposals,
        }
    except Exception as error:
        print(f"selection-word-count: {error}", file=sys.stderr)
        response = {"api_version": 1, "status": "error", "message": str(error), "proposals": []}
    print(json.dumps(response, ensure_ascii=False, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
