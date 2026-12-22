#!/usr/bin/env python3
"""Regression tests for durable UAT numbering and non-destructive retention."""

import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

HELPER = pathlib.Path(__file__).with_name("uat_package_state.py")
COMMIT = "0123456789abcdef0123456789abcdef01234567"
sys.path.insert(0, str(HELPER.parent))
from uat_package_state import pristine_sample_projects
from smoke_uat_bundle import configured_sample_projects


def make_package(root: pathlib.Path, number: int, sample: str) -> pathlib.Path:
    path = root / f"alpha-uat-{number}-{COMMIT[:7]}"
    (path / "data/projects/sample").mkdir(parents=True)
    (path / "preferences/config").mkdir(parents=True)
    (path / "run.sh").write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
    (path / "data/projects/sample/manuscript.md").write_text(sample, encoding="utf-8")
    (path / "preferences/config/prefs.json").write_text("{}", encoding="utf-8")
    (path / "BUILD-MANIFEST.md").write_text(
        f"# Alpha UAT {number} — build manifest\n\n"
        f"- Frozen source commit: {COMMIT}\n",
        encoding="utf-8",
    )
    checks = []
    for item in (path / "run.sh", path / "BUILD-MANIFEST.md"):
        checks.append(f"{hashlib.sha256(item.read_bytes()).hexdigest()}  ./{item.name}")
    (path / "SHA256SUMS").write_text("\n".join(checks) + "\n", encoding="utf-8")
    return path


class UatPackageStateTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.temp.name) / "test-builds"
        self.root.mkdir()
        self.state = pathlib.Path(self.temp.name) / "state" / "uat.json"
        self.env = os.environ.copy()
        self.env["WIDE_UAT_STATE_FILE"] = str(self.state)

    def tearDown(self):
        self.temp.cleanup()

    def run_tool(self, *args, success=True):
        result = subprocess.run(
            [sys.executable, str(HELPER), *args],
            text=True,
            capture_output=True,
            env=self.env,
            check=False,
        )
        if success:
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        else:
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
        return result

    def test_unquoted_checklist_heredoc_escapes_markdown_backticks(self):
        script = pathlib.Path(__file__).with_name("package_uat.sh").read_text(encoding="utf-8")
        start = script.index('cat > "$BUNDLE_STAGE/UAT-CHECKLIST.md" <<EOF')
        end = script.index("\nEOF", start + 1)
        for line_number, line in enumerate(script[start:end].splitlines(), start=1):
            self.assertFalse(
                "`" in line and "\\`" not in line,
                f"unescaped Markdown backtick in expanded UAT checklist heredoc line {line_number}: {line}",
            )

    def test_known_limitations_snapshot_is_stamped_for_the_candidate(self):
        script = pathlib.Path(__file__).with_name("package_uat.sh").read_text(encoding="utf-8")
        start = script.index('{\n  cat <<EOF\n# Alpha UAT $NUMBER — known limitations snapshot')
        end = script.index('\n} > "$BUNDLE_STAGE/KNOWN-LIMITATIONS.md"', start)
        block = script[start:end]
        self.assertIn("Frozen source commit: $RESOLVED_COMMIT", block)
        self.assertIn("Build timestamp (UTC): $PACKAGE_TIMESTAMP", block)
        self.assertIn("Full T4 workspace and production PTY regression: not run", block)
        self.assertIn("Human acceptance: pending.", block)
        self.assertIn("cat \"$WORK/source/tools/UAT_KNOWN_LIMITATIONS.md\"", block)

    def test_critical_gate_manifest_uses_measured_workflow_count_and_retains_log(self):
        script = pathlib.Path(__file__).with_name("package_uat.sh").read_text(encoding="utf-8")
        self.assertIn("CRITICAL_PTY_COUNT=$(sed -n", script)
        self.assertIn("Critical production regression gate passed ($CRITICAL_PTY_COUNT workflows).", script)
        self.assertIn('install -m 0644 "$CRITICAL_GATE_LOG" "$BUNDLE_STAGE/CRITICAL-REGRESSION-LOG.txt"', script)
        self.assertNotIn("19 exact production PTY author workflows", script)

    def test_critical_gate_failure_is_exploratory_only_with_explicit_override(self):
        script = pathlib.Path(__file__).with_name("package_uat.sh").read_text(encoding="utf-8")
        self.assertIn("--allow-critical-failure", script)
        self.assertIn('elif (( ALLOW_CRITICAL_FAILURE )); then', script)
        self.assertIn('echo "Critical production regression gate failed (exit $CRITICAL_GATE_EXIT); refusing package publication."', script)
        self.assertIn('CRITICAL_GATE_STATUS="failed"', script)
        self.assertIn('CRITICAL-REGRESSION-LOG.txt', script)

    def test_supplied_focused_checklist_is_appended_after_generated_checklist(self):
        script = pathlib.Path(__file__).with_name("package_uat.sh").read_text(encoding="utf-8")
        generated = script.index('cat > "$BUNDLE_STAGE/UAT-CHECKLIST.md" <<EOF')
        append = script.index('## Alpha $NUMBER — regression checkpoint and focused retests')
        source_checklist = script.index('CHECKLIST="$WORK/source/tools/ALPHA_${NUMBER}_UAT_CHECKLIST.md"')
        self.assertLess(generated, append)
        self.assertLess(append, source_checklist)

    def test_sample_generator_excludes_preupgrade_snapshots_and_lists_fixture_projects(self):
        generator = pathlib.Path(__file__).with_name("create_uat_samples.py")
        cli = pathlib.Path(self.temp.name) / "fake-cli"
        cli.write_text(
            "#!/usr/bin/env python3\n"
            "import pathlib, sys\n"
            "args = sys.argv[1:]\n"
            "if args[0] == 'create-kind':\n"
            " p = pathlib.Path(args[1]); p.mkdir(parents=True); "
            "(p/'project.toml').write_text('title = \\\"sample\\\"\\n'); "
            "(p.parent/'cli-note.txt').write_text('auxiliary'); "
            "[(p.parent/f'.{p.name}.pre-upgrade-{i}').mkdir() or "
            "(p.parent/f'.{p.name}.pre-upgrade-{i}'/'project.toml').write_text('old') "
            "for i in range(3)]\n"
            "elif args[0] == 'chapter': print('chapter-id')\n"
            "elif args[0] == 'scene': print('scene-id')\n"
            "elif args[0] == 'content': print('content-id')\n",
            encoding="utf-8",
        )
        cli.chmod(0o755)
        output = pathlib.Path(self.temp.name) / "samples"
        result = subprocess.run(
            [sys.executable, str(generator), "--cli", str(cli), "--output", str(output)],
            text=True, capture_output=True, check=False,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("Generated two synthetic sample projects", result.stdout)
        projects = sorted(p.name for p in output.iterdir() if (p / "project.toml").is_file())
        self.assertEqual(projects, [
            ".A Field Guide to Tidal Gardens.pre-upgrade-0",
            ".A Field Guide to Tidal Gardens.pre-upgrade-1",
            ".A Field Guide to Tidal Gardens.pre-upgrade-2",
            ".The Lantern at Low Tide.pre-upgrade-0",
            ".The Lantern at Low Tide.pre-upgrade-1",
            ".The Lantern at Low Tide.pre-upgrade-2",
            "A Field Guide to Tidal Gardens",
            "The Lantern at Low Tide",
        ])
        selected = json.loads((output / ".wide-uat-projects.json").read_text(encoding="utf-8"))
        self.assertEqual(selected, ["The Lantern at Low Tide", "A Field Guide to Tidal Gardens"])

    def test_bundle_smoke_selects_named_samples_not_preupgrade_snapshots(self):
        bundle = pathlib.Path(self.temp.name) / "bundle"
        projects = bundle / "data/projects"
        projects.mkdir(parents=True)
        names = ["The Lantern at Low Tide", "A Field Guide to Tidal Gardens"]
        samples = {str(index): {"directory": name} for index, name in enumerate(names)}
        for name in (*names, ".A Field Guide to Tidal Gardens.pre-upgrade-v72-test"):
            project = projects / name
            project.mkdir()
            (project / "project.toml").write_text("title = \\\"sample\\\"\\n", encoding="utf-8")
        selected = configured_sample_projects(bundle, samples)
        self.assertEqual([project.name for project in selected], names)

    def test_fixture_samples_are_classified_only_when_unmodified(self):
        projects = pathlib.Path(__file__).resolve().parents[1] / "test-builds/alpha-uat-107-3b6cd83/data/projects"
        if not projects.is_dir():
            self.skipTest(
                "Alpha 107 was retired by managed package retention; fresh sample projects "
                "are checked during packaging smoke verification"
            )
        self.assertTrue(pristine_sample_projects(projects))
        altered = pathlib.Path(self.temp.name) / "altered-projects"
        shutil.copytree(projects, altered)
        manuscript = next(altered.glob("The Lantern*/manuscript/*.md"))
        manuscript.write_text(manuscript.read_text(encoding="utf-8") + "Author addition.\n", encoding="utf-8")
        self.assertFalse(pristine_sample_projects(altered))

    def test_current_test_reference_requires_verified_package_and_preserves_real_directory(self):
        package = make_package(self.root, 1, "sample")
        self.record(package)
        current = self.root / "current-test"
        current.mkdir()
        (current / "author.txt").write_text("keep", encoding="utf-8")
        self.run_tool("point-current", "--root", str(self.root), "--name", package.name, success=False)
        self.assertEqual((current / "author.txt").read_text(encoding="utf-8"), "keep")
        (current / "author.txt").unlink()
        current.rmdir()
        self.run_tool("point-current", "--root", str(self.root), "--name", package.name)
        self.assertTrue(current.is_symlink())
        self.assertEqual(current.resolve(), package.resolve())

    def record(self, package):
        self.run_tool(
            "record", "--root", str(self.root), "--name", package.name,
            "--timestamp", "2026-12-06T12:00:00Z",
        )

    def test_version_counter_survives_package_deletion(self):
        package = make_package(self.root, 40, "disposable sample")
        self.record(package)
        package.rename(self.root / "removed-after-retention")
        shutil.rmtree(self.root / "removed-after-retention")
        result = self.run_tool("next", "--root", str(self.root))
        self.assertEqual(result.stdout.strip(), "41")

    def test_retention_preserves_mutable_data_and_ignores_unrelated_paths(self):
        packages = [make_package(self.root, number, f"author data {number}")
                    for number in range(1, 5)]
        project = packages[0] / "data/projects/sample"
        (project / "story.db-wal").write_bytes(b"committed wal data")
        (project / "story.db-shm").write_bytes(b"disposable shared memory")
        disposable_project_cache = packages[0] / "data/projects/.cache"
        disposable_project_cache.mkdir(parents=True)
        (disposable_project_cache / "cache.bin").write_bytes(b"reproducible cache")
        disposable_office_cache = packages[0] / "preferences/config/libreoffice/cache"
        disposable_office_cache.mkdir(parents=True)
        (disposable_office_cache / "cache.bin").write_bytes(b"reproducible cache")
        unrelated = self.root / "current-test"
        unrelated.mkdir()
        (unrelated / "valuable.txt").write_text("keep", encoding="utf-8")
        for package in packages:
            self.record(package)
        self.run_tool("retain", "--root", str(self.root), "--keep", "3")
        self.assertFalse(packages[0].exists())
        self.assertEqual(
            (self.root / "preserved-uat-data" / packages[0].name
             / "data/projects/sample/manuscript.md").read_text(encoding="utf-8"),
            "author data 1",
        )
        preserved_data = self.root / "preserved-uat-data" / packages[0].name / "data"
        self.assertEqual(
            (preserved_data / "projects/sample/story.db-wal").read_bytes(),
            b"committed wal data",
        )
        self.assertFalse((preserved_data / "projects/sample/story.db-shm").exists())
        self.assertFalse((preserved_data / "projects/.cache").exists())
        self.assertFalse(
            (self.root / "preserved-uat-data" / packages[0].name / "preferences/config/libreoffice").exists()
        )
        self.assertTrue(all(package.is_dir() for package in packages[1:]))
        self.assertEqual((unrelated / "valuable.txt").read_text(encoding="utf-8"), "keep")

    def test_retention_keeps_mismatched_preserved_copy_and_snapshots_current_package_data(self):
        packages = [make_package(self.root, number, f"author data {number}")
                    for number in range(1, 5)]
        for package in packages:
            self.record(package)
        preserved = self.root / "preserved-uat-data" / packages[0].name
        (preserved / "data").mkdir(parents=True)
        (preserved / "data" / "unique.txt").write_text("existing author copy", encoding="utf-8")
        (preserved / "PRESERVED-SHA256.json").write_text(
            json.dumps({"data": []}), encoding="utf-8"
        )

        result = self.run_tool("retain", "--root", str(self.root), "--keep", "3")

        self.assertFalse(result.stderr)
        self.assertFalse(packages[0].exists(), "source may be removed only after its current data is preserved")
        self.assertEqual(
            (preserved / "data" / "unique.txt").read_text(encoding="utf-8"),
            "existing author copy",
        )
        snapshots = list((self.root / "preserved-uat-data").glob(f"{packages[0].name}-snapshot-*"))
        self.assertEqual(len(snapshots), 1)
        snapshot = snapshots[0]
        self.assertEqual(
            (snapshot / "data/projects/sample/manuscript.md").read_text(encoding="utf-8"),
            "author data 1",
        )
        record = json.loads((snapshot / "PRESERVED-SHA256.json").read_text(encoding="utf-8"))
        self.assertEqual(record["data"], [[
            "projects/sample/manuscript.md", hashlib.sha256(b"author data 1").hexdigest()
        ]])
        self.assertTrue(all(package.is_dir() for package in packages[1:]))

    def test_retention_defers_package_currently_used_by_another_process(self):
        packages = [make_package(self.root, number, f"data {number}")
                    for number in range(1, 5)]
        for package in packages:
            self.record(package)
        holder = subprocess.Popen(
            [sys.executable, "-c", "import time; time.sleep(30)", str(packages[0])],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        try:
            result = self.run_tool("retain", "--root", str(self.root), "--keep", "3")
            self.assertIn("Deferred UAT cleanup", result.stderr)
            self.assertTrue(packages[0].is_dir())
        finally:
            holder.terminate()
            holder.wait(timeout=5)

    def test_retention_defers_managed_symlink_without_following_or_deleting_target(self):
        packages = [make_package(self.root, number, f"data {number}")
                    for number in range(1, 4)]
        for package in packages:
            self.record(package)
        outside = pathlib.Path(self.temp.name) / "outside-project"
        outside.mkdir()
        (outside / "manuscript.md").write_text("author manuscript", encoding="utf-8")
        symlink_name = f"alpha-uat-4-{COMMIT[:7]}"
        (self.root / symlink_name).symlink_to(outside, target_is_directory=True)
        state = json.loads(self.state.read_text(encoding="utf-8"))
        state["outputs"][str(self.root)]["managed_packages"].append(symlink_name)
        self.state.write_text(json.dumps(state), encoding="utf-8")

        result = self.run_tool("retain", "--root", str(self.root), "--keep", "3")
        self.assertIn("Deferred UAT cleanup", result.stderr)
        self.assertTrue((self.root / symlink_name).is_symlink())
        self.assertEqual((outside / "manuscript.md").read_text(encoding="utf-8"), "author manuscript")
        self.assertTrue(all(package.is_dir() for package in packages))

    def test_retention_defers_stale_missing_registry_entry(self):
        packages = [make_package(self.root, number, f"data {number}")
                    for number in range(1, 5)]
        for package in packages:
            self.record(package)
        missing_name = f"alpha-uat-5-{COMMIT[:7]}"
        state = json.loads(self.state.read_text(encoding="utf-8"))
        state["outputs"][str(self.root)]["managed_packages"].append(missing_name)
        self.state.write_text(json.dumps(state), encoding="utf-8")

        result = self.run_tool("retain", "--root", str(self.root), "--keep", "3")
        self.assertIn("registered path is missing", result.stderr)
        self.assertFalse(packages[0].exists())
        self.assertTrue(all(package.is_dir() for package in packages[1:]))
        self.assertIn(missing_name, json.loads(self.state.read_text(encoding="utf-8"))["outputs"][str(self.root)]["managed_packages"])

    def test_retention_defers_registered_incomplete_bundle(self):
        packages = [make_package(self.root, number, f"data {number}")
                    for number in range(1, 5)]
        for package in packages:
            self.record(package)
        incomplete = self.root / f"alpha-uat-5-{COMMIT[:7]}"
        incomplete.mkdir()
        (incomplete / "author-data.txt").write_text("preserve", encoding="utf-8")
        state = json.loads(self.state.read_text(encoding="utf-8"))
        state["outputs"][str(self.root)]["managed_packages"].append(incomplete.name)
        self.state.write_text(json.dumps(state), encoding="utf-8")

        result = self.run_tool("retain", "--root", str(self.root), "--keep", "3")
        self.assertIn("incomplete bundle; left untouched", result.stderr)
        self.assertTrue(incomplete.is_dir())
        self.assertEqual((incomplete / "author-data.txt").read_text(encoding="utf-8"), "preserve")
        self.assertFalse(packages[0].exists())
        self.assertTrue(all(package.is_dir() for package in packages[1:]))
        listing = self.run_tool("list", "--root", str(self.root))
        self.assertIn(f"{incomplete.name} [unmanaged/preserved]", listing.stdout)

    def test_retention_removes_only_recognized_obsolete_cache_only_bundle(self):
        packages = [make_package(self.root, number, f"sample {number}") for number in range(2, 6)]
        for package in packages:
            self.record(package)
        stale = self.root / f"alpha-uat-1-{COMMIT[:7]}"
        cache = stale / "preferences/config/libreoffice/4/user/cache"
        cache.mkdir(parents=True)
        (cache / "generated.bin").write_bytes(b"disposable cache")
        self.run_tool("retain", "--root", str(self.root), "--keep", "3")
        self.assertFalse(stale.exists())
        self.assertTrue(all(package.is_dir() for package in packages[2:]))

    def test_retention_leaves_unverified_old_manuscript_directory_untouched(self):
        packages = [make_package(self.root, number, f"sample {number}") for number in range(2, 6)]
        for package in packages:
            self.record(package)
        stale = self.root / f"alpha-uat-1-{COMMIT[:7]}"
        manuscript = stale / "data/projects/book"
        manuscript.mkdir(parents=True)
        (manuscript / "manuscript.md").write_text("keep this", encoding="utf-8")
        result = self.run_tool("retain", "--root", str(self.root), "--keep", "3")
        self.assertIn("unverified author data; left untouched", result.stderr)
        self.assertEqual((manuscript / "manuscript.md").read_text(encoding="utf-8"), "keep this")

    def test_corrupt_package_aborts_retention_without_deleting_any_bundle(self):
        packages = [make_package(self.root, number, f"data {number}")
                    for number in range(1, 5)]
        for package in packages:
            self.record(package)
        (packages[0] / "run.sh").write_text("corrupted\n", encoding="utf-8")
        self.run_tool("retain", "--root", str(self.root), "--keep", "3", success=False)
        self.assertTrue(all(package.is_dir() for package in packages))

    def test_package_build_failure_does_not_publish_or_advance_counter(self):
        package = make_package(self.root, 1, "previous author data")
        self.record(package)
        before = (package / "data/projects/sample/manuscript.md").read_bytes()
        fakebin = pathlib.Path(self.temp.name) / "fakebin"
        fakebin.mkdir()
        fake_cargo = fakebin / "cargo"
        fake_cargo.write_text("#!/bin/sh\necho simulated build failure >&2\nexit 42\n", encoding="utf-8")
        fake_cargo.chmod(0o755)
        env = self.env.copy()
        env["PATH"] = f"{fakebin}:/usr/bin:/bin"
        failed = subprocess.run(
            [str(pathlib.Path(__file__).with_name("package_uat.sh")),
             "--commit", "HEAD", "--output-root", str(self.root)],
            cwd=HELPER.parent.parent,
            text=True,
            capture_output=True,
            env=env,
            check=False,
        )
        self.assertNotEqual(failed.returncode, 0)
        self.assertIn("simulated build failure", failed.stderr)
        self.assertEqual((package / "data/projects/sample/manuscript.md").read_bytes(), before)
        self.assertFalse(any(self.root.glob("alpha-uat-2-*")))
        self.assertFalse(any(self.root.glob(".alpha-uat-2-*.staging.*")))
        self.assertEqual(self.run_tool("next", "--root", str(self.root)).stdout.strip(), "2")

    def test_symlinked_package_content_is_rejected(self):
        package = make_package(self.root, 1, "keep")
        target = pathlib.Path(self.temp.name) / "outside"
        target.write_text("outside", encoding="utf-8")
        (package / "data/projects/sample/linked").symlink_to(target)
        result = self.run_tool(
            "record", "--root", str(self.root), "--name", package.name,
            "--timestamp", "2026-12-06T12:00:00Z", success=False,
        )
        self.assertIn("symbolic link", result.stderr)
        self.assertTrue(target.exists())


if __name__ == "__main__":
    unittest.main()
