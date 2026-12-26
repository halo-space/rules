# Change: Define a host resource observation envelope

## Why

The resource benchmark reports useful values, but its top-level fields mix
workload metrics and host measurements. A host that stores reports from several
workloads needs one versioned shape for latency, allocation, memory and RSS.

## What changes

- Define a versioned JSON envelope for host-side resource observations.
- Emit rule and Flow runs through the same run shape with workload metadata,
  latency percentiles, allocation counts and peak allocation bytes.
- Keep child-process RSS in the host section and add format validation and
  regression tests to the measurement script.
- Document the schema and ingestion boundary without adding runtime monitoring
  to either library.

## Non-goals

- No metrics, counters or exporters in `halo-rules` or `halo-flows`.
- No production monitoring protocol, storage or alert thresholds.
- No compatibility reader for the previous ad hoc report shape.
