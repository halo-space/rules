# Borrowed membership

The evaluator completes both operands, including every reached array element, before searching. List construction owns byte and depth accounting. The evaluator owns pending work, calls and the final boolean limit. The search borrows completed operands for a single comparison sequence, without caching results or moving checks into the search.

Compare each element on the left of the needle using the existing exact equality rules. Reuse traversal storage for nested comparisons. Stop at the first match or reached comparison error and negate only a successful result for not in. Preserve the operator and builtin diagnostics and distinct argument evaluation order.

Measure complete executions on an unchanged baseline and the candidate with the same inputs, outside production packages. Compare each row against its own baseline. Use separate builds for allocation counters and timing and report controls without performance gates.
