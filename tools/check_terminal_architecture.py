#!/usr/bin/env python3
"""Ratchet checks for terminal composition-root growth and hidden coupling."""

from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "apps/terminal/src"
MAX_MAIN_LINES = 16_502  # recorded pre-decomposition root baseline
MAX_MODULE_LINES = 6_000
MAX_TEST_MODULE_LINES = 8_000
LEGACY_WILDCARD_IMPORTS = {
    "editor_ops/clipboard.rs",
    "editor_ops/formatting.rs",
    "editor_ops/history.rs",
    "editor_ops/navigation.rs",
    "editor_ops/objects.rs",
    "editor_ops/text.rs",
}


def main() -> int:
    errors: list[str] = []
    rust_files = sorted(SOURCE.rglob("*.rs"))
    main_path = SOURCE / "main.rs"
    main_lines = len(main_path.read_text(encoding="utf-8").splitlines())
    if main_lines > MAX_MAIN_LINES:
        errors.append(
            f"main.rs has {main_lines} lines (ratchet: {MAX_MAIN_LINES}); "
            "extract a cohesive responsibility or document an approved baseline change"
        )

    for path in rust_files:
        relative = path.relative_to(SOURCE).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        module_limit = (
            MAX_TEST_MODULE_LINES if relative.startswith("tests/") else MAX_MODULE_LINES
        )
        if path != main_path and len(lines) > module_limit:
            errors.append(
                f"{relative} has {len(lines)} lines (module limit: {module_limit})"
            )
        source = "\n".join(lines)
        if re.search(r"\binclude\s*!\s*\(", source):
            errors.append(f"{relative} uses include!; source size must be real, not hidden")
        if re.search(r"^\s*use\s+crate::\*\s*;", source, re.MULTILINE):
            if relative not in LEGACY_WILDCARD_IMPORTS:
                errors.append(
                    f"{relative} adds unrestricted crate imports; use explicit, narrow imports"
                )

    if errors:
        print("Terminal architecture guard failed:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1
    print(
        "Terminal architecture guard passed: "
        f"main.rs={main_lines}/{MAX_MAIN_LINES} lines, "
        f"checked {len(rust_files)} Rust files; no hidden include! or new wildcard imports"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
