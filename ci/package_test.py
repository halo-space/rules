"""Same-version candidates must never replace the workspace library."""

import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import package


class Packaging(unittest.TestCase):
    def test_same_version_keeps_workspace_links_and_ignores_old_archives(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            repo = root / "workspace"
            target = repo / "target"
            (repo / "src").mkdir(parents=True)
            (repo / "README.md").write_text("# Fixture\n")
            (repo / "Cargo.toml").write_text(
                '[package]\nname = "fixture"\nversion = "0.1.0"\nedition = "2024"\n'
                'license = "MIT"\ndescription = "test"\nrepository = "https://example.org"\n'
            )
            source = repo / "src/lib.rs"
            source.write_text("pub fn workspace() {}\n")
            overrides = dict(
                CARGO_TARGET_DIR=str(target),
                CARGO_BUILD_TARGET_DIR=str(target),
                CARGO_BUILD_BUILD_DIR=str(target),
            )
            with (
                patch.dict(os.environ, overrides),
                patch.multiple(package, ROOT=repo, CRATES={"fixture": repo}),
            ):
                subprocess.run(["cargo", "build", "--offline", "-q"], cwd=repo, check=True)
                lib = target / "debug/libfixture.rlib"
                dep = lib.with_suffix(".d")
                stale = target / "package/fixture-0.1.0.crate"
                stale.parent.mkdir(exist_ok=True)
                stale.write_bytes(b"stale")
                before = {p: p.read_bytes() for p in (lib, dep, stale)}
                for revision in ("one", "two"):
                    source.write_text(f"pub fn {revision}() {{}}\n")
                    candidate = package.build(root / revision, {"fixture": "0.1.0"}, True)
                    self.assertEqual((candidate / "src/lib.rs").read_bytes(), source.read_bytes())
                    for path, original in before.items():
                        self.assertTrue(path.read_bytes() == original, str(path))
                    self.assertEqual(os.environ["CARGO_TARGET_DIR"], str(target))
                subprocess.run(
                    ["rustc", "--edition=2024", "--extern", f"fixture={lib}", "--emit=metadata", "-"],
                    cwd=repo, input="fn main() { fixture::workspace() }", text=True, check=True,
                )

    def test_cannot_reuse_archive_after_source_change(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            original = root / "archive"
            original.mkdir()
            (original / "Cargo.toml.orig").write_text("same")
            (original / "README.md").write_text("same")
            (original / "src").mkdir()
            (original / "src/lib.rs").write_text("old")
            crate = root / "archive.crate"
            with tarfile.open(crate, "w") as archive:
                archive.add(original, arcname=original.name)
            original.rename(root / "checkout")
            source = root / "checkout"
            (source / "Cargo.toml").write_text("same")
            (source / "src/lib.rs").write_text("new")
            with self.assertRaisesRegex(ValueError, "stale src/lib.rs"):
                package.unpack(crate, source, root / "rules")
