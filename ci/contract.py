"""Run one external consumer suite against a selected pair of packages."""

import json
import re
import shutil

from cargo import CRATES, PATCH, ROOT


CLIENT = ROOT / "ci/consumer"
AREAS = (("api", "surface"), ("json", "json"), ("errors", "api"))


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


def run(cargo, client, matrix):
    checks = []
    for name, target in AREAS:
        output = cargo.run(client, "test", "--locked", "--test", target, "--all-features", "--quiet")
        checks.append({"name": name, "target": target, "tests": count(output), "status": "passed"})
    if matrix:
        for features in ("", "ordered", "precision"):
            output = cargo.run(client, "test", "--locked", "--tests", "--features", features, "--quiet")
            count(output)
    return checks
