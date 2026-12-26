# Bound expression depth

## Why

Every nested expression currently re-enters a chain of precedence functions.
Raising `compile.max_expression_depth` lets otherwise valid inputs exhaust
the host stack. Smaller worker stacks may fail even with default limits.
A long left-associated binary chain can also produce a deep recursive tree
without syntactic nesting.

## What Changes

- Parse grouping, calls, array literals and prefix operators with explicit
  frames. Preserve operator precedence, associativity and diagnostics.
- Check syntactic nesting and tree depth separately against the smaller of
  the configured depth and 127. Keep the default at 64.
- Preserve the public API, source, token, node and JSON value budgets.

## Impact

Callers that previously raised the depth beyond 127 may now receive
`ResourceLimitExceeded` with the source field and the effective limit.
The same boundary applies during validation, direct and cached compilation
and embedded rules. No execution, input schema or cache key changes.
