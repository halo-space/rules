#!/usr/bin/env python3
"""Exercise isolated, release-built host scenarios under a per-process watchdog."""
import argparse
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time

from load_report import SCENARIOS, check_limits, validate, violations


HERE = Path(__file__).resolve().parent
MAX_BYTES = 1024 * 1024


def unique(pairs):
    data = {}
    for key, value in pairs:
        if key in data:
            raise ValueError("duplicate JSON key")
        data[key] = value
    return data


def read(path):
    with path.open("rb") as file:
        data = file.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise ValueError(f"{path.name} exceeds {MAX_BYTES} bytes")
    return json.loads(data.decode("utf-8"), object_pairs_hook=unique)


def worker(binary, name, payload, timeout):
    # wait4 attributes RSS to this PID only. Files avoid blocked pipe writers.
    with tempfile.TemporaryFile() as source, tempfile.TemporaryFile() as output:
        source.write(payload)
        source.seek(0)
        end = time.monotonic() + timeout
        with subprocess.Popen([binary, name], stdin=source, stdout=output) as child:
            try:
                while True:
                    pid, status, usage = os.wait4(child.pid, os.WNOHANG)
                    if pid:
                        child.returncode = os.waitstatus_to_exitcode(status)
                        break
                    if time.monotonic() >= end:
                        raise TimeoutError(f"{name} watchdog expired")
                    time.sleep(0.01)
            finally:
                if child.returncode is None:
                    child.kill()
                    child.wait()
        if child.returncode:
            raise ValueError(f"{name} exited with {child.returncode}")
        output.seek(0)
        run = json.loads(output.read(65536), object_pairs_hook=unique)
        if not isinstance(run, dict) or output.read(1):
            raise ValueError(f"invalid {name} report")
        run["rss_peak_bytes"] = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
        return run


def exercise(args):
    if sys.platform not in ("darwin", "linux"):
        raise ValueError("RSS measurement requires macOS or Linux")
    if args.timeout <= 0:
        raise ValueError("timeout must be positive")
    limits = {}
    if args.limits:
        limits = read(args.limits)
        check_limits(limits)
    profile = read(args.profile)
    payload = json.dumps(profile, allow_nan=False, separators=(",", ":")).encode("utf-8")
    runs = []
    for name in SCENARIOS:
        run = worker(args.binary.resolve(), name, payload, args.timeout)
        validate(run, name, profile)
        runs.append(run)
    failures = violations(runs, limits)
    return {
        "schema": "halo-space.load.v1",
        "tool": "resource-bench/load",
        "host": {"os": platform.system(), "arch": platform.machine()},
        "measure": {"profile": "release", "clock": "monotonic_ns", "percentile": "nearest_rank",
                    "workload": profile},
        "runs": runs,
        "limits": limits,
        "violations": failures,
        "status": "failed" if failures else ("passed" if limits else "measured"),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    target = Path(os.environ.get("CARGO_TARGET_DIR", HERE / "resource-bench" / "target"))
    parser.add_argument("--binary", type=Path, default=target / "release/examples/load")
    parser.add_argument("--profile", type=Path, default=HERE / "load.json")
    parser.add_argument("--limits", type=Path, help="optional ceilings by scenario")
    parser.add_argument("--timeout", type=int, default=120, help="seconds per worker")
    args = parser.parse_args()
    try:
        report = exercise(args)
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as error:
        print(f"load exercise failed: {error}", file=sys.stderr)
        return 2
    print(json.dumps(report, sort_keys=True))
    return int(bool(report["violations"]))


if __name__ == "__main__":
    raise SystemExit(main())
