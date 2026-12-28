"""Check resolved library dependencies and independent host workspaces."""

import json
from pathlib import Path
import tempfile
import unittest

from cargo import CRATES, ROOT, Cargo


class Dependencies(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.cargo = Cargo(Path(temp.name), offline=False)

    def tree(self, *args, edges="normal,build"):
        output = self.cargo.run(
            ROOT, "tree", "--edges", edges, "--prefix", "none", "--format", "{p}", *args
        )
        return {line.split()[0] for line in output.splitlines() if line.strip()}

    def test_default_libraries(self):
        for name in CRATES:
            with self.subTest(package=name):
                packages = self.tree("-p", name)
                self.assertIn(name, packages)
                self.assertEqual(packages & {"criterion", "tokio", "pollster", "tracing"}, set())

    def test_tracing(self):
        packages = self.tree("-p", "halo-rules", "--features", "tracing")
        self.assertIn("tracing", packages)
        self.assertNotIn("tracing-attributes", packages)

    def test_benchmarks(self):
        packages = self.tree("-p", "criterion", edges="normal,build,dev")
        self.assertIn("criterion", packages)
        self.assertEqual(packages & {"plotters", "rayon"}, set())

    def test_hosts(self):
        for folder, name in [
            ("ci/consumer", "consumer"),
            ("ci/resource-bench", "resource-bench"),
            ("tools/cases", "halo-cases"),
            ("tools/table", "halo-table"),
        ]:
            with self.subTest(host=name):
                root = ROOT / folder
                data = json.loads(
                    self.cargo.run(root, "metadata", "--no-deps", "--format-version=1")
                )
                self.assertEqual(Path(data["workspace_root"]).resolve(), root)
                self.assertEqual({p["name"]: p["publish"] for p in data["packages"]}, {name: []})
