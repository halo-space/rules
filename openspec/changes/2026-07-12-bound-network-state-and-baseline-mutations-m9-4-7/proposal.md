# Change: Bound Network State and Baseline Mutations M9.4.7

## Why

M9.4.6 proves internal lifecycle correctness, but live evaluations, quantified
frontiers, and reverse-dependency links can grow across operations without an
aggregate boundary. Production review also lacks a localized mutation
Criterion baseline against full scan recomputation.

## What Changes

- Add caller-controlled aggregate limits for live evaluations, frontiers, and
  reverse-dependency links.
- Make every state-growing lifecycle operation transactional: a limit failure
  restores the previous Facts, revisions, indexes, frontiers, and Hits.
- Add focused boundary tests for construction, insert, update, and retract.
- Add a non-default `internal-bench` feature exposing only a hidden benchmark
  harness for cold load and localized mutation Criterion comparisons.
- Record cold scan, cold Network, localized update, localized retract, and
  full recomputation baselines at multiple Fact scales.

## Non-Goals

- No public persistent runtime API.
- No production matcher switch.
- No automatic eviction or silent truncation.
- No Phreak lazy/segment scheduling.
- No compatibility backend or fallback matcher.

## Impact

`Limits` gains explicit runtime-state fields during the project's early design
stage. The benchmark harness is absent from default builds. `Engine::execute`
continues using the scan matcher.
