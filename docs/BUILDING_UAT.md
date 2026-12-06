# Building, launching and managing UAT packages

WIDE packages are self-contained Linux distributions with their own launcher,
configuration and freshly generated synthetic sample projects. Packaging never
copies from an older writable UAT project. The independent latest-build command
does not reset, stash or modify the active development worktree.

## Build the latest pushed revision

From any directory inside a checkout configured with an `origin` remote:

```sh
./tools/build_latest_uat.sh
```

The command fetches `origin/master`, creates a detached isolated Git worktree at
that exact commit and runs the packaging procedure committed in that revision.
It allocates the next Alpha number from durable user state, builds from a clean
Git archive using the offline locked workspace release command, generates
pristine synthetic projects, performs startup/clean-exit and pane smoke
journeys, verifies checksums, atomically publishes the completed package, then
applies safe retention. A failed build does not advance the version counter or
remove a successful package. The command reports actionable errors and returns
nonzero on failure.

Prerequisites are a configured Git remote, Bash, Git, Python 3, Rust with locked
dependencies cached for offline builds, `flock`, `sha256sum`, SQLite support and
the terminal test runtime used by package smoke scripts. The package manifest
records the exact revision, UTC build timestamp, configuration, package smoke
results, known limitations and commit summary. It explicitly records that the
full T4 workspace/PTY suite was not run by manual packaging. A package is an
exploratory snapshot unless T4 evidence is separately recorded; automated
checks do not constitute human acceptance.

## Launch the latest package

```sh
LATEST=$(python3 tools/uat_package_state.py latest --root test-builds)
"$LATEST/run.sh"
```

The launcher isolates `HOME`, application preferences and data in that
distribution. Samples are synthetic, writable copies generated from committed
text fixtures. Keep real author projects in a separately backed-up location.

## List, verify and inspect packages

```sh
python3 tools/uat_package_state.py list --root test-builds
python3 tools/uat_package_state.py verify --root test-builds --name alpha-uat-N-COMMIT
cd test-builds/alpha-uat-N-COMMIT
cat BUILD-MANIFEST.md VERIFICATION.md UAT-CHECKLIST.md
sha256sum --check SHA256SUMS
```

`VERIFICATION.md` records checks performed by packaging. Mutable project and
preference files are excluded from `SHA256SUMS`; the manifest identifies that
distinction. Inspect SQLite databases separately with
`sqlite3 'file:path/to/story.db?mode=ro' 'PRAGMA integrity_check;'`.

## Retention and author data

Packaging retains the three newest successful managed packages. It builds and
verifies in staging before atomic publication and does not prune anything on
build failure. Before deleting an older managed package, it copies its writable
`data/` and `preferences/` trees to
`test-builds/preserved-uat-data/<package-name>/`, verifies the copy, and writes
`PRESERVED-SHA256.json`. It refuses symlinks, malformed package paths,
incomplete packages or checksum failures. A package with a running process is
retained and cleanup is reported as deferred. `current-test/`, `UAT/`, source
manuscripts and all paths outside exact managed package names are not retention
targets.

Inspect preserved state before manually removing it; it may contain author
work. The monotonically increasing version is stored outside numbered packages
at `${XDG_STATE_HOME:-~/.local/state}/wide/uat-packaging.json`. Removing older
packages therefore does not reset the next Alpha number. Exclusive locks
protect the shared state and each output root.

Do not manually remove the durable state file if sequential numbering must be
preserved. `--output-root` is available for controlled packaging tests; supply
a separate `WIDE_UAT_STATE_FILE` to isolate their package registry.

## Regression commands

Use the repository T0–T5 policy in [DEVELOPMENT.md](DEVELOPMENT.md). Run
packaging-state safety tests with:

```sh
python3 tools/test_uat_package_state.py -v
```

Full workspace and production PTY regression remains a separate T4 checkpoint.
Manual packaging runs build verification and targeted smoke journeys without
requiring the approximately 40-minute full PTY suite.
