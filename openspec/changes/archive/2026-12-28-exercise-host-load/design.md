# Host load test boundary

## Workload

The host accepts bounded samples of prefix width, order lines, simultaneous
arrivals and dependency delay. Repeating rows expresses their relative weight.
Keep cold compilations distinct from cache hits. Run each scenario in a fresh
release process, outside Cargo, with a host watchdog. Use a separate versioned
load envelope and leave the existing allocator report unchanged.

## Scenarios

- Wide orders join distinct references before expanding lines. Check the first
  binding, all raw hits, the configured hit ceiling and the exact rejection.
- Cold requests build and execute against an empty cache, then repeat on its
  warm entry and compare outputs. This measures a cold plan, not OS startup.
- Bursts arrive together. The host bounds admission by execution width plus
  queue capacity, then uses an ordered Flow window. Verify pressure, drain,
  ordering and recovery across waves.
- Slow dependencies suspend, fail and recover. Use actual Flow deadlines and
  explicit cancellation. The host retries with the same logical key and a
  fresh context. Check waiter cleanup and suppress failed writes.
- A host exchanges immutable handles. Refuse a bad build, trigger a real
  candidate failure, roll back, and drain both pinned versions. Check
  business version markers, retired handle release and repeated delivery.

## Measurement

Measure monotonic request latency to the in-memory write acknowledgement,
including queue time or recovery where applicable. Count admitted successes
separately from rejections and fault probes. Use nearest-rank percentiles.
Verify output identities, independent write counts, duplicate suppression and
scenario invariants. Report a separate rollback interval through the first
confirmed recovery. Enforce optional local SLOs only after a complete report.
The synthetic profile does not certify production traffic, network I/O,
durability, cross-process deduplication or long-term memory stability.
