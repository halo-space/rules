# Design

The host report uses a versioned JSON envelope with four layers:

- `schema` and `tool` identify the format and producer.
- `measure` records profile, clock, warmups and sample count.
- `runs` contains one normalized entry for each workload. Every entry has a
  name, input metadata, latency percentiles and allocation/memory values.
- `host` contains process-level RSS and machine identity added by Python.

The Rust benchmark emits the format version, measurement configuration and
normalized run entries. The Python wrapper validates that report before adding
RSS and printing the final document. Validation is intentionally local to the
host tool and does not become a library API. Field names are stable and the
report rejects missing or incorrectly typed values instead of silently
producing partial observations.
