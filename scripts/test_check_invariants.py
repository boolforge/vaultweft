from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

import check_invariants as checks


class InvariantCheckerTests(unittest.TestCase):
    def setUp(self) -> None:
        checks.ERRORS.clear()

    def test_dependency_version_reads_string_and_inline_table(self) -> None:
        self.assertEqual(checks.dependency_version("1.2.3"), "1.2.3")
        self.assertEqual(checks.dependency_version({"version": "0.13.20"}), "0.13.20")
        self.assertIsNone(checks.dependency_version({"git": "https://example.invalid/repo"}))

    def test_manifest_scan_includes_target_specific_dependencies(self) -> None:
        with tempfile.TemporaryDirectory(dir=checks.ROOT) as directory:
            manifest = Path(directory) / "Cargo.toml"
            manifest.write_text(
                "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n"
                "[target.'cfg(target_os = \"android\")'.dependencies]\n"
                "bad = \"*\"\n",
                encoding="utf-8",
            )
            checks.inspect_manifest(manifest)
        self.assertTrue(any("target." in error and "wildcard" in error for error in checks.ERRORS))

    def test_normal_semver_requirement_is_not_a_wildcard(self) -> None:
        with tempfile.TemporaryDirectory(dir=checks.ROOT) as directory:
            manifest = Path(directory) / "Cargo.toml"
            manifest.write_text(
                "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n"
                "[dependencies]\nkeepass = \"0.13.20\"\n",
                encoding="utf-8",
            )
            checks.inspect_manifest(manifest)
        self.assertEqual(checks.ERRORS, [])

    def test_workflow_requires_permissions_timeout_and_immutable_actions(self) -> None:
        workflow = """name: Fixture
permissions:
  contents: read
jobs:
  check:
    runs-on: ubuntu-latest
    timeout-minutes: 5
    steps:
      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262
"""
        with tempfile.TemporaryDirectory(dir=checks.ROOT) as directory:
            path = Path(directory) / "fixture.yml"
            path.write_text(workflow, encoding="utf-8")
            checks.inspect_workflow(path)
        self.assertEqual(checks.ERRORS, [])

    def test_workflow_rejects_mutable_action_tags(self) -> None:
        workflow = """name: Fixture
permissions:
  contents: read
jobs:
  check:
    runs-on: ubuntu-latest
    timeout-minutes: 5
    steps:
      - uses: actions/checkout@v4
"""
        with tempfile.TemporaryDirectory(dir=checks.ROOT) as directory:
            path = Path(directory) / "fixture.yml"
            path.write_text(workflow, encoding="utf-8")
            checks.inspect_workflow(path)
        self.assertTrue(any("full commit SHA" in error for error in checks.ERRORS))


if __name__ == "__main__":
    unittest.main()
