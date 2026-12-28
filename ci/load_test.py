"""Check accounting, watchdogs and the host's optional acceptance limits."""

import json
from pathlib import Path
import sys
import tempfile
import unittest

from load import read, worker
from load_report import check_limits, validate, violations

PROFILE = {"rounds": 2, "width": 2, "queue": 1, "max_hits": 4,
           "samples": [{"burst": 4, "items": 5, "joins": 3}]}
TIMES = {"p50": 10, "p95": 20, "p99": 30}


def burst():
    return {
        "name": "burst", "submitted": 8, "completed": 6, "rejected": 2,
        "backlog": 1, "rss_peak_bytes": 8192, "duplicate_writes": 0, "suppressed": 0,
        "writes": 6, "reject_ppm": 250000, "latency_ns": TIMES,
        "detail": {"waves": 2, "peak_active": 2},
    }


class LoadTests(unittest.TestCase):
    def test_validate_against_workload(self):
        validate(burst(), "burst", PROFILE)
        for key, bad in (("submitted", 7), ("completed", 7), ("backlog", True),
                         ("rss_peak_bytes", 0), ("duplicate_writes", 1), ("writes", 5),
                         ("reject_ppm", 20), ("latency_ns", {"p50": 4, "p95": 2, "p99": 5}),
                         ("detail", {"waves": 2, "peak_active": 3})):
            with self.subTest(field=key), self.assertRaises(ValueError):
                validate({**burst(), key: bad}, "burst", PROFILE)

    def test_all_rejected_does_not_invent_success_latency(self):
        run = dict(burst(), name="wide", submitted=2, completed=0, rejected=2, backlog=0,
                   reject_ppm=1000000, writes=0, latency_ns=None,
                   detail={"max_joins": 3, "max_items": 5, "rejected_ns": TIMES})
        validate(run, "wide", PROFILE)
        failures = violations([run], {"wide": {"p99_ns": 200}})
        self.assertIsNone(failures[0]["actual"])
        with self.assertRaises(ValueError):
            validate(dict(run, latency_ns=TIMES), "wide", PROFILE)
        del run["latency_ns"]
        with self.assertRaises(ValueError):
            validate(run, "wide", PROFILE)

    def test_missing_recovery_evidence_is_an_error(self):
        for name in ("cold", "slow", "switch"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                validate(dict(burst(), name=name), name, PROFILE)

    def test_thresholds_are_inclusive_and_local_to_each_run(self):
        limits = {"burst": {"p99_ns": 30, "rss_peak_bytes": 8192, "backlog": 1,
                            "reject_ppm": 250000, "duplicate_writes": 0},
                  "switch": {"rollback_p99_ns": 29}}
        check_limits(limits)
        run = {"name": "switch", "detail": {"rollback_ns": TIMES}}
        self.assertEqual(violations([burst(), run], limits),
                         [{"name": "switch", "metric": "rollback_p99_ns", "limit": 29, "actual": 30}])

    def test_reject_bad_thresholds_and_duplicate_fields(self):
        for invalid in ({}, {"slow": {}}, {"typo": {"p99_ns": 1}}, {"wide": {"p99": 1}},
                        {"wide": {"backlog": -1}}, {"slow": {"rollback_p99_ns": 2}},
                        {"burst": {"reject_ppm": True}}):
            with self.subTest(limits=invalid), self.assertRaises(ValueError):
                check_limits(invalid)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "limits.json"
            path.write_text('{"wide": {}, "wide": {}}')
            with self.assertRaisesRegex(ValueError, "duplicate"):
                read(path)

    def test_watchdog_stops_suspended_worker(self):
        with tempfile.TemporaryDirectory() as folder:
            script = Path(folder) / "wait.py"
            script.write_text("import time\ntime.sleep(10)\n")
            with self.assertRaises(TimeoutError):
                worker(sys.executable, str(script), b"", 0.05)

    def test_worker_uses_isolated_rss_and_rejects_invalid_output(self):
        with tempfile.TemporaryDirectory() as folder:
            script = Path(folder) / "echo.py"
            script.write_text("import sys\nprint(sys.stdin.read())\n")
            result = worker(sys.executable, str(script), json.dumps(burst()).encode(), 5)
            self.assertGreater(result["rss_peak_bytes"], 0)
            with self.assertRaises(ValueError):
                worker(sys.executable, str(script), b"[]", 5)
