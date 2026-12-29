"""Minimal read-only WIDE API v1 example; stdout is reserved for one JSON response."""

import json
import sys


def main() -> int:
    try:
        request = json.loads(sys.stdin.readline())
        if request.get("api_version") != 1:
            raise ValueError("WIDE API v1 is required")
        selected = request.get("context", {}).get("values", {}).get("selected_text")
        if not isinstance(selected, str) or not selected:
            raise ValueError("WIDE did not provide a selected passage")
        count = len(selected.split())
        message = f"Selected passage: {count} words"
        response = {"api_version": 1, "status": "ok", "message": message, "proposals": []}
    except Exception as error:
        print(f"selection-word-count: {error}", file=sys.stderr)
        response = {"api_version": 1, "status": "error", "message": str(error), "proposals": []}
    print(json.dumps(response, ensure_ascii=False, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
