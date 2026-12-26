# Comparison storage

## Measurement

Use the independent host under `ci/resource-bench`. Compile one rule per case
and prepare inputs before measurement. Compare the same release workload on
both sides, counting allocations separately from uninstrumented wall time.
Vary scalar types, array sizes, early and late matches, misses and nested
objects. Check the result and candidate count for each case.

## Evaluation

Scalar pairs require no traversal storage. Keep an explicit stack for nested
values and reuse its capacity within a membership search, including after an
early unequal pair. Keep the stack local to a comparison or search. Do not
cache values across evaluations, pre-scan for types, or replace exact numeric
comparison with JSON representation equality. Keep operator and builtin
validation at their entry points so non-array diagnostics stay distinct.

## Validation

Retain key-set checks before object values, strict types, left-to-right errors,
lazy membership and stack safety. Verify public execution and feature variants
without setting machine-specific timing limits.
