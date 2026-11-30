#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
COMMIT=HEAD
SEED=""
OUTPUT_ROOT="$ROOT/test-builds"
NUMBER=""

usage() {
  cat <<'EOF'
Usage: tools/package_uat.sh [--number N] [--commit REF] [--seed BUNDLE] [--output-root DIR]

Build a numbered, isolated Linux Alpha UAT bundle from a committed Git revision.
By default, sample projects are copied from the newest existing Alpha bundle,
and only the newest two older numbered bundles are retained after verification.
EOF
}

while (($#)); do
  case "$1" in
    --number) NUMBER=${2:?missing number}; shift 2 ;;
    --commit) COMMIT=${2:?missing commit}; shift 2 ;;
    --seed) SEED=${2:?missing seed bundle}; shift 2 ;;
    --output-root) OUTPUT_ROOT=${2:?missing output directory}; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

cd "$ROOT"
RESOLVED_COMMIT=$(git rev-parse --verify "$COMMIT^{commit}")
SHORT_COMMIT=${RESOLVED_COMMIT:0:7}
if [[ -z "$NUMBER" ]]; then
  LAST=$(find "$OUTPUT_ROOT" -maxdepth 1 -type d -name 'alpha-uat-[0-9]*-*' -printf '%f\n' 2>/dev/null \
    | sed -nE 's/^alpha-uat-([0-9]+)-.*/\1/p' | sort -n | tail -1)
  NUMBER=$(( ${LAST:-0} + 1 ))
fi
if [[ ! "$NUMBER" =~ ^[0-9]+$ ]]; then
  echo "UAT number must be an integer" >&2; exit 2
fi

if [[ -z "$SEED" ]]; then
  SEED=$(find "$OUTPUT_ROOT" -maxdepth 1 -type d -name 'alpha-uat-[0-9]*-*' -print 2>/dev/null \
    | sort -V | tail -1)
fi
if [[ -z "$SEED" || ! -d "$SEED/data/projects" ]]; then
  echo "A seed UAT bundle with synthetic sample projects is required (--seed)." >&2
  exit 1
fi

mkdir -p "$OUTPUT_ROOT"
BUNDLE="$OUTPUT_ROOT/alpha-uat-${NUMBER}-${SHORT_COMMIT}"
if [[ -e "$BUNDLE" ]]; then
  echo "Refusing to overwrite existing UAT bundle: $BUNDLE" >&2; exit 1
fi
WORK=$(mktemp -d "${TMPDIR:-/tmp}/wide-uat-${NUMBER}.XXXXXX")
cleanup() { rm -rf -- "$WORK"; }
trap cleanup EXIT
mkdir -p "$WORK/source" "$BUNDLE"
git archive "$RESOLVED_COMMIT" | tar -x -C "$WORK/source"

echo "Building WritersIDE from $RESOLVED_COMMIT (offline release workspace build)..."
(cd "$WORK/source" && CARGO_TARGET_DIR="$ROOT/target" cargo build --offline --workspace --release)

mkdir -p "$BUNDLE/bin" "$BUNDLE/data/projects" "$BUNDLE/preferences/config" "$BUNDLE/preferences/data"
install -m 0755 "$ROOT/target/release/writers-ide-terminal" "$BUNDLE/bin/writers-ide-terminal"
install -m 0755 "$ROOT/target/release/writers-ide" "$BUNDLE/bin/writers-ide"
while IFS= read -r -d '' PROJECT; do
  cp -a -- "$PROJECT" "$BUNDLE/data/projects/"
done < <(find "$SEED/data/projects" -mindepth 1 -maxdepth 1 -type d -print0 | sort -z)

# Seed the isolated recent-project list so the first-run chooser's ordinary
# Resume action opens a disposable sample. Do not pass a project on argv:
# the startup chooser must not try to reopen an already-open project.
DEFAULT_PROJECT="$BUNDLE/data/projects/The Glassmaker's Compass"
if [[ ! -f "$DEFAULT_PROJECT/project.toml" ]]; then
  DEFAULT_PROJECT=$(find "$BUNDLE/data/projects" -mindepth 1 -maxdepth 1 -type f \
    -name project.toml -printf '%h\n' | sort -V | head -1)
fi
if [[ -z "$DEFAULT_PROJECT" || ! -f "$DEFAULT_PROJECT/project.toml" ]]; then
  echo "No sample project is available to seed the UAT startup chooser" >&2
  exit 1
fi
python3 - "$BUNDLE/preferences/config/writers-ide/recent-projects.json" "$DEFAULT_PROJECT" <<'PY'
import json, pathlib, sys
destination = pathlib.Path(sys.argv[1])
destination.parent.mkdir(parents=True, exist_ok=True)
destination.write_text(
    json.dumps({"version": 1, "paths": [str(pathlib.Path(sys.argv[2]).resolve())]}, indent=2) + "\n",
    encoding="utf-8",
)
PY

cat > "$BUNDLE/run.sh" <<'EOF'
#!/bin/sh
set -eu
BUNDLE_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
export XDG_CONFIG_HOME="$BUNDLE_DIR/preferences/config"
export XDG_DATA_HOME="$BUNDLE_DIR/preferences/data"
export HOME="$BUNDLE_DIR/data/projects"
cd "$BUNDLE_DIR/data/projects"
exec "$BUNDLE_DIR/bin/writers-ide-terminal"
EOF
chmod 0755 "$BUNDLE/run.sh"

cat > "$BUNDLE/UAT-CHECKLIST.md" <<EOF
# Alpha UAT $NUMBER checklist

Build source: $RESOLVED_COMMIT (Linux x86_64). This bundle has isolated
HOME, preferences and writable copies of the synthetic sample projects.

- [ ] Launch with ./run.sh; choose Resume Last Project and verify the sample project.
- [ ] Create or import a temporary project; write, autosave, explicitly save,
      close and reopen it.
- [ ] Open the outline and manuscript in independent panes; test pane focus,
      manuscript navigation, editing and clipboard operations.
- [ ] Reorganise manuscript items and confirm the saved outline after reopening.
- [ ] Compile a publication and inspect the generated output.
- [ ] Confirm that original source projects and private fixtures were not used.
EOF

cat > "$BUNDLE/BUILD-MANIFEST.md" <<EOF
# Alpha UAT $NUMBER — build manifest

- Repository: rdearman/WritersIDE
- Frozen source commit: $RESOLVED_COMMIT
- Platform: Linux x86_64
- Build command: cargo build --offline --workspace --release from a clean Git archive
- Executables: bin/writers-ide-terminal, bin/writers-ide
- Isolated HOME and preferences: data/projects, preferences/
- Sample projects copied from: $SEED (disposable synthetic samples only)
- Private manuscript fixtures and regression publications: not included
- Launcher: ./run.sh (then choose Resume Last Project)
- Human acceptance: pending
EOF

python3 - "$BUNDLE/data/projects" <<'PY'
import pathlib, sqlite3, sys
root = pathlib.Path(sys.argv[1])
projects = sorted(p for p in root.iterdir() if (p / "story.db").is_file())
if not projects:
    raise SystemExit("No sample projects were copied into the UAT bundle")
for project in projects:
    with sqlite3.connect(f"file:{project / 'story.db'}?mode=ro", uri=True) as db:
        result = db.execute("PRAGMA integrity_check").fetchone()[0]
    if result != "ok":
        raise SystemExit(f"SQLite integrity check failed for {project.name}: {result}")
print(f"Verified {len(projects)} copied sample project databases")
PY

(
  cd "$BUNDLE"
  # The application writes to its disposable sample projects and isolated
  # preferences during normal UAT. Checksum only immutable package files so
  # launch, editing, and saving do not make the distribution manifest stale.
  find . -type f ! -path './data/*' ! -path './preferences/*' ! -name SHA256SUMS -print0 \
    | sort -z | xargs -0 sha256sum > SHA256SUMS
  sha256sum --check --quiet SHA256SUMS
)
echo "Packaged and checksum-verified: $BUNDLE"

# Retain the new bundle and at most two older numbered Alpha bundles.
if [[ "$OUTPUT_ROOT" == "$ROOT/test-builds" ]]; then
  mapfile -t OLD_BUNDLES < <(find "$OUTPUT_ROOT" -maxdepth 1 -type d -name 'alpha-uat-[0-9]*-*' -print \
    | sort -V | grep -v -F -- "$BUNDLE" | head -n -2 || true)
  for OLD in "${OLD_BUNDLES[@]}"; do
    rm -rf -- "$OLD"
  done
fi
echo "Launch: $BUNDLE/run.sh"
