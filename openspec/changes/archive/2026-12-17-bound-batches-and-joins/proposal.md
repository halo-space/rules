# Ordered batches, branches and joins

## Why

Independent order decisions and document processing need bounded admission, explicit fan-in and predictable errors. Before exposing the incremental matcher, compare its answers and costs with scanning on the same workload.

## What Changes

Implement P5 from docs/issues.md. Add lazy batches and explicit, opt-in Flow concurrency and joins. Exercise order and document workloads. Compare the internal incremental matcher with scan results after mutations and measure equivalent snapshots. Keep persistence, retries and I/O in the host.
