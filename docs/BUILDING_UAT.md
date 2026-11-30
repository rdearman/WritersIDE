# Building and launching an isolated Alpha UAT bundle

From the repository root, with the desired changes committed and the local
Cargo cache available, build the next numbered Linux bundle with:

```sh
./tools/package_uat.sh
```

The script builds the committed `HEAD` from a clean Git archive using
`cargo build --offline --workspace --release`, reusing the ignored repository
`target/` build cache. It takes synthetic sample
projects from the newest existing numbered Alpha bundle, creates isolated
HOME and preference directories, writes a launcher and checklist, validates
the sample SQLite databases, and creates/checks `SHA256SUMS` for immutable
package files. Writable sample projects and preferences are excluded so normal
UAT editing does not invalidate these distribution checksums. It refuses to
overwrite an existing bundle. After a successful default packaging run it
retains the new bundle and no more than the two newest older numbered bundles.

To choose a number, source revision, sample seed or temporary output location:

```sh
./tools/package_uat.sh --number 59 --commit HEAD
./tools/package_uat.sh --number 59 --commit 0123456789abcdef --seed test-builds/alpha-uat-58-0da5bbb
./tools/package_uat.sh --number 900 --commit HEAD --output-root /tmp/wide-uat-test
```

The exact bundle path is printed by the script. Launch the isolated startup
chooser from the repository root with:

```sh
./test-builds/alpha-uat-59-COMMIT/run.sh
```

The isolated recent-project list is seeded with a disposable sample, so choose
**Resume Last Project** from the startup chooser. Use **Open Project** to choose
another bundled sample. The launcher keeps all application preferences and
project writes inside that bundle. It does not use or modify the author's
regular WIDE configuration or private regression fixtures.
