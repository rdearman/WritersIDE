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

By default the critical production authoring gate must pass or packaging stops.
For an exploratory snapshot when a known critical PTY remains unresolved, an
author may explicitly allow publication while retaining the failure evidence:

```sh
WIDE_UAT_ALLOW_CRITICAL_FAILURE=1 ./tools/build_latest_uat.sh
```

The package then includes the complete `CRITICAL-REGRESSION-LOG.txt` and marks
the gate as failed in both manifests. This override is not valid for a Beta
release candidate, does not suppress or weaken tests, and does not label the
revision regression-verified. Review the exact failed workflows before UAT.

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

Packaging retains only the three newest successful managed packages. It builds
and verifies in staging before atomic publication, updates `current-test` to
an atomic symlink to the newly verified package, then applies retention. No
cleanup runs after a failed build or verification. Numbering remains monotonic
after older packages are removed.

Before deleting an older managed package, retention inspects its writable data.
Unchanged fiction/non-fiction sample projects are recognised against the
committed fixture contents and omitted because they are reproducible. Any
sample project whose manuscript, synopsis, status, metadata or associations
have changed is preserved. Author project data and preferences are copied to
`test-builds/preserved-uat-data/<package-name>/`, verified, and recorded in
`PRESERVED-SHA256.json`. If a previous preservation copy for that package
contains a different valid snapshot, it is left intact and the current state
is stored in a separate `-snapshot-<content-hash>` directory before package
removal. Known disposable font and LibreOffice caches and SQLite shared-memory
files are excluded consistently from both copy and checksum; SQLite WAL files
are retained.
Diagnostic evidence is preserved. Symlinks, malformed paths, incomplete
packages, checksum failures and packages with a running process are never
deleted; cleanup is reported as deferred.

`current-test` must be absent or a symlink to a verified package. The script
refuses to replace a real directory so existing user data cannot be lost.
Inspect and migrate such data before the next build. `UAT/`, source manuscripts
and paths outside exact managed package names are never retention targets.

The repository's `preserved-uat-data` was inspected as part of retention.
Verified author data and diagnostic logs remain preserved. On 13 December
2026, Alpha 89 was removed after inspection showed its only file was a
LibreOffice registry preference matching an existing verified preserved
copy; no manuscript, report or diagnostic was present. See the current
handover for the cleanup record.

Inspect preserved state before manually removing it; it may contain author
work. The monotonically increasing version is stored outside numbered packages
at test-builds/.wide-uat-state.json. Removing older packages therefore does
not reset the next Alpha number. Exclusive locks protect the counter and output
root.

Do not manually remove the durable state file if sequential numbering must be
preserved. `--output-root` is available for controlled packaging tests; each
output root has independent state, or use `WIDE_UAT_STATE_FILE` to select one.

## Regression commands

Use the repository T0–T5 policy in [DEVELOPMENT.md](DEVELOPMENT.md). Run
packaging-state safety tests with:

```sh
python3 tools/test_uat_package_state.py -v
```

Full workspace and production PTY regression remains a separate T4 checkpoint.
Manual packaging runs build verification and targeted smoke journeys without
requiring the approximately 40-minute full PTY suite.
