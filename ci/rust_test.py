"""Check the Rust evidence emitted by each external contract source."""

from contextlib import redirect_stderr, redirect_stdout
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from cargo import Cargo
import check
import rust


PACKAGES = {
    "halo-rules": {"version": "0.1.0", "rust-version": "1.100.0"},
    "halo-flows": {"version": "0.2.0", "rust-version": "1.99.0"},
}


class Rust(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.output = self.root / "report.json"
        self.enterContext(patch.object(check, "packages", return_value=PACKAGES))
        self.enterContext(patch.object(Cargo, "client"))
        self.enterContext(patch("package.build", return_value=self.root / "rules"))
        self.enterContext(patch("quickstart.run"))

    def test_minimum_is_a_numeric_manifest_query(self):
        stdout = io.StringIO()
        with patch.object(Cargo, "run") as run, redirect_stdout(stdout):
            self.assertEqual(check.main(["minimum"]), 0)
        run.assert_not_called()
        self.assertEqual(stdout.getvalue(), "1.100.0\n")
        self.assertEqual(rust.minimum(["1.99.0", "1.100.0"]), "1.100.0")
        with self.assertRaises(ValueError):
            rust.minimum(["1.100.0", "1.97"])

    def report(self, release, *flags, source="local", failure=None, error=None):
        self.output.write_text('{"status":"passed"}')
        stdout, stderr = io.StringIO(), io.StringIO()
        calls = []

        def execute(directory, *args):
            calls.append((directory, args))
            if args[0] == "rustc":
                self.assertEqual(args[-2:], ("--", "--version"))
                return f"rustc {release} (build date)\n"
            if failure and ("--tests" in args or ("api" in args and "--matrix" not in flags)):
                if isinstance(failure, Exception):
                    raise failure
                return failure
            return "test result: ok. 2 passed"

        with (
            patch.object(Cargo, "run", side_effect=execute),
            redirect_stdout(stdout), redirect_stderr(stderr),
        ):
            status = check.main([source, "--offline", "--output", str(self.output), *flags])
        if error:
            self.assertEqual(status, 1)
            self.assertIn(error, stderr.getvalue())
            self.assertFalse(self.output.exists())
            self.assertFalse(stdout.getvalue())
            return None
        self.assertEqual(status, 0, stderr.getvalue())
        report = json.loads(self.output.read_text())
        self.assertEqual(report, json.loads(stdout.getvalue()))
        self.assertEqual(len({directory for directory, _ in calls}), 1)
        self.assertEqual(sum(args[0] == "rustc" for _, args in calls), 1)
        self.assertEqual(report["source"], source)
        self.assertEqual(report["schema"], "halo-space.contract.v2")
        self.assertEqual(report["status"], "passed")
        self.assertEqual([c["name"] for c in report["checks"]], ["api", "json", "errors"])
        self.assertEqual([c["tests"] for c in report["checks"]], [2, 2, 2])
        return report["rust"]

    def test_newer_compiler_is_not_minimum_evidence(self):
        for source in ("local", "package", "registry"):
            with self.subTest(source=source):
                self.assertEqual(self.report("1.101.0", source=source), {
                    "declared": ["1.100.0", "1.99.0"], "minimum": "1.100.0",
                    "running": "1.101.0", "comparison": "above", "minimum_run": "not_run",
                })

    def test_only_a_successful_exact_run_is_evidence(self):
        for flags in ([], ["--require-minimum"]):
            result = self.report("1.100.0", *flags)
            self.assertEqual(result["comparison"], "equal")
            self.assertEqual(result["minimum_run"], "passed")
        for flags in ([], ["--matrix"]):
            self.report("1.100.0", *flags, failure="test result: ok. 0 passed", error="no passing")
        self.report("1.100.0", failure=RuntimeError("suite failed"), error="suite failed")

    def test_prerelease_never_becomes_an_exact_match(self):
        self.report("1.100.0-nightly", error="expected exact rustc")
        result = self.report("1.101.0-nightly")
        self.assertEqual(result["running"], "1.101.0-nightly")
        self.assertEqual(result["minimum_run"], "not_run")

    def test_mismatch_or_invalid_version_removes_old_success(self):
        for release in ("1.101.0", "1.100.0-nightly", "1.100.0-beta.1"):
            self.report(release, "--require-minimum", error=f"expected exact rustc 1.100.0, got {release}")
        self.report("1.99.0", error="below required")
        self.report("unknown", error="unrecognized rustc release")
