"""Measure complete halo-cases comparisons with fixed logical binding counts."""

import argparse
import json
import os
from pathlib import Path
from statistics import median
import subprocess
import sys
import tempfile
import time


def fixture(directory, width, hits, trailing, extra):
    patterns = [{"type": "Root", "as": f"p{i}"} for i in range(width - 1)]
    patterns.insert(width - 1 - trailing, {"type": "Tail", "as": "a"})
    rules = [{"id": "wide", "when": patterns, "then": []}]
    if extra:
        rules.append({"id": "extra", "when": [{"type": "Root", "as": "r"}], "then": []})
    plan = {"schemaVersion": "1.0", "id": "wide", "policy": "first", "rules": rules}
    facts = [{"type": "Root", "id": "p", "data": {}}]
    facts.extend({"type": "Tail", "id": f"t{i}", "data": {}} for i in range(hits))
    source, suite = directory / "rules.json", directory / "cases.json"
    source.write_text(json.dumps(plan))
    suite.write_text(json.dumps({"cases": [{"name": "wide", "facts": facts}]}))
    return [source, source, suite]


def measure(binary, files):
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        start = time.perf_counter_ns()
        with subprocess.Popen([binary, "compare", *files], stdout=out, stderr=err) as child:
            _, status, usage = os.wait4(child.pid, 0)
            elapsed = time.perf_counter_ns() - start
            child.returncode = os.waitstatus_to_exitcode(status)
        out.seek(0)
        err.seek(0)
        result = child.returncode, out.read(), err.read()
    rss = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
    return result, rss, elapsed


def check(result, hits, extra):
    code, output, error = result
    if extra:
        message = b"wide (old): comparison exceeds 1000000 binding entries per batch\n"
        if result != (2, b"", message):
            raise ValueError("expected a binding limit failure with no report")
        return
    summary = {"hits": hits, "selected": 1, "actions": 0}
    case = {"name": "wide", "before": summary, "after": summary, "diffs": [], "truncated": False}
    if code or error or json.loads(output) != {"changed": 0, "unchanged": 1, "cases": [case]}:
        raise ValueError(f"unexpected comparison result: {result!r}")


def compare(directory, binaries, width, hits, trailing=0, extra=False):
    files = fixture(directory, width, hits, trailing, extra)
    expected, _, _ = measure(binaries[0], files)
    check(expected, hits, extra)
    for binary in binaries[1:]:
        if measure(binary, files)[0] != expected:
            raise ValueError(f"warmup output differs for {binary}")
    samples = [[] for _ in binaries]
    order = list(enumerate(binaries))
    for _ in range(32 if width == 1 else 8):
        for index, binary in order:
            result, rss, elapsed = measure(binary, files)
            if result != expected:
                raise ValueError(f"replay output differs for {binary}")
            samples[index].append((rss, elapsed))
        order.reverse()
    for binary, rows in zip(binaries, samples):
        rss, elapsed = map(median, zip(*rows))
        print(width, hits, trailing, width * hits + int(extra), binary, int(rss), int(elapsed), sep="\t")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="release halo-cases executable")
    parser.add_argument("candidate", type=Path, nargs="?", help="second executable for paired comparison")
    args = parser.parse_args()
    if sys.platform not in ("darwin", "linux"):
        parser.error("peak RSS units are defined here for macOS and Linux only")
    binaries = [p.resolve() for p in (args.binary, args.candidate) if p]
    print("width\twide_hits\ttrailing\tentries\tbinary\trss_bytes\telapsed_ns")
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        for width in (1, 16, 64, 256):
            compare(root, binaries, width, 1000)
        compare(root, binaries, 256, 1000, trailing=2)
        compare(root, binaries, 256, 1000, trailing=255)
        compare(root, binaries, 250, 4000)
        compare(root, binaries, 250, 4000, extra=True)


if __name__ == "__main__":
    main()
