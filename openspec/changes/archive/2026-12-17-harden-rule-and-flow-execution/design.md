# Execution design

The expression scope resolves a var on first access and caches it only within
one candidate or action. The compiler validates references in declaration
order. Both matchers and templates use the same expression evaluator. Use an
explicit work stack for dependency chains. Match statistics count the length
of each materialized pattern output, including retained quantified prefixes.

Compile assign targets into a binding and field/index steps. Keep the original
target for updates. Attach original source indices at compiler, match, action
and input boundaries. Preserve limit phases and typed rules errors as sources
of Flow errors.

Use serialized JSON byte counts as deterministic budgets. Charge append-only
decision items before storing them. Check the exact final decision including
mutable facts and framing with a bounded writer. Flow limits the combined
serialized messages retained in the queue and completions to 32 MiB by default.
Release a queued message when dequeued and charge every fan-out copy before
cloning. Reject duplicate edge triples before building components.
