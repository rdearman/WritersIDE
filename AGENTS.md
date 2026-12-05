# Repository development instructions

Preserve the approved v1.0 scope, private manuscript fixtures, user-owned UAT
projects and existing acceptance gates. Keep implementation, automated
verification and human acceptance as separate status claims.

## Tiered regression policy

Choose the smallest tier that covers the changed behavior; do not rerun the
entire workspace or production PTY suite after each bounded correction.

- **T0:** formatting, compilation and diff checks for implementation changes.
- **T1:** relevant unit and integration tests for every functional change.
- **T2:** relevant production PTY author journeys for terminal behavior.
- **T3:** complete regression for affected crates at coherent workstream
  checkpoints.
- **T4:** full workspace and production PTY regression at substantial
  integration checkpoints, before UAT packaging, and when cross-cutting changes
  justify it.
- **T5:** human acceptance against an immutable UAT package. Automated tests do
  not close a human acceptance gate.

When a full regression finds a defect, rerun the failing test and related
regressions after correction. Repeat the full suite when needed to establish a
T4 integration or release checkpoint. Select tests using changed behavior and
architectural dependencies, not issue count.

Production PTY execution is expensive. Record individual durations and slow
cases when investigating suite cost. Before increasing concurrency, establish
that processes, project directories, configuration, terminal sessions and
external resources are isolated. Compare serial, 2-, 4- and 8-worker runs where
safe, repeat parallel cases to check stability, and investigate failures or
resource leakage. Never gain speed by removing cases, assertions, diagnostics,
or coverage. Do not migrate frameworks during v1.0; framework evaluation is
tracked by issue #104 for v1.1.

The measured non-PTY workspace unit/binary suite may use four test threads in
CI. Keep the complete workspace/production-PTY release gate serial unless a
full-suite concurrency run establishes safe parallel behavior; the bounded
PTY benchmark found a load-sensitive failure at eight workers.

Keep verification commands, measured limitations and exact tested revisions in
the development docs and handover. Avoid unnecessary generated artifacts and
do not stage private or user-owned files.
