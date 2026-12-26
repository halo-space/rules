"""Candidate examples must work before the registry has either package."""

from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import Mock, patch

from cargo import Cargo
import quickstart


VERSIONS = {"halo-rules": "0.13.0", "halo-flows": "0.11.0"}


def fixture(root, name, path):
    package = f"halo-{name}"
    version = VERSIONS[package]
    dependency = ""
    if name == "flows":
        dependency = '[dependencies]\nrules = { package = "halo-rules", version = "0.13.0" }\n'
    (root / "src").mkdir(parents=True)
    (root / "Cargo.toml").write_text(
        f'[package]\nname = "{package}"\nversion = "{version}"\nedition = "2024"\n{dependency}'
    )
    (root / "src/lib.rs").write_text("pub fn local() {}\npub fn published() {}\n")
    (root / "README.md").write_text(f"""### From source
```toml
[dependencies]
{name} = {{ package = "{package}", path = "{path}" }}
```
### Run
```rust
fn main() {{ {name}::local() }}
```
### From crates.io
```toml
[dependencies]
{name} = {{ package = "{package}", version = "={version}" }}
```
### Run from crates.io
```rust
fn main() {{ {name}::published() }}
```
""")


class QuickStarts(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.rules = self.root / "rules"
        fixture(self.rules, "rules", "../rules")
        fixture(self.rules / "flows", "flows", "../rules/flows")

        self.cargo = Cargo(self.root / "build", offline=True)
        self.cargo.env["CARGO_HOME"] = str(self.root / "empty")

    def test_candidates_run_all_examples_with_empty_registry(self):
        with patch.object(self.cargo, "client", wraps=self.cargo.client) as client:
            quickstart.run(self.cargo, self.root, VERSIONS, self.rules)
        examples = [(call.args[0] / "src/main.rs").read_text() for call in client.call_args_list]
        self.assertCountEqual(examples, [
            f"fn main() {{ {name}::{method}() }}\n"
            for name in ("rules", "flows") for method in ("local", "published")
        ])

    def test_published_examples_require_registry_versions(self):
        published = Mock()
        with patch.object(quickstart, "ROOT", self.rules):
            quickstart.run(published, self.root / "published", VERSIONS)
        calls = published.client.call_args_list
        self.assertEqual(len(calls), 2)
        for name, call in zip(("rules", "flows"), calls, strict=True):
            directory, expected, source = call.args
            self.assertIsNone(source)
            self.assertNotIn("[patch", (directory / "Cargo.toml").read_text())
            self.assertEqual(expected, VERSIONS if name == "flows" else {"halo-rules": "0.13.0"})
            result = subprocess.run(
                ["cargo", "metadata", "--format-version=1"], cwd=directory, env=self.cargo.env,
                capture_output=True, text=True,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(f"halo-{name}", result.stderr)

    def test_rejects_wrong_pins_and_source_overrides(self):
        readme = (self.rules / "README.md").read_text()
        deps = quickstart.block(readme, "From crates.io", "toml")
        for invalid in (
            deps.replace("=0.13.0", "=0.12.0"),
            deps.replace("=0.13.0", "0.13.0"),
            deps.replace("halo-rules", "halo-flows"),
            deps.replace("rules =", "wrong ="),
            deps.replace(" }", ', path = "../rules" }'),
            deps.replace(" }", ', registry = "private" }'),
            deps.replace(" }", ', git = "https://example.org" }'),
            deps + "\n[patch.crates-io]\n",
            deps + "\n[replace]\n",
        ):
            with self.subTest(invalid=invalid), self.assertRaisesRegex(ValueError, "halo-rules"):
                quickstart.pin(invalid, "rules", VERSIONS)

    def test_missing_registry_example_fails_candidate(self):
        readme = self.rules / "flows/README.md"
        readme.write_text(readme.read_text().replace("### Run from crates.io", "### Missing"))
        with self.assertRaisesRegex(ValueError, "Run from crates.io"):
            quickstart.run(Mock(), self.root, VERSIONS, self.rules)
