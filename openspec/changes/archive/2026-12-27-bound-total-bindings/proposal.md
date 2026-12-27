# Bound binding growth across a rule execution

## Why

The per-pattern row cap, visit cap and final hit cap do not bound cumulative prefix expansion. A single independent candidate can extend every existing prefix at the cost of one visit. A 49,140-byte definition with 2,049 facts reached 2,097,152 rows and 117,522,657 extra live heap bytes before first-hit selection.

## What Changes

- Add a run limit for the sum of reached pattern outputs, including quantified survivors.
- Admit rows before reserving or extending the output. Keep the existing per-pattern, candidate and hit limits.
- Cover admission order, exact limits, failure paths and per-run isolation in the library, external consumer and host measurements.

## Impact

`rules::limits::Run` gains `max_total_bindings` with a default of 1,000,000. Full struct literals need the new field. Previously accepted workloads above that count now require an explicit higher limit. No change to rule JSON, output fields, cache keys or Flow limits.
