# Design

## Invariant

Compilation keeps enabled rules in declaration order. Matching appends every
binding of one rule in generation order before moving to the next rule. The
incoming order therefore already supplies both tie breakers. Only rank needs
comparison. Protect this invariant with a reference ordering in tests.

## Selection

Keep the full match and its hit count. For `all`, use stable descending rank
order. For `first`, find the earliest maximum. For `priority`, preserve the
original order when retaining the maximum rank. For `unique`, use the completed
count to accept zero or one hit or report the exact conflict size. No policy
may stop a later match or suppress its errors. Retire the per-hit ordinal if
measurements confirm the order invariant is sufficient.

## Measurement

Use a private test fixture to time just the policy over fresh matcher output,
and an external host to measure complete runs including allocation peaks.
Use identical rankings before and after, with scattered ranks, interleaved
ties at the maximum and an all-equal control. Check outputs outside the timed
selection window. Keep test-only instrumentation out of the public API and
do not set machine-specific thresholds.
