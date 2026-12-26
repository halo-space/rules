# Change: Add host-side resource measurements

## Why

The current Criterion benchmarks report elapsed time and trend ratios, but do
not provide a reproducible boundary for allocation counts, peak memory or Flow
batch tail latency. Adding those concerns to the runtime would mix monitoring
with decision execution.

## What changes

- Add a standalone `ci/resource-bench` host measurement binary.
- Measure allocation calls, deallocation calls and allocator peak bytes with a
  binary-local global allocator.
- Measure deterministic Flow batch p50, p95 and p99 elapsed times.
- Add a Python host wrapper that records child process peak RSS and emits one
  JSON report.
- Document commands, warmup, measured regions and machine-dependent limits.

## Non-goals

- No allocation counters, RSS sampling or latency histograms in `halo-rules` or
  `halo-flows`.
- No CI timing gate or cross-machine threshold.
- No production telemetry, persistence or monitoring protocol.
