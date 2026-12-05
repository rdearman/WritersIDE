# WIDE development guide

This guide is for contributors working on the Rust source tree. WIDE is
pre-release software; commands below describe the current repository and may
change as the application is integrated.

## Build and run

Install a stable Rust toolchain. From the repository root:

```sh
cargo build --workspace
cargo run -p writers-ide-terminal
```

To open an existing project directly:

```sh
cargo run -p writers-ide-terminal -- /path/to/project
```

Cargo may need network access to fetch dependencies the first time. Once the
dependencies are cached, `--offline` can be used for builds and tests. Normal
application use is local; optional Ollama features require an explicitly
configured local service.

## Verification

Use tiered regression rather than repeating every test after a small change.
The repository's persistent policy is in [`AGENTS.md`](../AGENTS.md).

| Tier | When to use | Typical checks |
| --- | --- | --- |
| T0 | Every implementation change | `cargo fmt --all -- --check`, affected-crate `cargo check`, `git diff --check` |
| T1 | Every functional change | Relevant unit and integration tests |
| T2 | Terminal behavior changes | Focused production PTY journey(s) covering the affected workflow |
| T3 | Coherent workstream checkpoint | Full test suite for affected crate(s) |
| T4 | Substantial integration, before UAT, or cross-cutting change | Full workspace and production PTY regression |
| T5 | UAT | Human acceptance against an immutable packaged build |

For example, a focused production journey can be run with:

```sh
cargo test -p writers-ide-terminal --test pty_smoke \
  production_pty_legacy_scenes_sidebar_is_a_numbered_focusable_outline_pane \
  --offline -- --exact --nocapture
```

The complete author-workflow and PTY suites are:

```sh
cargo test -p writers-ide-terminal --test author_workflows --offline
cargo test -p writers-ide-terminal --test pty_smoke --offline
```

The PTY suite took 2446.27 seconds for 121 passed and 1 ignored in its latest
serial run. Do not repeat that cost after bounded edits: use T2/T3 until a T4
checkpoint is justified. The ignored case requires the author's protected
local corpus. A parallel-load test failure was previously recorded, so worker
counts must only be raised after the documented isolation and repeatability
benchmark; failures must be investigated rather than hidden. Some tests bind
local sockets. If a sandbox blocks that operation, rerun the specific test with
the required local permission and report the limitation; it needs no external
service.

### PTY runtime investigation (5 December 2026)

Eight unchanged production PTY journeys were run in isolated processes with
fresh temporary projects and homes. Each mode exercised the same cases:

| Journey | 1 worker (s) | 2 workers (s) | 4 workers (s) | 8 workers (s) | repeated 4 workers (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Independent pane/reference workflow | 84.19 | 86.08 | 88.23 | 88.57 | 85.54 |
| Registered Scenes outline pane | 2.71 | 2.74 | 2.88 | 3.06 | 2.91 |
| Cross-document/external clipboard | 33.32 | 33.45 | 34.07 | 38.66 | 34.22 |
| Three-pane author journey | 118.56 | 118.59 | 120.44 | 122.31 | 118.88 |
| Remapped pane identity/recovery | 27.47 | 28.22 | 30.69 | 34.60 | 29.86 |
| Fiction creation, save and reopen | 34.33 | 34.30 | 34.56 | **failed at 25.54** | 34.58 |
| Spell-check navigation and Save Project | 12.30 | 12.36 | 12.40 | 13.78 | 12.44 |
| No-function-key author workflow | 13.62 | 13.77 | 13.95 | 14.97 | 13.81 |
| **Wave elapsed** | **326.49** | **168.56** | **120.44** | **122.31** | **118.89** |

The eight-worker failure left the fiction-creation flow in its destination
browser; rerunning that case alone passed in 34.31 seconds. Both four-worker
waves passed all eight journeys. This sample therefore supports a conservative
four-worker ceiling for this isolated set, but it does **not** establish that
the entire PTY suite is safe at four or eight workers. Keep complete release
regression serial until an explicitly scoped full-suite concurrency checkpoint
supports changing it. Do not use eight workers for routine PTY runs.

The slowest sampled cases are the three-pane journey (about 119–122 seconds)
and independent pane/reference journey (about 84–89 seconds). This is elapsed
time per test, including isolated project setup, application startup, deliberate
author input, save/reopen and persistence assertions. The harness polls using
`select` and short state-based waits; it has only two literal `time.sleep`
calls: a 50 ms child-cleanup poll and a 1 second intentionally blocking signal
probe. `read_for` waits for terminal output and returns early, rather than
sleeping through its entire requested interval. Several longer waits are
deliberate application/autosave/recovery deadlines. No safe wait reduction was
identified from this bounded sample.

`--test-threads=1` was retained for full workspace/release runs because earlier
parallel PTY runs recorded a load-sensitive navigation timeout and a mock
executable `Text file busy` error; no repository-wide environment mutation was
found in the PTY test source. The test harness itself caps active PTY cases at
four and each journey creates a unique temporary project/home. The bounded
benchmark found useful speedup through four workers, but one of eight concurrent
flows failed; broader parallelism needs a dedicated full-suite check.

The non-PTY workspace unit/binary tier was also run with the same coverage at
one and four test threads: both runs passed 1101 tests with 4 ignored. Summed
crate execution time fell from 621.5 s to 392.0 s at four threads, with no
failures. The first attempt was denied permission to bind the Ollama loopback
test socket; the same complete run passed with the required local socket
permission. Fast CI uses four threads for this tier. This is one full parallel
run, not a claim of zero flakiness; the full release suite remains serial.

For a focused production workflow, add its test name, for example:

```sh
cargo test -p writers-ide-terminal --test pty_smoke production_pty_legacy_scenes_sidebar_is_a_numbered_focusable_outline_pane --offline -- --nocapture
```

Private Scrivener tests and privacy rules are documented in
[`REAL_MANUSCRIPT_REGRESSION.md`](REAL_MANUSCRIPT_REGRESSION.md). Missing
fixtures are unavailable, not passes. For isolated numbered Alpha packages,
use [`BUILDING_UAT.md`](BUILDING_UAT.md).

### Independent verification tools

These are development-time checks, not application runtime dependencies. Their
availability and versions were checked on the development host on 25 November
2026. Installed language dictionaries are shown separately from the spell
checker version.

| Tool | Verified version | Use |
| --- | --- | --- |
| EPUBCheck | 4.2.6 | Validate EPUB packages independently of WIDE |
| Aspell | 0.60.8.1 | Spelling checks; English, French and Italian dictionaries are installed |
| Hunspell | 1.7.2 | Spelling checks; `en_GB`, `en_US`, French, Italian, German, Spanish, Portuguese and Russian dictionaries are installed |
| qpdf | 11.9.0 | Inspect PDF structure and integrity |
| Poppler (`pdftotext`, `pdfimages`, `pdfinfo`) | 24.02.0 | Inspect PDF text, images and metadata |
| SQLite CLI | 3.45.1 | Run database integrity and schema checks |
| xmllint | libxml2 2.9.14 | Inspect and validate XML documents |
| unzip | 6.00 | Inspect archives and EPUB package contents |
| cargo-audit | 0.23.0 | Check Rust dependencies against the advisory database |
| cargo-deny | 0.22.1 | Review advisories, licences, sources and dependency policy |
| cargo-machete | 0.10.1 | Find unused Cargo dependencies |
| cargo-llvm-cov | 0.9.2 | Measure Rust test coverage |

On this host `/usr/bin/epubcheck` is a launcher that cannot find its interpreter
inside the restricted development shell. The installed checker itself works
through `java -jar /usr/share/java/epubcheck.jar`; the private regression
harness detects and uses that JAR when needed. The interactive dictionary
selection should still be checked against each passage’s language metadata;
the presence of dictionary files alone does not verify WIDE’s language choice.

Availability is not the same as a successful audit. Run a tool at an appropriate
checkpoint and record its result. Do not automatically upgrade dependencies or
make any of these tools a mandatory runtime requirement.

Latest local audit checkpoint (27 November 2026): `cargo audit` loaded 1,568
RustSec advisories and reported 24 advisory instances across 645 locked
dependency records after disabling unnecessary optional codecs on WIDE's direct
`zip` 0.6.6 dependency. The production archive features needed here are Deflate
and Store; AES, bzip2, zstd and time support are no longer enabled for that
dependency. This removes the zstd decoder warnings from that path without
changing package versions. `cargo audit` still reports advisories on ZIP
versions 0.6.6, 7.4.0 and 8.6.0, plus transitive SQLite and URL advisories.
These are advisory findings, not a count of confirmed exploitable call paths:
WIDE's ZIP 0.6.6 call sites read entries and do not call archive extraction;
the active zip 8.6.0 consumer is Harper's Weirpack reader. SQLite 0.35.0 is
bundled through rusqlite and needs a deliberate compatibility decision before
upgrading. No package version was automatically upgraded. The audit reports
two unmaintained-crate notices (`bincode` and `paste`); these are not
vulnerability findings.
`cargo deny check` could not finish because locked platform-specific crate data
was unavailable from the network-restricted Cargo registry. `cargo-machete`
found two unused direct dependencies, which were removed; a repeat check passed.
`cargo llvm-cov` could not run because the `llvm-tools-preview` Rust component
was unavailable and could not be installed in this environment. These blocked
checks are not passes.

Examples:

```sh
cargo audit
cargo deny check
cargo machete
cargo llvm-cov --workspace --all-features --summary-only
sqlite3 path/to/project/story.db 'PRAGMA integrity_check;'
java -jar /usr/share/java/epubcheck.jar path/to/book.epub
aspell --lang=en_GB list < manuscript.txt
hunspell -d en_GB manuscript.txt
qpdf --check book.pdf
pdfinfo book.pdf
pdftotext book.pdf -
xmllint --noout document.xhtml
unzip -t book.epub
```

Run the real private-manuscript suite only when the local fixtures are present.
Its procedures, privacy rules and current findings are documented in the
[regression guide](REAL_MANUSCRIPT_REGRESSION.md). That suite is not a public CI
dependency; public tests use synthetic fixtures.

## Command-line tools

The workspace provides the `writers-ide` CLI for project inspection, content
operations, imports, backups and compilation. See the [CLI reference](CLI.md)
for common developer workflows. For the complete command list from the current
build, run:

```sh
cargo run -p writers-ide -- --help
```

The CLI is an engineering and automation interface. Authors should use the
terminal application’s menus and workspace controls for ordinary writing.

## Architecture and specifications

- [Software requirements addendum](software-requirements-v0.2-addendum.md)
- [Engineering Design v0.2 baseline](engineering-design-v0.2.md)
- [Latest recorded engineering addendum](engineering-design-v2.43-addendum.md)
- [WYSIWYM semantic document contract](wysiwym-contract-v0.3.md)
- [Current development handover](DEVELOPMENT_STATUS.md)

The addendum series records later decisions on top of earlier design documents;
it has not yet been consolidated into one current engineering specification.

## Workspace map

| Area | Responsibility |
| --- | --- |
| `crates/story-core` | Domain types and validation |
| `crates/story-storage` | SQLite, project files, persistence and recovery |
| `crates/story-app` | Application services and author workflows |
| `crates/story-import` | Import inventory, mapping and extraction |
| `crates/story-document` | Semantic document model and compilation |
| `apps/cli` | Command-line engineering interface |
| `apps/terminal` | Ratatui/Crossterm application |
| `tools` | Regression and development harnesses |

Keep domain behaviour independent of the terminal interface. Do not commit
private manuscript fixtures, generated publications or content-bearing reports.
