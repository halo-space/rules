#!/usr/bin/env python3
"""Regression tests for the host resource observation envelope."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from resource_measure import validate_report  # noqa: E402


def report():
    return {
        "schema": "halo-space.resource.v1",
        "tool": "halo-space-resource-bench-v1",
        "measure": {
            "profile": "release",
            "clock": "monotonic_ns",
            "warmups": 2,
            "samples": 24,
        },
        "runs": [
            {
                "name": "rule",
                "samples": 24,
                "workload": {"unit": "facts", "items": 256, "width": 1},
                "latency_ns": {"p50": 10, "p95": 20, "p99": 30},
                "alloc": {"calls": 3, "frees": 2, "peak_bytes": 100},
            },
            {
                "name": "flow",
                "samples": 24,
                "workload": {"unit": "messages", "items": 32, "width": 8},
                "latency_ns": {"p50": 5, "p95": 7, "p99": 9},
                "alloc": {"calls": 4, "frees": 4, "peak_bytes": 200},
            },
        ],
    }


class ReportTests(unittest.TestCase):
    def test_valid_report(self):
        validate_report(report())

    def test_missing_metric_is_rejected(self):
        invalid = report()
        del invalid["runs"][0]["alloc"]["peak_bytes"]
        with self.assertRaisesRegex(ValueError, "peak_bytes"):
            validate_report(invalid)

    def test_sample_count_must_match(self):
        invalid = report()
        invalid["runs"][1]["samples"] = 23
        with self.assertRaisesRegex(ValueError, "samples"):
            validate_report(invalid)

    def test_percentiles_must_be_ordered(self):
        invalid = report()
        invalid["runs"][0]["latency_ns"] = {"p50": 30, "p95": 20, "p99": 40}
        with self.assertRaisesRegex(ValueError, "percentiles"):
            validate_report(invalid)

    def test_workload_unit_matches_run(self):
        invalid = report()
        invalid["runs"][0]["workload"]["unit"] = "messages"
        with self.assertRaisesRegex(ValueError, "unit"):
            validate_report(invalid)


if __name__ == "__main__":
    unittest.main()
