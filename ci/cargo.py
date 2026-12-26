"""Cargo subprocess boundaries and dependency identity checks."""

import json
import os
from pathlib import Path
import subprocess
import tomllib


ROOT = Path(__file__).resolve().parents[1]
CRATES = {"halo-rules": ROOT, "halo-flows": ROOT / "flows"}
PATCH = '\n[patch.crates-io]\nhalo-rules = { path = "../rules" }\n'
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def packages():
    return {
        name: tomllib.loads((root / "Cargo.toml").read_text())["package"]
        for name, root in CRATES.items()
    }


class Cargo:
    def __init__(self, directory, offline):
        self.target = directory / "target"
        self.env = dict(
            os.environ,
            CARGO_TARGET_DIR=str(self.target),
            CARGO_BUILD_TARGET_DIR=str(self.target),
            CARGO_BUILD_BUILD_DIR=str(directory / "build"),
            CARGO_TERM_COLOR="never",
        )
        if offline:
            self.env["CARGO_NET_OFFLINE"] = "true"

    def run(self, cwd, *args):
        result = subprocess.run(
            ["cargo", *args], cwd=cwd, env=self.env, stdout=subprocess.PIPE, text=True
        )
        if result.returncode:
            raise RuntimeError(f"cargo {' '.join(args)} failed in {cwd}\n{result.stdout}")
        return result.stdout

    def client(self, directory, expected, rules):
        data = json.loads(self.run(directory, "metadata", "--format-version=1", "--quiet"))
        if rules:
            for package in data["packages"]:
                name = package["name"]
                if name in CRATES:
                    actual = Path(package["manifest_path"]).resolve().parent
                    wanted = rules / CRATES[name].relative_to(ROOT)
                    if actual != wanted:
                        raise ValueError(f"expected {name} from {wanted}, got {actual}")
        resolved = verify(directory, expected, registry=rules is None)
        self.run(directory, "run", "--quiet", "--locked")
        return resolved


def verify(client, expected, registry):
    entries = tomllib.loads((client / "Cargo.lock").read_text())["package"]
    resolved = {}
    for entry in entries:
        name = entry["name"]
        if name not in CRATES:
            continue
        if name in resolved:
            raise ValueError(f"multiple versions or sources of {name}")
        if registry:
            if entry.get("source") != REGISTRY or not entry.get("checksum"):
                raise ValueError(f"expected {name} from crates.io")
        elif "source" in entry:
            raise ValueError(f"expected local {name}, got {entry['source']}")
        resolved[name] = entry["version"]
    if resolved.keys() != expected.keys() or any(
        version is not None and resolved[name] != version
        for name, version in expected.items()
    ):
        raise ValueError(f"expected {expected}, resolved {resolved}")
    return resolved
