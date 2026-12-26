#!/usr/bin/env python3
"""Check external consumers, or print the minimum Rust version for CI."""

import argparse
import json
from pathlib import Path
import sys
import tempfile

from cargo import ROOT, Cargo, packages
import contract
import package
import quickstart


def run(source, versions, declared, offline, matrix):
    with tempfile.TemporaryDirectory(prefix="halo-check-") as temp:
        directory = Path(temp).resolve()
        cargo = Cargo(directory / "clients", offline)
        if source == "published":
            return quickstart.run(cargo, directory)

        rust = contract.rust(declared, directory)
        rules = ROOT if source == "local" else None
        if source == "package":
            rules = package.build(directory, versions, offline)
            quickstart.run(cargo, directory, rules, versions)
        checks = contract.run(cargo, directory / "consumer", versions, rules, matrix)
        return {
            "schema": "halo-space.contract.v1",
            "source": source,
            "packages": versions,
            "rust": rust,
            "checks": checks + [{"name": "minimum_rust", "tests": 0, "status": "passed"}],
            "status": "passed",
        }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", choices=("local", "package", "registry", "published", "minimum"))
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--matrix", action="store_true", help="also test other JSON feature sets")
    parser.add_argument("--output", type=Path, help="write a successful contract report")
    args = parser.parse_args(argv)
    if args.source in ("minimum", "published") and (args.output or args.matrix):
        parser.error("--output and --matrix require local, package or registry")

    context = args.source
    try:
        if args.output:
            args.output.unlink(missing_ok=True)
        crates = packages()
        declared = [spec["rust-version"] for spec in crates.values()]
        if args.source == "minimum":
            print(contract.minimum(declared))
            return 0
        versions = {name: spec["version"] for name, spec in crates.items()}
        if args.source != "published":
            context += " " + ", ".join(f"{name} {v}" for name, v in versions.items())
        report = run(args.source, versions, declared, args.offline, args.matrix)
        encoded = json.dumps(report, sort_keys=True)
        if args.output:
            args.output.parent.mkdir(parents=True, exist_ok=True)
            args.output.write_text(encoded + "\n")
        print(encoded)
        return 0
    except (OSError, RuntimeError, ValueError) as error:
        print(f"{context} failed: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
