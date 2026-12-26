"""Contract orchestration, feature selection and source checks."""

from contextlib import redirect_stderr, redirect_stdout
import io
import json
import os
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import Mock, patch

from cargo import Cargo, REGISTRY, verify
import check
import contract


class Contracts(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()

    def test_empty_tests_cannot_succeed(self):
        for output in ("", "test result: ok. 0 passed"):
            with self.assertRaises(ValueError):
                contract.count(output)

    def test_registry_failure_removes_old_success(self):
        output = self.root / "report.json"
        output.write_text('{"status":"passed"}')
        stdout, stderr = io.StringIO(), io.StringIO()
        with (
            patch.object(Cargo, "run", side_effect=RuntimeError("resolution failed")),
            redirect_stdout(stdout), redirect_stderr(stderr),
        ):
            status = check.main(["registry", "--offline", "--output", str(output)])
        self.assertEqual(status, 1)
        self.assertFalse(output.exists())
        self.assertFalse(stdout.getvalue())
        for name, spec in check.packages().items():
            self.assertIn(f"{name} {spec['version']}", stderr.getvalue())

    def test_bad_example_stops_the_candidate_report(self):
        output = self.root / "report.json"
        output.write_text('{"status":"passed"}')
        archive = self.root / "rules"
        versions = {name: spec["version"] for name, spec in check.packages().items()}
        stderr = io.StringIO()
        with (
            patch("package.build", return_value=archive),
            patch("quickstart.run", side_effect=RuntimeError("broken example")) as examples,
            patch.object(contract, "prepare") as prepare,
            redirect_stderr(stderr),
        ):
            status = check.main(["package", "--offline", "--output", str(output)])
        self.assertEqual(status, 1)
        self.assertIn("broken example", stderr.getvalue())
        self.assertFalse(output.exists())
        self.assertEqual(examples.call_args.args[2:], (versions, archive))
        prepare.assert_not_called()

    def test_lock_requires_exact_source_version_and_checksum(self):
        local = '[[package]]\nname = "halo-rules"\nversion = "0.1.0"\n'
        registry = local + f'source = "{REGISTRY}"\n'
        valid = registry + 'checksum = "fixture"\n'
        expected = {"halo-rules": "0.1.0"}
        lock = self.root / "Cargo.lock"
        for text in (local, registry, valid + local, valid.replace("0.1.0", "0.2.0")):
            lock.write_text(text)
            with self.assertRaises(ValueError):
                verify(self.root, expected, registry=True)
        lock.write_text(valid)
        self.assertEqual(verify(self.root, expected, registry=True), expected)
        with self.assertRaises(ValueError):
            verify(self.root, expected, registry=False)

    def test_matching_version_from_another_directory_is_rejected(self):
        cargo = Cargo(self.root / "clients", offline=True)
        manifest = self.root / "old/rules/Cargo.toml"
        found = {"name": "halo-rules", "version": "0.1.0", "manifest_path": str(manifest)}
        metadata = json.dumps({"packages": [found]})
        with patch.object(cargo, "run", return_value=metadata):
            with self.assertRaisesRegex(ValueError, "expected halo-rules from"):
                cargo.client(self.root, {"halo-rules": "0.1.0"}, self.root / "rules")

    def test_registry_manifest_only_uses_exact_versions(self):
        versions = {"halo-rules": "0.1.0", "halo-flows": "0.2.0"}
        contract.prepare(self.root, versions, None)
        manifest = tomllib.loads((self.root / "Cargo.toml").read_text())
        self.assertNotIn("patch", manifest)
        for group, lib in (("dependencies", "rules"), ("dev-dependencies", "flows")):
            name = f"halo-{lib}"
            self.assertEqual(
                manifest[group][lib], {"package": name, "version": "=" + versions[name]}
            )

    def test_matrix_never_repeats_full_features(self):
        cargo = Mock()
        cargo.run.return_value = "test result: ok. 1 passed"
        checks = contract.run(cargo, self.root, True)
        self.assertEqual([c["name"] for c in checks], ["api", "json", "errors"])
        commands = [c.args for c in cargo.run.call_args_list]
        self.assertEqual(sum("--all-features" in cmd for cmd in commands), 3)
        self.assertEqual(
            [cmd[cmd.index("--features") + 1] for cmd in commands if "--features" in cmd],
            ["", "ordered", "precision"],
        )

    def test_build_paths_are_private_even_with_relative_overrides(self):
        keys = ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR")
        with patch.dict(os.environ, dict.fromkeys(keys, "../target")):
            for stage in ("pack", "clients"):
                cargo = Cargo(self.root / stage, offline=True)
                for key in keys:
                    self.assertEqual(Path(cargo.env[key]).parent, self.root / stage)
                    self.assertEqual(os.environ[key], "../target")
