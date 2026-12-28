#!/usr/bin/env bash
set -euo pipefail

ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || {
  echo "Run this command from inside a WritersIDE Git checkout." >&2
  exit 2
}
cd "$ROOT"

if ! git remote get-url origin >/dev/null 2>&1; then
  echo "Git remote 'origin' is not configured." >&2
  exit 2
fi

echo "Fetching the latest pushed origin/master revision..."
git fetch --no-tags origin master:refs/remotes/origin/master
REVISION=$(git rev-parse --verify 'refs/remotes/origin/master^{commit}')

# Build from the fetched commit's own packaging scripts in a detached worktree.
# The active branch, index and worktree are never reset, stashed or rewritten.
WORKTREE=$(mktemp -d "${TMPDIR:-/tmp}/wide-uat-worktree.XXXXXX")
rmdir "$WORKTREE"
cleanup() {
  git -C "$ROOT" worktree remove --force "$WORKTREE" >/dev/null 2>&1 || true
  if [[ -d "$WORKTREE" ]]; then rmdir "$WORKTREE" 2>/dev/null || true; fi
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
git worktree add --detach "$WORKTREE" "$REVISION"
echo "Packaging exact pushed revision $REVISION"
PACKAGE_ARGS=(--commit "$REVISION" --output-root "$ROOT/test-builds")
if [[ "${WIDE_UAT_ALLOW_CRITICAL_FAILURE:-0}" == "1" ]]; then
  PACKAGE_ARGS+=(--allow-critical-failure)
fi
for evidence in \
  "WIDE_UAT_REGRESSION_SUMMARY:--regression-summary" \
  "WIDE_UAT_REGRESSION_LOG:--regression-log" \
  "WIDE_UAT_CHECKLIST:--uat-checklist"; do
  variable=${evidence%%:*}
  option=${evidence#*:}
  path=${!variable:-}
  if [[ -n "$path" ]]; then
    if [[ -L "$path" || ! -f "$path" ]]; then
      echo "$variable must name a regular, non-symlink evidence file: $path" >&2
      exit 2
    fi
    if [[ "$path" != /* ]]; then path="$ROOT/$path"; fi
    PACKAGE_ARGS+=("$option" "$path")
  fi
done
(cd "$WORKTREE" && ./tools/package_uat.sh "${PACKAGE_ARGS[@]}")
