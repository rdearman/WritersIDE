#!/usr/bin/env bash
# Launcher for the WritersIDE standalone character generator (TUI).
#
# Usage: ./run.sh [-- CLI-ARGS...]
#   With no args: launches the Textual TUI.
#   With CLI args: runs the batch CLI (e.g. ./run.sh generate --depth basic).
#
# All dependencies live in the local .venv inside this directory; nothing is
# installed globally.

set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
VENV="$HERE/.venv"

if [ ! -x "$VENV/bin/python" ]; then
    echo "error: virtual environment not found at $VENV" >&2
    echo "       run: python3 -m venv .venv && .venv/bin/pip install -e '.[dev]'" >&2
    exit 1
fi

export CHARACTER_GENERATOR_HOME="${CHARACTER_GENERATOR_HOME:-$HERE}"

if [ "$#" -eq 0 ]; then
    exec "$VENV/bin/python" -m character_generator.cli
else
    exec "$VENV/bin/python" -m character_generator.cli "$@"
fi
