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
import rust


def run(args, versions, declared):
    with tempfile.TemporaryDirectory(prefix="halo-check-") as temp:
        directory = Path(temp).resolve()
        cargo = Cargo(directory / "clients", args.offline)
        if args.source == "published":
            return quickstart.run(cargo, directory, versions)

        rules = ROOT if args.source == "local" else None
        if args.source == "package":
            rules = package.build(directory, versions, args.offline)
            quickstart.run(cargo, directory, versions, rules)
        client = directory / "consumer"
        contract.prepare(client, versions, rules)
        cargo.client(client, versions, rules)
        compiler = rust.compare(cargo, client, declared, args.require_minimum)
        checks = contract.run(cargo, client, args.matrix)
        compiler["minimum_run"] = "passed" if compiler["comparison"] == "equal" else "not_run"
        return {
            "schema": "halo-space.contract.v2",
            "source": args.source,
            "packages": versions,
            "rust": compiler,
            "checks": checks,
            "status": "passed",
        }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", choices=("local", "package", "registry", "published", "minimum"))
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--matrix", action="store_true", help="also test other JSON feature sets")
    parser.add_argument(
        "--require-minimum", action="store_true", help="require the exact minimum Rust release"
    )
    parser.add_argument("--output", type=Path, help="write a successful contract report")
    args = parser.parse_args(argv)
    if args.source in ("minimum", "published") and (args.output or args.matrix or args.require_minimum):
        parser.error("--output, --matrix and --require-minimum require local, package or registry")

    context = args.source
    try:
        if args.output:
            args.output.unlink(missing_ok=True)
        crates = packages()
        declared = [spec["rust-version"] for spec in crates.values()]
        if args.source == "minimum":
            print(rust.minimum(declared))
            return 0
        versions = {name: spec["version"] for name, spec in crates.items()}
        context += " " + ", ".join(f"{name} {v}" for name, v in versions.items())
        report = run(args, versions, declared)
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
