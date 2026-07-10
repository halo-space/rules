# Change: Optimize Beta Join M9.3

## Why

M9.2 avoids repeated work for conditions that depend only on one candidate fact,
but a mixed condition is still compiled and evaluated as one Join expression.
Multi-fact equality joins also scan every candidate for every partial binding.

M9.3 should expose reusable Alpha predicates inside conjunctions and use a
bounded equality lookup for common identifier joins without changing expression
order, error behavior, binding order, or the public API.

## What Changes

- Flatten top-level `&&` expressions into ordered compiled predicates.
- Classify each predicate independently as Alpha or Join.
- Reuse Alpha predicate results lazily by candidate while retaining source-order
  short-circuit behavior.
- Extract a lookup descriptor when the first Join predicate is a direct equality
  between the current binding path and one previously exposed binding path.
- Build an execution-local lookup for safe homogeneous scalar keys and fall back
  to ordered scanning whenever lookup safety cannot be proven.
- Keep full predicate evaluation on lookup-selected candidates.

## Impact

- Affected code: expression inspection helpers, compiled model, compiler, and
  runtime matcher.
- Affected docs: matcher architecture and M9 roadmap.
- Canonical JSON Rule IR and `Engine::from_json(...).execute(...)` remain
  unchanged.
- No fact-dependent index is stored in Plan Cache.
