# Scope-local reads

Keep expression traversal iterative. A path can borrow a JSON node or
produce owned data for a projected Fact, identity field or missing path.
The evaluator needs ownership at storage boundaries. Comparison and arithmetic
can read through a reference. Call arguments still use the regular owned
array and enforce their own aggregate budget.

A value limit is independent per operand. A successful depth and compact
byte check on an immutable array can be reused for the same reference under
the unchanged scope budget. Retain at most one shared reference, with no
content hashing or unbounded lookup table. Compare identities, never just
a root name, length or field path. Exclude replaceable variable slots and
mutable preparation values from reuse. Do not cache failures, comparisons,
control flow, function results or aggregate budget charges. A new scope
starts empty even on the same cached plan.

Do not precompute a search index. Encountering an incompatible element
before a match must still fail. Literal and computed arrays keep ordinary
left-to-right construction, including side effects and failures in the tail.
