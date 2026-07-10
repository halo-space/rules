# Change: Add Matcher Benchmarks M9.3.1

## Why

M9.2 and M9.3 introduced Alpha reuse and a conservative Beta equality lookup.
Before extending indexes or designing incremental networks, the project needs a
repeatable performance baseline that shows how matcher cost changes with fact
volume and whether the lookup reduces multi-fact Join work in practice.

## What Changes

- Add Criterion as a development-only benchmark dependency.
- Add matcher execution benchmarks at 100, 1,000, and 10,000 candidate facts.
- Cover Alpha filtering, indexed Beta equality Join, ordered fallback Join, and
  worst-case Alpha `exists` / `not` scans.
- Compile Engine instances and clone reusable fact fixtures outside timed work.
- Record benchmark commands, dataset semantics, and expected algorithmic work.

## Impact

- Affected files: Cargo benchmark configuration, `benches/`, benchmark docs,
  and the implementation roadmap.
- Production dependencies, public APIs, Rule IR, and matcher semantics do not
  change.
- No runtime metrics or tracing fields are added to Output.
