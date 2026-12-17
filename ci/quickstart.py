"""Run the documented clients outside the workspace (Python 3.12+)."""

import argparse
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def block(readme, heading, language):
    section = readme.partition(f"### {heading}\n")[2].partition("\n##")[0]
    body = section.partition(f"```{language}\n")[2]
    code, end, _ = body.partition("\n```")
    if not code or not end:
        raise ValueError(f"missing {language} block under README heading '{heading}'")
    return code


def run(client, readme, heading, patch=""):
    text = readme.read_text()
    deps = block(text, heading, "toml")
    source = block(text, "Run", "rust")
    (client / "src").mkdir(parents=True)
    (client / "src/main.rs").write_text(source + "\n")
    (client / "Cargo.toml").write_text(
        f"""[workspace]

[package]
name = "{client.name}"
version = "0.0.0"
edition = "2024"
publish = false

{deps}
{patch}
"""
    )
    subprocess.run(
        ["cargo", "run", "--quiet"],
        cwd=client,
        check=True,
        env=dict(os.environ, CARGO_TARGET_DIR=str(client.parent / "target")),
    )
    return tomllib.loads((client / "Cargo.lock").read_text())["package"]


def registry(tmp):
    for client, readme, expected in [
        ("rules-client", ROOT / "README.md", {"halo-rules"}),
        ("flows-client", ROOT / "flows/README.md", {"halo-rules", "halo-flows"}),
    ]:
        packages = run(tmp / client, readme, "From crates.io")
        resolved = {}
        for package in packages:
            name = package["name"]
            if name not in expected:
                continue
            if not package.get("source", "").startswith("registry+") or not package.get("checksum"):
                raise ValueError(f"expected a registry release of {name}")
            resolved[name] = package["version"]
        if resolved.keys() != expected:
            raise ValueError(f"expected {expected}, got {resolved}")
        print(f"Registry quick start passed with {resolved}")


def unpack(manifest, dest):
    package = tomllib.loads(manifest.read_text())["package"]
    name = f"{package['name']}-{package['version']}"
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    with tarfile.open(target / "package" / f"{name}.crate") as archive:
        archive.extractall(dest.parent, filter="data")
    (dest.parent / name).rename(dest)
    extra = {p.name for p in dest.iterdir() if p.is_dir()} - {
        "src", "examples", "benches", "tests"
    }
    if extra:
        raise ValueError(f"unexpected directories in {name}.crate: {sorted(extra)}")
    if (dest / "README.md").read_bytes() != (manifest.parent / "README.md").read_bytes():
        raise ValueError(f"stale README in {name}.crate, run cargo package --workspace")
    return package["name"], package["version"]


def archives(tmp):
    rules = tmp / "rules"
    flows = rules / "flows"
    rule = unpack(ROOT / "Cargo.toml", rules)
    flow = unpack(ROOT / "flows/Cargo.toml", flows)
    for source, expected, patch in [
        (rules, {rule}, ""),
        (flows, {rule, flow}, '[patch.crates-io]\nhalo-rules = { path = "../rules" }'),
    ]:
        packages = run(
            tmp / f"{source.name}-client", source / "README.md", "From source", patch
        )
        resolved = set()
        for package in packages:
            if package["name"] in {"halo-rules", "halo-flows"}:
                if "source" in package:
                    raise ValueError(f"expected an archive for {package['name']}")
                resolved.add((package["name"], package["version"]))
        if resolved != expected:
            raise ValueError(f"expected local archives {expected}, got {resolved}")
        print(f"Packaged quick start passed with {sorted(resolved)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", choices=["registry", "archives"])
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="halo-") as directory:
        check = registry if args.source == "registry" else archives
        check(Path(directory))
