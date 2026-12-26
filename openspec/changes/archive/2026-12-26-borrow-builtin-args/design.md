# Argument ownership

The evaluator already distinguishes an input reference, a local reference
and a temporary value. Preserve that distinction for a read-only builtin
call. One evaluation frame owns its arguments until dispatch, including
temporary results. No reference may survive the evaluation or a candidate
switch. Array literals and host calls still require contiguous owned values.
Presence tests keep their path-specific evaluation.

Reserve brackets and separators before evaluating arguments. Visit each
argument in source order, check its own limits, then charge its full compact
representation before advancing. Repeated references count every time.
Do not classify types or search the list until collection succeeds. Use
existing equality, value checks and host call counters. These rules also
apply to static preparation. Avoid a fast path specific to a particular
field, list element type or budget.

Use a standalone release benchmark with prepared inputs. Separate normal
latency from allocation instrumentation. Compare normal and high-precision
ordered decoding and replay exact diagnostics and host calls. No fixed
cross-machine performance thresholds.
