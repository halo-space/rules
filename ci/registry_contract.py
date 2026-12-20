"""Run the consumer contract against the exact crates.io package versions."""

import os
import argparse
import json
from urllib.request import urlopen
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]


def version(path: Path) -> str:
    return tomllib.loads(path.read_text())["package"]["version"]


def published(name: str, version: str) -> bool:
    with urlopen(f"https://crates.io/api/v1/crates/{name}") as response:
        data = json.load(response)
    return any(item["num"] == version for item in data["versions"])


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--require",
        action="store_true",
        help="fail when the manifest versions are not published yet",
    )
    args = parser.parse_args()
    rules = version(ROOT / "Cargo.toml")
    flows = version(ROOT / "flows/Cargo.toml")
    available = published("halo-rules", rules) and published("halo-flows", flows)
    if not available:
        message = (
            f"Registry contract skipped because halo-rules {rules} or "
            f"halo-flows {flows} is not published"
        )
        if args.require:
            raise RuntimeError(message)
        print(message)
        return
    with tempfile.TemporaryDirectory(prefix="halo-registry-") as directory:
        client = Path(directory) / "consumer"
        (client / "src").mkdir(parents=True)
        (client / "src/main.rs").write_text("fn main() {}\n")
        shutil.copytree(ROOT / "ci/consumer/tests", client / "tests")
        (client / "Cargo.toml").write_text(
            f"""[package]
name = "registry-consumer"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
rules = {{ package = "halo-rules", version = "={rules}" }}
serde_json = "1"

[dev-dependencies]
flows = {{ package = "halo-flows", version = "={flows}" }}
pollster = "0.4"

[features]
ordered = ["serde_json/preserve_order"]
precision = ["serde_json/arbitrary_precision"]
"""
        )
        env = dict(os.environ, CARGO_TARGET_DIR=str(client / "target"))
        subprocess.run(
            ["cargo", "test", "--all-features"], cwd=client, env=env, check=True
        )
    print(f"Registry contract passed for halo-rules {rules} and halo-flows {flows}")


if __name__ == "__main__":
    main()
