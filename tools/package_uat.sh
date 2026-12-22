#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
COMMIT=HEAD
OUTPUT_ROOT="$ROOT/test-builds"
NUMBER=""
DIAGNOSTIC=0
REGRESSION_SUMMARY=""
REGRESSION_LOG=""
UAT_CHECKLIST=""
PACKAGE_TIMESTAMP=$(date -u +'%Y-%m-%dT%H:%M:%SZ')
CRITICAL_PTY_COUNT=""
CRITICAL_VERIFICATION_TEXT="critical subset not run; exact T4 evidence supplied"
CRITICAL_GATE_LOG=""
ALLOW_CRITICAL_FAILURE=0
CRITICAL_GATE_STATUS="not_run"
CRITICAL_GATE_EXIT=""
STATE_HELPER="$ROOT/tools/uat_package_state.py"

usage() {
  cat <<'EOF'
Usage: tools/package_uat.sh [--number N] [--commit REF] [--output-root DIR] [--diagnostic] [--regression-summary FILE] [--regression-log FILE] [--uat-checklist FILE] [--allow-critical-failure]

Build a numbered, isolated Linux Alpha UAT bundle from a committed Git revision.
Synthetic sample projects are freshly generated from the committed inputs in
tools/uat-fixtures. Retention runs only after package verification and keeps the
three newest successful managed bundles.
--diagnostic is a compatibility flag; all bundles run the navigation and
diagnostic regression journeys.
--regression-summary adds a concise, revision-matched T4 result record to the
immutable package. Without it, the manifest accurately reports T4 as not run.
--regression-log and --uat-checklist add exact run output and focused author
retests to the immutable package; files must be regular non-symlink files.
--allow-critical-failure is an explicit exploratory-UAT override: if the
critical PTY gate runs and fails, packaging may continue, but the complete
failure output and failed status are included in the immutable bundle. This
does not mark the package regression-verified and cannot be used for release
qualification.
EOF
}

while (($#)); do
  case "$1" in
    --number) NUMBER=${2:?missing number}; shift 2 ;;
    --commit) COMMIT=${2:?missing commit}; shift 2 ;;
    --output-root) OUTPUT_ROOT=${2:?missing output directory}; shift 2 ;;
    --diagnostic) DIAGNOSTIC=1; shift ;;
    --regression-summary) REGRESSION_SUMMARY=${2:?missing T4 summary file}; shift 2 ;;
    --regression-log) REGRESSION_LOG=${2:?missing full T4 log}; shift 2 ;;
    --uat-checklist) UAT_CHECKLIST=${2:?missing supplementary UAT checklist}; shift 2 ;;
    --allow-critical-failure) ALLOW_CRITICAL_FAILURE=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

cd "$ROOT"
RESOLVED_COMMIT=$(git rev-parse --verify "$COMMIT^{commit}")
SHORT_COMMIT=${RESOLVED_COMMIT:0:7}
if [[ -n "$REGRESSION_SUMMARY" ]]; then
  if [[ -L "$REGRESSION_SUMMARY" || ! -f "$REGRESSION_SUMMARY" ]] \
    || ! grep -Fq "$RESOLVED_COMMIT" "$REGRESSION_SUMMARY"; then
    echo "T4 summary must be a regular file naming exact source revision $RESOLVED_COMMIT" >&2
    exit 2
  fi
fi
for evidence_file in "$REGRESSION_LOG" "$UAT_CHECKLIST"; do
  if [[ -n "$evidence_file" && ( -L "$evidence_file" || ! -f "$evidence_file" ) ]]; then
    echo "Evidence/checklist input must be a regular non-symlink file: $evidence_file" >&2
    exit 2
  fi
done
if [[ -L "$OUTPUT_ROOT" ]]; then
  echo "UAT output root must not be a symbolic link: $OUTPUT_ROOT" >&2
  exit 1
fi
mkdir -p -- "$OUTPUT_ROOT"
OUTPUT_ROOT=$(cd -- "$OUTPUT_ROOT" && pwd -P)
STATE_FILE=${WIDE_UAT_STATE_FILE:-$OUTPUT_ROOT/.wide-uat-state.json}
export WIDE_UAT_STATE_FILE="$STATE_FILE"
mkdir -p -- "$(dirname -- "$STATE_FILE")"
if [[ -L "$STATE_FILE" || -L "${STATE_FILE}.lock" ]]; then
  echo "UAT state or lock file must not be a symbolic link" >&2
  exit 1
fi
exec 8>"${STATE_FILE}.lock"
if ! flock -n 8; then
  echo "Another UAT package operation is updating the durable version state" >&2
  exit 1
fi

# Serialize numbering and staging in this output root. Each invocation also
# gets a private Cargo target directory below its temporary work directory.
if [[ -L "$OUTPUT_ROOT/.package_uat.lock" ]]; then
  echo "UAT output lock must not be a symbolic link" >&2
  exit 1
fi
exec 9>"$OUTPUT_ROOT/.package_uat.lock"
if ! flock -n 9; then
  echo "Another UAT package operation is already running in $OUTPUT_ROOT" >&2
  exit 1
fi
if [[ -e "$OUTPUT_ROOT/current-test" && ! -L "$OUTPUT_ROOT/current-test" ]]; then
  echo "Refusing to package while current-test is a real data directory; inspect and safely migrate it to a verified-package reference first: $OUTPUT_ROOT/current-test" >&2
  exit 1
fi
if python3 "$STATE_HELPER" existing --root "$OUTPUT_ROOT" --commit "$RESOLVED_COMMIT"; then
  LATEST_PACKAGE=$(basename -- "$(python3 "$STATE_HELPER" latest --root "$OUTPUT_ROOT")")
  python3 "$STATE_HELPER" point-current --root "$OUTPUT_ROOT" --name "$LATEST_PACKAGE"
  exit 0
fi

if [[ -z "$NUMBER" ]]; then
  NUMBER=$(python3 "$STATE_HELPER" next --root "$OUTPUT_ROOT")
fi
if [[ ! "$NUMBER" =~ ^[0-9]+$ ]]; then
  echo "UAT number must be an integer" >&2; exit 2
fi
NEXT_NUMBER=$(python3 "$STATE_HELPER" next --root "$OUTPUT_ROOT")
if (( NUMBER < NEXT_NUMBER )); then
  echo "UAT number $NUMBER is below the next safe sequential number $NEXT_NUMBER" >&2
  exit 2
fi

BUNDLE="$OUTPUT_ROOT/alpha-uat-${NUMBER}-${SHORT_COMMIT}"
if [[ -e "$BUNDLE" || -L "$BUNDLE" ]]; then
  echo "Refusing to overwrite existing UAT bundle: $BUNDLE" >&2; exit 1
fi
STAGING=$(mktemp -d "$OUTPUT_ROOT/.alpha-uat-${NUMBER}-${SHORT_COMMIT}.staging.XXXXXX")
WORK=$(mktemp -d "${TMPDIR:-/tmp}/wide-uat-${NUMBER}.XXXXXX")
cleanup() {
  rm -rf -- "$STAGING" "$WORK"
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
BUNDLE_STAGE="$STAGING/bundle"
mkdir -p "$WORK/source" "$BUNDLE_STAGE"
git archive "$RESOLVED_COMMIT" | tar -x -C "$WORK/source"

if [[ -x "$WORK/source/tools/test_critical_regressions.sh" ]]; then
  echo "Running critical production authoring regression gate..."
  CRITICAL_GATE_LOG="$WORK/CRITICAL-REGRESSION-LOG.txt"
  set +e
  (cd "$WORK/source" && CARGO_TARGET_DIR="$WORK/cargo-target" \
    ./tools/test_critical_regressions.sh) | tee "$CRITICAL_GATE_LOG"
  CRITICAL_GATE_EXIT=${PIPESTATUS[0]}
  set -e
  CRITICAL_PTY_COUNT=$(sed -n 's/^Critical production regression gate: \([0-9][0-9]*\) exact PTY workflows$/\1/p' \
    "$CRITICAL_GATE_LOG" | head -n 1)
  if [[ -z "$CRITICAL_PTY_COUNT" ]]; then
    echo "Could not verify that the critical regression gate started from its output." >&2
    exit 1
  fi
  if [[ "$CRITICAL_GATE_EXIT" == "0" ]] && grep -Fq "Critical production regression gate passed ($CRITICAL_PTY_COUNT workflows)." "$CRITICAL_GATE_LOG"; then
    CRITICAL_GATE_STATUS="passed"
    CRITICAL_VERIFICATION_TEXT="$CRITICAL_PTY_COUNT exact critical production PTY workflows passed; see CRITICAL-REGRESSION-LOG.txt"
  elif (( ALLOW_CRITICAL_FAILURE )); then
    CRITICAL_GATE_STATUS="failed"
    CRITICAL_VERIFICATION_TEXT="FAILED (exit $CRITICAL_GATE_EXIT); exploratory package only; see CRITICAL-REGRESSION-LOG.txt"
    echo "Critical production gate failed; continuing only because exploratory packaging was explicitly requested." >&2
  else
    echo "Critical production regression gate failed (exit $CRITICAL_GATE_EXIT); refusing package publication." >&2
    exit 1
  fi
elif [[ -n "$REGRESSION_SUMMARY" ]]; then
  CRITICAL_GATE_STATUS="superseded_by_t4"
  echo "Exact-revision full T4 evidence supplied; it supersedes the critical subset."
else
  echo "This revision has no critical regression gate; package requires exact-revision T4 evidence." >&2
  exit 1
fi

echo "Testing privacy-limited pane and structural-key input capture..."
python3 "$WORK/source/tools/test_pane_navigation_diagnostic.py"

echo "Building WritersIDE from $RESOLVED_COMMIT (isolated offline release build)..."
(cd "$WORK/source" && WIDE_BUILD_COMMIT="$RESOLVED_COMMIT" CARGO_TARGET_DIR="$WORK/cargo-target" cargo build --offline --locked --workspace --release)

mkdir -p "$BUNDLE_STAGE/bin" "$BUNDLE_STAGE/tools" "$BUNDLE_STAGE/data/projects" \
  "$BUNDLE_STAGE/preferences/config" "$BUNDLE_STAGE/preferences/data"
if [[ -n "$REGRESSION_SUMMARY" ]]; then
  install -m 0644 "$REGRESSION_SUMMARY" "$BUNDLE_STAGE/REGRESSION-RESULTS.md"
fi
if [[ -n "$REGRESSION_LOG" ]]; then
  install -m 0644 "$REGRESSION_LOG" "$BUNDLE_STAGE/REGRESSION-LOG.txt"
fi
if [[ -n "$CRITICAL_GATE_LOG" ]]; then
  install -m 0644 "$CRITICAL_GATE_LOG" "$BUNDLE_STAGE/CRITICAL-REGRESSION-LOG.txt"
fi
install -m 0755 "$WORK/cargo-target/release/writers-ide-terminal" "$BUNDLE_STAGE/bin/writers-ide-terminal"
install -m 0755 "$WORK/cargo-target/release/writers-ide" "$BUNDLE_STAGE/bin/writers-ide"
install -m 0755 "$WORK/source/tools/pane_navigation_diagnostic.py" \
  "$BUNDLE_STAGE/tools/pane_navigation_diagnostic.py"
{
  cat <<EOF
# Alpha UAT $NUMBER — known limitations snapshot

- Frozen source commit: $RESOLVED_COMMIT
- Build timestamp (UTC): $PACKAGE_TIMESTAMP
EOF
  if [[ -n "$REGRESSION_SUMMARY" ]]; then
    echo "- Full T4 evidence for this exact revision: see REGRESSION-RESULTS.md"
  else
    echo "- Full T4 workspace and production PTY regression: not run for this package."
  fi
  cat <<'EOF'
- Human acceptance: pending.
- Exact package verification and changes: see BUILD-MANIFEST.md, VERIFICATION.md and UAT-CHECKLIST.md.

The source-maintained limitations and historical verification notes below
are copied from this exact source revision. Any package numbers mentioned in
those notes are historical checkpoints; this snapshot header and the build
manifest identify the current bundle.

---

EOF
  cat "$WORK/source/tools/UAT_KNOWN_LIMITATIONS.md"
} > "$BUNDLE_STAGE/KNOWN-LIMITATIONS.md"

# Build disposable samples from text-only committed inputs using the same
# production CLI shipped in this bundle. Never copy from a used UAT project.
python3 "$WORK/source/tools/create_uat_samples.py" \
  --cli "$BUNDLE_STAGE/bin/writers-ide" \
  --output "$WORK/samples"
FIXTURE_SHA256=$(sha256sum "$WORK/source/tools/uat-fixtures/samples.json" | awk '{print $1}')
PREVIOUS_MANIFEST=$(find "$OUTPUT_ROOT" -mindepth 2 -maxdepth 2 -type f \
  -path "$OUTPUT_ROOT/alpha-uat-*/BUILD-MANIFEST.md" -print 2>/dev/null | sort -V | tail -1)
PREVIOUS_COMMIT=""
if [[ -n "$PREVIOUS_MANIFEST" ]]; then
  PREVIOUS_COMMIT=$(sed -nE 's/^- Frozen source commit: ([0-9a-f]{40})$/\1/p' "$PREVIOUS_MANIFEST" | head -1)
fi
while IFS= read -r -d '' PROJECT; do
  cp -a -- "$PROJECT" "$BUNDLE_STAGE/data/projects/"
done < <(python3 -c '
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
names = json.loads((root / ".wide-uat-projects.json").read_text(encoding="utf-8"))
for name in names:
    project = root / name
    if not project.is_dir() or not (project / "project.toml").is_file():
        raise SystemExit(f"Missing configured UAT sample project: {project}")
    sys.stdout.buffer.write(str(project).encode() + b"\0")
' "$WORK/samples")

# project.toml is two levels below data/projects (project directory, then file).
DEFAULT_PROJECT=$(find "$BUNDLE_STAGE/data/projects" -mindepth 2 -maxdepth 2 \
  -type f -name project.toml -printf '%h\n' | sort -V | head -1)
if [[ -z "$DEFAULT_PROJECT" || ! -f "$DEFAULT_PROJECT/project.toml" ]]; then
  echo "No generated sample project is available for the startup chooser" >&2
  exit 1
fi
seed_recent_project() {
python3 - "$BUNDLE_STAGE/preferences/config/writers-ide/recent-projects.json" "$DEFAULT_PROJECT" <<'PY'
import json, pathlib, sys
destination = pathlib.Path(sys.argv[1])
destination.parent.mkdir(parents=True, exist_ok=True)
destination.write_text(json.dumps({"version": 1, "paths": [pathlib.Path(sys.argv[2]).name]}, indent=2) + "\n", encoding="utf-8")
PY
}
seed_recent_project

cat > "$BUNDLE_STAGE/run.sh" <<'EOF'
#!/bin/sh
set -eu
BUNDLE_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
export XDG_CONFIG_HOME="$BUNDLE_DIR/preferences/config"
export XDG_DATA_HOME="$BUNDLE_DIR/preferences/data"
export XDG_STATE_HOME="$BUNDLE_DIR/preferences/state"
export HOME="$BUNDLE_DIR/data/projects"
cd "$BUNDLE_DIR/data/projects"
case "${1-}" in
  --debug)
    shift
    DIAGNOSTIC_LOG="$BUNDLE_DIR/preferences/state/writers-ide/diagnostics/compatibility.jsonl"
    exec python3 "$BUNDLE_DIR/tools/pane_navigation_diagnostic.py" \
      "$BUNDLE_DIR/bin/writers-ide-terminal" "$DIAGNOSTIC_LOG" "$@"
    ;;
  --diagnose-pane-navigation=*)
    DIAGNOSTIC_LOG=${1#*=}
    if [ -z "$DIAGNOSTIC_LOG" ]; then
      echo "Provide a new log path with --diagnose-pane-navigation=/absolute/path.jsonl" >&2
      exit 2
    fi
    shift
    exec python3 "$BUNDLE_DIR/tools/pane_navigation_diagnostic.py" \
      "$BUNDLE_DIR/bin/writers-ide-terminal" "$DIAGNOSTIC_LOG" "$@"
    ;;
  --diagnose-pane-navigation)
    echo "Use --diagnose-pane-navigation=/absolute/path.jsonl" >&2
    exit 2
    ;;
esac
exec "$BUNDLE_DIR/bin/writers-ide-terminal" "$@"
EOF
chmod 0755 "$BUNDLE_STAGE/run.sh"

cat > "$BUNDLE_STAGE/UAT-CHECKLIST.md" <<EOF
# Alpha UAT $NUMBER checklist

Build source: $RESOLVED_COMMIT (Linux x86_64). Samples are freshly generated,
synthetic and writable; application configuration is isolated in this bundle.

- Diagnostic mode: \`./run.sh --debug\` (unique session log displayed in sidebar).
- Compatibility alias: \`./run.sh --diagnose-pane-navigation=/absolute/path.jsonl\`.
- [ ] Launch with ./run.sh; Resume Last Project opens the sample.
- [ ] Create or import a project; write, autosave, explicitly save, close and reopen.
- [ ] Open outline and manuscript in independent panes; test focus, editing and clipboard.
- [ ] Open Navigate → Characters and confirm the visible Alt+C mnemonic opens the contextual Characters menu; Alt+U should remain the Outline mnemonic when Outline is active.
- [ ] In Characters, create two profiles, Tab to dossier fields, select/edit them, use plotline and custom Enum metadata choosers, and save/reopen; verify the same stable character remains selected during repeated edits.
- [ ] Edit a long multiline character Goal or Notes value that wraps in the dialogue; move the caret across wrapped rows, insert and delete text, and verify the exact value after save/reopen. Check the caret remains visible in narrow panes and with wide Unicode.
- [ ] Group the cast by role, switch to flat alphabetical and an author-defined categorical field, collapse/reopen groups, search by alias, clear search, and verify stable selection and Insert-create role behavior. Confirm Gender remains optional and author-editable.
- [ ] Open the Character Relationship Matrix from the Characters menu; verify the inspector defines source → target, clarifies that leverage is held by the source, and distinguishes blank/unrated Trust from 0 (no trust) through 5 (complete trust). Edit one direction, inspect the reciprocal perspective, and confirm save/reopen preserves the independent reverse direction.
- [ ] Configure Editor + Characters + Scene Metadata as three editable panes; create a character while prose is unsaved, associate it with the selected Scene, edit scene metadata, return to the prior manuscript insertion point, and save/reopen the layout and contents.
- [ ] Reorganise manuscript items and verify the outline after reopening.
- [ ] Retest Alpha 121 Book/Section/Chapter collapse and expansion, including the selected item remaining visible and the displayed Left/Right instructions.
- [ ] Retest Alpha 121 multiline Synopsis fields with blank paragraphs; navigate by Tab through Synopsis and Custom Metadata and confirm focus highlights the field being edited after save/reopen.
- [ ] Retest Alpha 121 external-file opening from Pane 2: only Pane 2 changes, Pane 1 remains unchanged, no extra pane is created, and opening a second reference still targets the invoking pane.
- [ ] Copy text from the external reference pane into a different manuscript pane, save, close and reopen; verify both source and destination contents.
- [ ] In a manuscript, use Insert → Picture; choose a PNG or JPEG, edit the alternative text, and insert it. Confirm the editor shows the [Image: …] placeholder without a raw attachment path, selection of the whole placeholder removes/replaces that image, and undo restores it.
- [ ] Compile the inserted image to EPUB and DOCX; verify each output contains the illustration and preserves its alternative text. Confirm the source PNG/JPEG and manuscript remain unchanged after compilation.
- [ ] With Outline, Editor and reference buffers open together, use Ctrl+\\ followed by Tab and pane number plus mouse clicks; verify each focus change preserves pane contents, independent selection/cursor/scroll and edits only the focused document.
- [ ] Retest Alpha 121 File > Save Project followed immediately by Quit; confirm no redundant save prompt appears when clean. A dirty scratch buffer must still request explicit save/discard confirmation.
- [ ] On the Alpha 121 imported-project workflow, inspect heading visibility and TOC controls; compare the reported first-paragraph typography with the source and compiled output without using or changing private manuscript data.
- [ ] Confirm the selectable Book root is shown; create a Scene directly under the Book.
- [ ] From a new and an upgraded project, select the Book root and use the visible Outline menu and advertised keyboard commands to create Sections, Chapters and direct Book-level Scenes; collapse/expand Book, Sections and Chapters and verify the selected row stays visible.
- [ ] Create a mixed sibling sequence of Scene, Section and Chapter; use Earlier/Later and Move To across valid parent boundaries, then save, close and reopen to confirm exact order, parent identity, destination expansion and retained selection.
- [ ] From a selected Scene, insert a Chapter and Section using their advertised shortcuts; confirm Scenes remain leaf items for Beta 1 and each created structural item appears at the valid adjacent level.
- [ ] Verify direct Book-level insertion, structural insertion order, duplication and movement leave prose, metadata, inclusion, associations and manual budgets attached to the same stable items.
- [ ] Open Tools > Book Metadata; edit Book Title, Author and Genre, define a Book custom field such as cover-artist, compile <\$project-title>, <\$authorname>, <\$genre> and <\$cover-artist>, then save/reopen and confirm values and canonical source are preserved.
- [ ] Create Sections, Chapters and Scenes under every permitted parent; reject invalid parent-child combinations without changing data.
- [ ] Treat Scenes as leaf items for Beta 1 acceptance; do not require creation or manipulation of descendants beneath Scenes.
- [ ] Mix Sections, Chapters and Book-level Scenes in sibling order; save/reopen and confirm the order is unchanged.
- [ ] Move a populated Chapter across Sections and a populated Section across Chapters in both directions; confirm descendants, prose, metadata and associations remain attached.
- [ ] Move Scenes between Chapter and Section parents; confirm destination reveal and the selected moved item.
- [ ] Duplicate a Section, Chapter and Scene; verify stable identities are new, copied prose/metadata/associations are correct, and deleting then recovering an item preserves its original identity and content.
- [ ] Open Scene Cards and confirm Included and Excluded Scenes share one hierarchy with per-item inclusion state.
- [ ] Focus two different document panes, remove/close the focused pane, then confirm the visible focus and following edits target the displayed document.
- [ ] Compile a publication and inspect the generated output.
- [ ] In Outline, select Book → Outline > Set Planned Words; set a Book target, then Section target, override one Chapter, save and reopen. Confirm the manual value remains and the other Chapter targets recalculate equally with deterministic remainder allocation.
- [ ] Verify a 52,000-word Section with 13 Chapters calculates 4,000 each; manually set one Chapter to 8,000, then verify the remaining 44,000 is distributed as eight 3,667 targets and four 3,666 targets. Change the parent target and child count; confirm manual values persist and actual word counts remain separate.
- [ ] Confirm the planned-word dialogue supports Home/End, Ctrl+A replacement, clipboard paste and Backspace without appending to its prior value.
- [ ] Confirm the top menu shows compact File/Edit/Insert/Format labels with the existing Alt bindings and colored mnemonic letters (F, E, I, o).
- [ ] In a publication profile, independently change Section/Chapter/Scene heading visibility and TOC inclusion; compile and verify heading display, TOC entries, manuscript prose and ordering.
- [ ] Compile the same manuscript to EPUB and DOCX after hierarchy changes; verify correct document order, headings/TOC settings, retained prose and Unicode, and that compiling does not alter the source project.
- [ ] If Shift+Insert differs in your terminal, launch diagnostic mode with ./run.sh --debug, repeat the shortcut, then share the allowlisted diagnostic log path displayed by WIDE. It never records manuscript text or paste contents.
- [ ] Retest UAT 104-002 chapter/section shortcuts, 104-007 inline character/plot editing, 104-008 POV role label, 104-012 formatting/indentation, 104-014–016 interactive spelling review, 104-018 Editor + Grammar + unfocused Outline, and 104-019 temporary activity-pane Escape lifecycle.
- [ ] In Spell Check, use Tab and Shift+Tab to move the visible marker between named actions, then press Enter and confirm only the selected action runs. Follow text should be initially selected; navigating actions must not change manuscript text. Retest suggestion selection and Ignore Once in Windows Terminal over SSH/tmux.
- [ ] In the Format menu, apply and remove Underline and Strikethrough on selected text; toggle Block Quote on multiline paragraphs. Confirm visible styling, correct selection/caret, undo, save/reopen, and unchanged surrounding text, including when unsupported source syntax is present.
- [ ] Select already formatted text in the rendered editor, then remove Bold/Italic/Underline/Strikethrough through Format → the matching menu mnemonic (Alt+O, then b/i/u/s). Verify the style disappears without changing adjacent prose, undo/save/reopen work, and Tab still navigates. Ctrl+I is only available if the terminal reports it distinctly from Tab.
- [ ] In Analysis > Writing Progress, verify plot coverage: scene and word counts per plot, unassigned scenes, explicit denominators, and overlapping assignments (totals can exceed 100%).
- [ ] In the hierarchical analytics browser, select a visible plot/character/readability result and press Enter; verify the exact displayed source Scene opens/highlights while analysis focus remains stable, including after paging and category changes.
- [ ] Verify scene status and POV distributions show clear denominators, configured status labels, missing assignments and one-decimal percentages.
- [ ] Verify hierarchical word-budget analytics reconcile Book, Section, Chapter and Scene actual counts with manual/calculated targets, including direct Book scenes and nested prose.
- [ ] Verify character coverage: scenes/words per character, POV/major/minor/off-camera/mentioned role counts, absent characters, and scenes without character associations. Words count each associated scene in full, so overlapping totals can exceed the manuscript denominator.
- [ ] Export Analysis as SVG; confirm the scene-status bars show the configured status labels, integer counts, percentages and all-manuscript-scene denominator, including a zero-scene project.
- [ ] Export the plotline-coverage SVG; confirm the all-scene denominator, overlap warning, unused plotlines and per-plot percentages (combined percentages may exceed 100%).
- [ ] Export the character-coverage SVG; confirm the all-scene denominator, overlap warning, per-character percentages, zero-appearance characters and combined percentages above 100% where applicable.
- [ ] Export the location-coverage SVG; confirm the all-scene denominator, location overlap disclosure, per-location counts, and the separate count for scenes without a location.
- [ ] Export the POV-distribution SVG; confirm the all-scene denominator, each POV character, the no-recorded-POV category and overlap disclosure.
- [ ] Export the word-budget SVG with loaded unsaved edits; confirm Book, nested structural items and Scenes reflect live actual/target words without saving those edits, preserve manual/calculated modes, and label over-target values.
- [ ] Define a Scene-applicable Enum field such as Content type; in Analysis > Content Composition verify allowed categories including unused values, unclassified scenes, scene/word denominators and scene drill-down.
- [ ] Define a Scene-applicable Enum field named with Topic or Theme; verify Analysis exposes Topics and Themes independently of Book type and shows values, unclassified scenes, denominators and scene results.
- [ ] Add linked and unlinked manuscript issues; in Analysis > Issues verify per-status issue denominators, linked-scene counts, unlinked issue labels, and Enter drill-down to the correct manuscript scene.
- [ ] Link manuscript Scenes to research records with explicit Cites links; in Analysis > Research Coverage verify cited/uncited denominators, overlapping sources, unused research, that Related is not counted as a citation, and Enter drill-down to a contributing Scene.
- [ ] In Analysis > Figures and Objects, confirm semantic Markdown image-reference and table counts across scene/prose documents, contributing document names, and the explicit note that equations are not yet classified.
- [ ] Review Linguistic Analysis on prose with the correct per-document language, including unsaved edits; confirm English estimated-syllable results and short-sample warnings, Swedish LIX results, and explicit handling of unsupported languages.
- [ ] Compare readability by Scene and prose document, then by containing Chapter and effective language; verify nested-Section descendants are included, different language formulas stay separate, and selected source rows open the exact manuscript document.
- [ ] Export Scene Purpose as SVG; verify the active-scene denominator, unspecified-scene category, and one-purpose-per-scene disclosure.
- [ ] In Analysis, verify conflict-profile coverage, missing image alt-text diagnostics, and heading-hierarchy warnings/source drill-down against the synthetic manuscript.
- [ ] The Alpha 108 character and plot coverage rows are compact summaries, not the approved hierarchical analytics browser, drill-down, configurable reports or CSV export.
- [ ] Retest #105 Chapter-to-Scene conversion; confirm a leaf Chapter converts without cancellation and preserves content, identity, metadata, associations and order.
- [ ] Retest #105 scratch lifecycle: repeated open/split/switch/close uses one shared scratch identity; Save As preserves content into a named document and leaves one clean scratch; dirty scratch prompts safely on quit.
- [ ] Retest #105 per-Book Quick Compile defaults from Book metadata, including format persistence after reopen, project-name output in the project folder, repeat compilation and no silent overwrite of unrelated files.
- [ ] Use Tools → Write or Die to configure a short isolated Kamikaze session. Verify labelled units, two grace pauses, one word per penalty tick, continued deletion during sustained inactivity, immediate stop/reset on resumed typing, a second inactivity episode and a fresh following session; verify the source manuscript is unchanged and Save/Discard/recovery works.
EOF

if [[ -n "$UAT_CHECKLIST" ]]; then
  {
    echo
    echo "## Alpha $NUMBER — regression checkpoint and focused retests"
    cat "$UAT_CHECKLIST"
  } >> "$BUNDLE_STAGE/UAT-CHECKLIST.md"
fi

# New releases attach their numbered checklist automatically when one exists;
# the original detailed Alpha 129 disposition remains mandatory.
CHECKLIST="$WORK/source/tools/ALPHA_${NUMBER}_UAT_CHECKLIST.md"
if [[ -f "$CHECKLIST" && ! -L "$CHECKLIST" ]]; then
  cat "$CHECKLIST" >> "$BUNDLE_STAGE/UAT-CHECKLIST.md"
elif [[ "$NUMBER" == "129" ]]; then
  echo "Alpha 129 requires its committed finding-by-finding UAT checklist" >&2
  exit 1
fi

if ! grep -Fq 'launch diagnostic mode with ./run.sh --debug' "$BUNDLE_STAGE/UAT-CHECKLIST.md" \
  || grep -Fq 'run ,' "$BUNDLE_STAGE/UAT-CHECKLIST.md"; then
  echo "Generated UAT checklist contains invalid diagnostic instructions." >&2
  exit 1
fi

cat > "$BUNDLE_STAGE/BUILD-MANIFEST.md" <<EOF
# Alpha UAT $NUMBER — build manifest

- Repository: rdearman/WritersIDE
- Frozen source commit: $RESOLVED_COMMIT
- Build timestamp (UTC): $PACKAGE_TIMESTAMP
- Platform: Linux x86_64
- Build configuration: isolated clean Git archive; cargo build --offline --locked --workspace --release
- Executables: bin/writers-ide-terminal, bin/writers-ide
- Diagnostic launcher: tools/pane_navigation_diagnostic.py; --debug and compatibility alias use the same event stream
- Diagnostic storage: preferences/state/writers-ide/diagnostics (outside project directories)
- Isolated HOME and preferences: data/projects, preferences/
- Sample source: tools/uat-fixtures/samples.json, generated using the bundled production CLI
- Synthetic sample input SHA-256: $FIXTURE_SHA256
- Verification: $CRITICAL_VERIFICATION_TEXT; diagnostics input-capture unit, release build, sample database integrity, immutable-file SHA-256, startup/clean-exit smoke, pane regression journey and debug-sidebar production PTY journey
- Critical production regression gate status: $CRITICAL_GATE_STATUS (exit ${CRITICAL_GATE_EXIT:-not-applicable}); see CRITICAL-REGRESSION-LOG.txt when present
- Regression classification: exploratory development snapshot; a complete T4 regression is not implied unless separately recorded
- Known limitations and outstanding regression evidence: see KNOWN-LIMITATIONS.md
- Human acceptance: pending; see UAT-CHECKLIST.md
- Launcher: ./run.sh (then choose Resume Last Project)
- Keyboard navigation acceptance: packaged pane regression passed; Windows Terminal/SSH/tmux human acceptance remains pending.
EOF
if [[ -n "$REGRESSION_SUMMARY" ]]; then
  echo "- Full T4 regression results for this exact revision: see REGRESSION-RESULTS.md" >> "$BUNDLE_STAGE/BUILD-MANIFEST.md"
  if [[ -n "$REGRESSION_LOG" ]]; then
    echo "- Full T4 terminal output: see REGRESSION-LOG.txt" >> "$BUNDLE_STAGE/BUILD-MANIFEST.md"
  fi
else
  echo "- Full T4 workspace and production PTY regression: not run for this package." >> "$BUNDLE_STAGE/BUILD-MANIFEST.md"
fi
cat >> "$BUNDLE_STAGE/BUILD-MANIFEST.md" <<'EOF'
  - Automated package smoke and pane keyboard regression passed before atomic promotion, before and after relocation.
  - Shell diagnostic production journey passed with legacy and enhanced keyboard events.
EOF
cat >> "$BUNDLE_STAGE/BUILD-MANIFEST.md" <<'EOF'
  - Private manuscript fixtures and regression publications: not included
- Human acceptance: pending
EOF
{
  echo
  echo "## Changes since previous packaged revision"
  if [[ -n "$PREVIOUS_COMMIT" ]] && git cat-file -e "$PREVIOUS_COMMIT^{commit}" 2>/dev/null; then
    CHANGE_SUMMARY=$(git log -n 30 --oneline --no-decorate "$PREVIOUS_COMMIT..$RESOLVED_COMMIT")
    if [[ -n "$CHANGE_SUMMARY" ]]; then
      printf '%s\n' "$CHANGE_SUMMARY" | sed 's/^/- /'
    else
      echo "- No source commits since the previous packaged revision."
    fi
  else
    echo "- Previous source revision unavailable locally; see repository history."
  fi
} >> "$BUNDLE_STAGE/BUILD-MANIFEST.md"

python3 - "$BUNDLE_STAGE/data/projects" <<'PY'
import pathlib, sqlite3, sys
root = pathlib.Path(sys.argv[1])
projects = sorted(p for p in root.iterdir() if (p / "story.db").is_file())
if len(projects) != 2:
    raise SystemExit(f"Expected two generated sample projects, found {len(projects)}")
for project in projects:
    with sqlite3.connect(f"file:{project / 'story.db'}?mode=ro", uri=True) as db:
        result = db.execute("PRAGMA integrity_check").fetchone()[0]
    if result != "ok":
        raise SystemExit(f"SQLite integrity check failed for {project.name}: {result}")
print(f"Verified {len(projects)} freshly generated sample project databases")
PY

(
  cd "$BUNDLE_STAGE"
  # Mutable project/preferences state is intentionally excluded: authors can
  # edit the bundle samples without invalidating immutable distribution files.
  find . -type f ! -path './data/*' ! -path './preferences/*' ! -name SHA256SUMS -print0 \
    | sort -z | xargs -0 sha256sum > SHA256SUMS
  sha256sum --check --quiet SHA256SUMS
)

python3 "$WORK/source/tools/smoke_uat_bundle.py" "$BUNDLE_STAGE"
python3 "$WORK/source/tools/regress_uat_panes.py" "$BUNDLE_STAGE"
cp -a -- "$DEFAULT_PROJECT" "$WORK/diagnostic-project"
python3 "$WORK/source/apps/terminal/tests/debug_sidebar.py" \
  "$BUNDLE_STAGE/bin/writers-ide-terminal" "$WORK/diagnostic-project" "$WORK/diagnostic-home"
seed_recent_project
mv -- "$BUNDLE_STAGE" "$STAGING/relocated-bundle"
BUNDLE_STAGE="$STAGING/relocated-bundle"
python3 "$WORK/source/tools/smoke_uat_bundle.py" "$BUNDLE_STAGE"
python3 "$WORK/source/tools/regress_uat_panes.py" "$BUNDLE_STAGE"
seed_recent_project
(
  cd "$BUNDLE_STAGE"
  sha256sum --check --quiet SHA256SUMS
)
cat > "$BUNDLE_STAGE/VERIFICATION.md" <<EOF
# Alpha UAT $NUMBER verification record

- Source revision: $RESOLVED_COMMIT
- Build and verification time: $PACKAGE_TIMESTAMP
- Build: \`cargo build --offline --locked --workspace --release\` from clean \`git archive\`.
- Critical production regression gate: $CRITICAL_VERIFICATION_TEXT.
- Passed: generated sample SQLite integrity checks.
- Package integrity/smoke verification: passed independently of the critical regression status above.
- Passed: immutable-file SHA-256 checks before and after relocation.
- Passed: \`tools/smoke_uat_bundle.py\` before and after relocation (launch, sample open, clean exit).
- Passed: \`tools/regress_uat_panes.py\` before and after relocation.
- Passed: production diagnostic sidebar PTY workflow.
- Full T4 workspace and complete production PTY suite: $(if [[ -n "$REGRESSION_SUMMARY" ]]; then echo 'see the exact-revision REGRESSION-RESULTS.md record; full output is in REGRESSION-LOG.txt when supplied.'; else echo 'not run by this packaging command.'; fi)
- Known defects, previous full-suite failures, targeted rerun evidence, and unverified functionality: see \`KNOWN-LIMITATIONS.md\`.
- Human acceptance: pending.
EOF
(
  cd "$BUNDLE_STAGE"
  find . -type f ! -path './data/*' ! -path './preferences/*' ! -name SHA256SUMS -print0 \
    | sort -z | xargs -0 sha256sum > SHA256SUMS
  sha256sum --check --quiet SHA256SUMS
)

# Same-filesystem directory rename publishes only a complete, checked bundle.
if [[ -e "$BUNDLE" || -L "$BUNDLE" ]]; then
  echo "Refusing to overwrite existing UAT bundle: $BUNDLE" >&2; exit 1
fi
mv -- "$BUNDLE_STAGE" "$BUNDLE"
python3 "$STATE_HELPER" record --root "$OUTPUT_ROOT" \
  --name "$(basename -- "$BUNDLE")" --timestamp "$PACKAGE_TIMESTAMP"
python3 "$STATE_HELPER" adopt --root "$OUTPUT_ROOT"
python3 "$STATE_HELPER" point-current --root "$OUTPUT_ROOT" --name "$(basename -- "$BUNDLE")"
python3 "$STATE_HELPER" retain --root "$OUTPUT_ROOT" --keep 3
echo "Packaged and checksum-verified: $BUNDLE"
echo "Launch: $BUNDLE/run.sh"
