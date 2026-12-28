"""Validate host load results and apply only explicitly configured ceilings."""

SCENARIOS = ("wide", "cold", "burst", "slow", "switch")
METRICS = {"p99_ns", "rss_peak_bytes", "reject_ppm", "backlog", "duplicate_writes"}


def count(value, field):
    if type(value) is not int or value < 0:
        raise ValueError(f"invalid {field}")
    return value


def latency(data, field):
    if not isinstance(data, dict):
        raise ValueError(f"missing {field}")
    values = [count(data.get(key), f"{field}.{key}") for key in ("p50", "p95", "p99")]
    if sorted(values) != values:
        raise ValueError(f"unordered {field}")


def validate(run, name, profile):
    """Cross-check counts against the supplied distribution, including injected faults."""
    if not isinstance(run, dict) or run.get("name") != name or name not in SCENARIOS:
        raise ValueError(f"expected {name} result")
    rows = profile["samples"]
    rounds = profile["rounds"]
    cycles = rounds * len(rows)
    submitted, rejected, backlog = cycles, 0, 0
    detail = run.get("detail")
    if not isinstance(detail, dict):
        raise ValueError(f"missing {name} details")
    expected = {}
    if name == "wide":
        expected = {"max_joins": max(r["joins"] for r in rows),
                    "max_items": max(r["items"] for r in rows)}
        rejected = rounds * sum(r["items"] > profile["max_hits"] for r in rows)
        if rejected:
            latency(detail.get("rejected_ns"), "rejected_ns")
        elif "rejected_ns" not in detail or detail["rejected_ns"] is not None:
            raise ValueError("unexpected rejected latency")
    elif name == "cold":
        latency(detail.get("warm_ns"), "warm_ns")
    elif name == "burst":
        width, queue = profile["width"], profile["queue"]
        submitted = rounds * sum(r["burst"] for r in rows)
        rejected = rounds * sum(max(0, r["burst"] - width - queue) for r in rows)
        peak = max(r["burst"] for r in rows)
        backlog = min(queue, max(0, peak - width))
        expected = {"waves": cycles}
        if not 1 <= count(detail.get("peak_active"), "peak_active") <= min(width, peak):
            raise ValueError("invalid peak_active")
    elif name == "slow":
        latency(detail.get("timeout_ns"), "timeout_ns")
        expected = {"timeouts": cycles, "transient_errors": cycles,
                    "cancellations": cycles, "retries": cycles * 2}
    elif name == "switch":
        submitted = cycles * 4
        latency(detail.get("rollback_ns"), "rollback_ns")
        expected = {"rollbacks": cycles, "retired": cycles, "rejected_builds": cycles,
                    "drained": cycles * 2}
    for key, value in expected.items():
        if count(detail.get(key), key) != value:
            raise ValueError(f"inconsistent {name}.{key}")
    completed = submitted - rejected
    if completed:
        latency(run.get("latency_ns"), "latency_ns")
    elif "latency_ns" not in run or run["latency_ns"] is not None:
        raise ValueError("unexpected latency for rejected requests")
    totals = {"submitted": submitted, "completed": completed, "rejected": rejected,
              "reject_ppm": (rejected * 1_000_000 + submitted - 1) // submitted,
              "backlog": backlog, "writes": completed, "duplicate_writes": 0,
              "suppressed": cycles if name == "switch" else 0}
    for key, value in totals.items():
        if count(run.get(key), key) != value:
            raise ValueError(f"inconsistent {name}.{key}")
    if not count(run.get("rss_peak_bytes"), "rss_peak_bytes"):
        raise ValueError(f"missing RSS for {name}")


def check_limits(limits):
    if not isinstance(limits, dict) or not limits:
        raise ValueError("expected at least one scenario limit")
    for name, metrics in limits.items():
        if name not in SCENARIOS or not isinstance(metrics, dict) or not metrics:
            raise ValueError(f"invalid limits for {name}")
        for key, value in metrics.items():
            if key not in METRICS and (name, key) != ("switch", "rollback_p99_ns"):
                raise ValueError(f"unknown limit {name}.{key}")
            count(value, key)


def violations(runs, limits):
    result = []
    for run in runs:
        name = run["name"]
        for metric, limit in limits.get(name, {}).items():
            if metric == "p99_ns":
                actual = (run["latency_ns"] or {}).get("p99")
            elif metric == "rollback_p99_ns":
                actual = run["detail"]["rollback_ns"]["p99"]
            else:
                actual = run[metric]
            if actual is None or actual > limit:
                result.append({"name": name, "metric": metric, "limit": limit, "actual": actual})
    return result
