# Design

Reuse expression tokens and path parsing for assign targets. Accept only a binding,
plain fields, quoted keys and non-negative indices. Keep identity fields read-only.
Validate unsigned literal magnitudes before float conversion and reject negative
integer literals below i64::MIN. Division keeps its existing floating semantics.

Keep duplicate detection on decoded keys. Sort definition object keys recursively
before compilation and hashing. Exercise serde_json feature unification from an
external crate so workspace feature selection cannot mask a failing combination.

Measure compact JSON bytes, not resident heap. Check the entire input array before
building Memory. Use independent per-value size and depth bounds and per-argument-list
bytes. Check arrays incrementally, check results before storing vars, and check arguments
before calling functions. Keep static payload and custom call result budgets separate.
Use remaining decision space for template rendering, including escaped interpolation,
with an independent final check once the complete result is available.

Use the canonical document size plus serialized prepared payload values as cache weight.
Skip oversized entries without rejecting a valid engine. Maintain count, recency and
total weight in the same critical section. Byte estimates exclude allocator and AST overhead.

Provide a runtime-independent notification alongside the shared cancellation flag.
Register before rechecking the flag. Each waiter is independently droppable.
Keep deadlines and cooperative cancellation separate and preserve ordered dispatch.
