# Building and launching an independent UAT bundle

This procedure is self-contained and does not need an existing Alpha bundle.
It builds a committed revision from a clean Git archive, generates two pristine
synthetic projects from `tools/uat-fixtures/samples.json` with the bundled
production CLI, and puts writable project copies and preferences inside the
isolated distribution.

## Build

From the repository root, with the Rust toolchain and local Cargo cache ready:

```sh
cargo fmt --all -- --check
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo test --offline --workspace -- --test-threads=1
./tools/package_uat.sh
```

Use the T0–T5 regression policy in [`DEVELOPMENT.md`](DEVELOPMENT.md) during
ordinary implementation. The full workspace/PTy run above is a T4 release
gate, not a command to repeat after each small change. Focused PTY tests should
be used while developing; retain the full run before packaging a UAT candidate.

The packaging script builds the current committed `HEAD` with:

```sh
cargo build --offline --workspace --release
```

It uses a private temporary Cargo target directory, validates both sample SQLite
databases and the immutable-file SHA-256 manifest, then launches the packaged
application in a Linux PTY. The smoke check selects **Resume Last Project**,
confirms the sample title is visible, exits with Ctrl+Q and rechecks checksums.
Only after all checks pass does the script atomically promote its staging
directory to `test-builds/alpha-uat-N-COMMIT/`.

To package a specific committed revision or output directory:

```sh
./tools/package_uat.sh --number 60 --commit HEAD
./tools/package_uat.sh --number 900 --commit HEAD --output-root /tmp/wide-uat
```

The number is selected automatically by default. `--output-root` can point to
an empty directory; no prior Alpha build is required. An exclusive lock
prevents concurrent package runs. A failed build removes only its private
staging/work directories and leaves no numbered candidate. Existing bundles
are never overwritten or removed automatically.

## Launch and verify

Use the exact path printed by the successful build:

```sh
./test-builds/alpha-uat-N-COMMIT/run.sh
```

To diagnose terminal-emulator or SSH shortcut interception without opening a
project or dispatching editing commands, run the input diagnostic from a local
development build:

```sh
cargo run --offline -p writers-ide-terminal -- --diagnose-input
```

For a packaged candidate, run the bundled terminal executable directly:

```sh
./test-builds/alpha-uat-N-COMMIT/bin/writers-ide-terminal --diagnose-input
```

Press Ctrl+Backslash, then Tab and `1`; the display reports the Crossterm key
events WIDE receives. Esc exits. The diagnostic does not expose raw transport
bytes; compare it with a terminal/SSH byte capture when one is available.

The first-run chooser is preselected with a disposable generated sample.
Choose **Resume Last Project** to open it. Project edits and preferences remain
inside that UAT bundle; do not treat its sample projects as a backup location.

Check the immutable package files at any time with:

```sh
cd test-builds/alpha-uat-N-COMMIT
sha256sum --check SHA256SUMS
```

Mutable project data and preferences are deliberately outside that checksum
manifest so ordinary authoring does not invalidate it. Validate project data
separately with `sqlite3 'file:path/to/story.db?mode=ro' 'PRAGMA integrity_check;'`.

## Bundle retention and safety

Packaging does not perform retention cleanup. Previous bundles may contain
author-created projects and are never deleted by the script. If disk space is
needed, first inspect every bundle and copy any projects the author wants to
keep to a separate verified location; only then remove a specific confirmed
disposable bundle manually. Never use a wildcard `rm -rf` over `test-builds`.
