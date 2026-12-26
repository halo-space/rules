#!/usr/bin/env python3
"""Run the host-side resource benchmark and add child-process RSS."""

from __future__ import annotations

import argparse
import json
import os
import platform
import resource
import subprocess
import sys
from pathlib import Path


SCHEMA = "halo-space.resource.v1"
RUNS = {"rule", "flow"}


def _integer(value: object, path: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        raise ValueError(f"{path} must be a non-negative integer")
    return value


def validate_report(report: object) -> None:
    if not isinstance(report, dict):
        raise ValueError("report must be an object")
    if report.get("schema") != SCHEMA:
        raise ValueError("report.schema is unsupported")
    if report.get("tool") != "halo-space-resource-bench-v1":
        raise ValueError("report.tool is unsupported")

    measure = report.get("measure")
    if not isinstance(measure, dict):
        raise ValueError("report.measure must be an object")
    if measure.get("profile") != "release":
        raise ValueError("report.measure.profile must be release")
    if measure.get("clock") != "monotonic_ns":
        raise ValueError("report.measure.clock must be monotonic_ns")
    warmups = _integer(measure.get("warmups"), "report.measure.warmups")
    samples = _integer(measure.get("samples"), "report.measure.samples")
    if warmups == 0 or samples == 0:
        raise ValueError("report.measure warmups and samples must be positive")

    runs = report.get("runs")
    if not isinstance(runs, list) or {run.get("name") for run in runs if isinstance(run, dict)} != RUNS:
        raise ValueError("report.runs must contain exactly rule and flow")
    if len(runs) != len(RUNS):
        raise ValueError("report.runs contains duplicate or unknown entries")
    for index, run in enumerate(runs):
        prefix = f"report.runs[{index}]"
        if not isinstance(run, dict):
            raise ValueError(f"{prefix} must be an object")
        if run.get("name") not in RUNS:
            raise ValueError(f"{prefix}.name is unsupported")
        if _integer(run.get("samples"), f"{prefix}.samples") != samples:
            raise ValueError(f"{prefix}.samples must match report.measure.samples")

        workload = run.get("workload")
        if not isinstance(workload, dict) or workload.get("unit") not in {"facts", "messages"}:
            raise ValueError(f"{prefix}.workload is invalid")
        expected_unit = "facts" if run["name"] == "rule" else "messages"
        if workload.get("unit") != expected_unit:
            raise ValueError(f"{prefix}.workload.unit does not match run name")
        _integer(workload.get("items"), f"{prefix}.workload.items")
        if _integer(workload.get("width"), f"{prefix}.workload.width") == 0:
            raise ValueError(f"{prefix}.workload.width must be positive")

        latency = run.get("latency_ns")
        if not isinstance(latency, dict):
            raise ValueError(f"{prefix}.latency_ns must be an object")
        values = [_integer(latency.get(key), f"{prefix}.latency_ns.{key}") for key in ("p50", "p95", "p99")]
        if values != sorted(values):
            raise ValueError(f"{prefix}.latency_ns percentiles must be ordered")

        alloc = run.get("alloc")
        if not isinstance(alloc, dict):
            raise ValueError(f"{prefix}.alloc must be an object")
        for key in ("calls", "frees", "peak_bytes"):
            _integer(alloc.get(key), f"{prefix}.alloc.{key}")


def main() -> int:
    root = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--binary",
        type=Path,
        default=root / "ci" / "resource-bench" / "target" / "release" / "resource-bench",
        help="already-built resource-bench binary",
    )
    args = parser.parse_args()
    binary = args.binary if args.binary.is_absolute() else root / args.binary
    if not binary.is_file():
        parser.error(f"benchmark binary does not exist: {binary}")

    completed = subprocess.run(
        [str(binary)],
        cwd=root,
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "RUST_BACKTRACE": "1"},
    )
    if completed.returncode:
        sys.stderr.write(completed.stderr)
        return completed.returncode

    report = None
    for line in reversed(completed.stdout.splitlines()):
        try:
            report = json.loads(line)
            break
        except json.JSONDecodeError:
            continue
    if report is None:
        sys.stderr.write(completed.stdout)
        raise RuntimeError("resource benchmark did not emit JSON")

    try:
        validate_report(report)
    except ValueError as error:
        sys.stderr.write(f"invalid resource report: {error}\n")
        return 2

    rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    if sys.platform == "darwin":
        rss_bytes = int(rss)
    else:
        rss_bytes = int(rss) * 1024
    report["host"] = {
        "os": platform.system(),
        "arch": platform.machine(),
        "rss_peak_bytes": rss_bytes,
        "binary": str(binary),
    }
    print(json.dumps(report, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
