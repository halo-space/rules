# Trim dependencies by role

## Why

Both libraries declare the same serialization and benchmark dependencies.
The default tracing adapter pulls in attribute macros, and benchmark defaults
pull in a plotting backend and parallel statistics even for target checks.
The two host tools must keep exercising independent package boundaries.

## What Changes

- Share the two libraries' common dependency declarations at workspace scope.
- Narrow optional and default features to the APIs used by production code.
- Keep benchmarks, timers and test executors out of normal library builds.
- Isolate the two non-publishable host projects and narrow the resource client's stream usage.
- Record and verify the resulting dependency boundaries.

## Impact

Keep existing Cargo package versions, public features, Rust and JSON contracts,
cancellation semantics, benchmark workloads and resource report fields. The
standard benchmark build does not request Plotters or Rayon by default.
