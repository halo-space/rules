"""Run one external consumer suite against a selected pair of packages."""

import json
import re
import shutil
import subprocess

from cargo import CRATES, PATCH, ROOT


CLIENT = ROOT / "ci/consumer"
AREAS = (("api", "surface"), ("json", "json"), ("errors", "api"))


def version(value):
    if not re.fullmatch(r"\d+\.\d+\.\d+", value):
        raise ValueError(f"expected three Rust version components, got {value}")
    return tuple(map(int, value.split(".")))


def minimum(declared):
    return max(declared, key=version)


def rust(declared, directory):
    output = subprocess.check_output(["rustc", "-V"], text=True, cwd=directory)
    running = output.split()[1].split("-")[0]
    required = minimum(declared)
    if version(running) < version(required):
        raise ValueError(f"rustc {running} is below required {required}")
    return {"declared": declared, "minimum": required, "running": running}


def prepare(client, versions, rules):
    for folder in ("src", "tests"):
        shutil.copytree(CLIENT / folder, client / folder)
    manifest = (CLIENT / "Cargo.toml").read_text()
    for name, source in CRATES.items():
        path = source.relative_to(CLIENT, walk_up=True).as_posix()
        original = f'path = "{path}"'
        if manifest.count(original) != 1:
            raise ValueError(f"missing unique {name} dependency in {CLIENT}/Cargo.toml")
        if rules:
            dest = rules / source.relative_to(ROOT)
            dep = f"path = {json.dumps(str(dest), ensure_ascii=False)}"
        else:
            dep = f'version = "={versions[name]}"'
        manifest = manifest.replace(original, dep)
    if rules and rules != ROOT:
        manifest += PATCH
    (client / "Cargo.toml").write_text(manifest)


def count(output):
    tests = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", output)))
    if not tests:
        raise ValueError("no passing consumer tests")
    return tests


def run(cargo, client, versions, rules, matrix):
    prepare(client, versions, rules)
    cargo.client(client, versions, rules)
    checks = []
    for name, target in AREAS:
        output = cargo.run(client, "test", "--locked", "--test", target, "--all-features", "--quiet")
        checks.append({"name": name, "target": target, "tests": count(output), "status": "passed"})
    if matrix:
        for features in ("", "ordered", "precision"):
            cargo.run(client, "test", "--locked", "--tests", "--features", features, "--quiet")
    return checks
