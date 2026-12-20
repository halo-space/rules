"""Run the consumer contract against the exact crates.io package versions."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]


def version(path: Path) -> str:
    return tomllib.loads(path.read_text())["package"]["version"]


def main() -> None:
    rules = version(ROOT / "Cargo.toml")
    flows = version(ROOT / "flows/Cargo.toml")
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
