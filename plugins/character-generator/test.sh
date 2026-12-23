#!/usr/bin/env bash
# Regression test launcher for the character generator.
#
# Usage: ./test.sh            # run the full suite
#        ./test.sh tests/test_units.py   # run a subset
#
# Uses the isolated .venv; serial execution by default.

set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
VENV="$HERE/.venv"

if [ ! -x "$VENV/bin/pytest" ]; then
    echo "error: pytest not found in $VENV" >&2
    echo "       run: python3 -m venv .venv && .venv/bin/pip install -e '.[dev]'" >&2
    exit 1
fi

export CHARACTER_GENERATOR_HOME="${CHARACTER_GENERATOR_HOME:-$HERE}"

cd "$HERE"
exec "$VENV/bin/pytest" "$@"
