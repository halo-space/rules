# Change: Reuse matcher scopes across candidate scans

## Why

Criterion shows the fallback Join path is substantially slower than indexed
Join. The matcher currently rebuilds the same previously-bound scope for every
candidate Fact.

## What changes

- Reuse one mutable Join scope for each incoming binding while scanning its
  candidate Facts.
- Replace only the current pattern binding between candidates.
- Preserve candidate order, predicate short-circuiting, strict expression
  errors, cardinality behavior, and resource accounting.

## Scope

This is an internal matcher optimization. It does not change Rule IR, public
matching semantics, or the production backend selection.
