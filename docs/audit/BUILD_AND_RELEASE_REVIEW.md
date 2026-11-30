# Build, packaging and release review

**Audited revision:** `33cd407c97c74f1b9c494fefcc5a6c2c9009191f`

## Build reproducibility

The Rust workspace has a committed `Cargo.lock` and supports offline Cargo builds once dependencies are cached. `tools/package_uat.sh` resolves a commit and uses `git archive` to create a clean source tree before running `cargo build --offline --workspace --release`; this excludes the working tree’s uncommitted source changes from the package build. That is a sound starting point.

However, the script sets `CARGO_TARGET_DIR="$ROOT/target"` even when source is archived to a temp directory. This reuses an ignored target cache shared with the active repository and any concurrent build. It may be efficient, but it is not an isolated output directory and introduces contention/contamination risk. The audit’s own regression used the detached worktree’s separate `target/`; it did not run the UAT packager.

No checked-in CI configuration was found. Consequently there is no repository-enforced clean checkout build/test/release gate in this audited revision.

## `tools/package_uat.sh` findings

### REL-01 — P1: Default package build can delete prior UAT bundles

After packaging, when using the default `test-builds` output root, the script keeps the new bundle and two older bundles and removes earlier matching directories with `rm -rf` (`tools/package_uat.sh`, final retention block). This is destructive and can remove user-retained UAT builds or writable project data inside them. It conflicts with safe independent handover. **This audit did not execute the script and did not delete any bundle.**

**Fix:** never auto-delete existing UAT bundles. Make cleanup a separate, explicit command with a dry run and exact selected paths, or retain all candidates by default.

### REL-02 — P1: Build depends on previous bundle state, not pristine fixtures

If `--seed` is omitted, the script copies sample projects from the newest existing Alpha bundle. It requires a seed bundle and fails without one. Those sample projects are writable and excluded from package checksums; prior UAT edits can therefore silently become the next candidate’s “synthetic” starting state. This prevents reproducible packaging from committed source alone and can leak unintended local data into a bundle.

**Fix:** store small pristine synthetic fixture projects in a verified source-controlled fixture location or create them deterministically during packaging; hash/validate their canonical baseline before copy. Keep writable test data separate.

### REL-03 — P1: Package publication is neither atomic nor concurrency-safe

The script checks `-e "$BUNDLE"` and then `mkdir -p "$BUNDLE"` rather than reserving a unique lock/staging directory and atomically renaming a fully verified result. Two concurrent invocations for the same number/commit can race. A later failure leaves a partial final-path bundle that blocks retry.

**Fix:** acquire an atomic per-output lock, build into a unique sibling staging directory, verify all artifacts/manifest/databases/launch, then atomically rename; cleanup only the script’s exact staging path on failure.

### REL-04 — P2: No executable launch smoke test in packaging script

The script installs binaries, writes launcher/checklist/manifest, validates SQLite and checks immutable-file SHA256 values. It does not itself launch the production executable in a PTY or verify startup/quit. Handover docs report separate manual/previous PTY checks, which are not guaranteed for every generated package.

**Fix:** run a bounded isolated production PTY smoke against the exact staged bundle before atomic publication; assert version/revision provenance, startup chooser, sample open and clean exit.

### REL-05 — P2: Manifest/checksum scope is incomplete for fixture reproducibility

The manifest records the seed path, but checksums exclude mutable `data/` and `preferences/`. This is suitable for writable UAT use, but does not prove that the copied project fixtures began from a pristine known state. The source project DB integrity check is useful, not sufficient to establish fixture identity.

**Fix:** record checksums for pristine seed data in an immutable manifest section before copying; write separate integrity checks for post-UAT mutable data and make clear they are not distribution checksums.

## Documentation and handover

- `docs/BUILDING_UAT.md` correctly documents the current command and its reuse of an existing UAT bundle, but it overstates independence from prior bundles and does not warn that the default path prunes old candidates.
- `docs/DEVELOPMENT_STATUS.md` records the Linux release package, checksum, SQLite and PTY checks and labels human acceptance pending. It is a development handover, not proof for every HEAD.
- `docs/DEVELOPMENT.md` documents fmt, Clippy, workspace tests, PTY tests and privacy boundaries. It cites v2.43 as the latest addendum even though v2.46/v2.47 are checked in.
- The package uses synthetic sample projects by intent; no package was generated for this audit and no UAT data was touched.
- The author currently needs a pre-existing Alpha package/seed to create a new bundle. That is not independent reproducibility from source checkout alone.

## Release gate assessment

**Not release-ready.** A repeatable source archive build exists, but packaging safety, pristine fixtures, atomic publication, executable verification and CI enforcement are incomplete. Do not invoke default packaging or cleanup until REL-01 is corrected and the target/output collision risk is resolved. For the remediation plan, first establish a non-destructive packaging path using a separate build/output directory and synthetic fixtures.

## Environmental limits

This audit ran on Linux only. Pandoc, LuaLaTeX, Calibre, EPUBCheck and Java were installed; the RustSec advisory database was absent. Windows, macOS and BSD release builds were not performed. Private real-manuscript package/harness was not run.
