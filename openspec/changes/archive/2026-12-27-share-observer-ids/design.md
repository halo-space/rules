# Design

## Ownership

Store each compiled rule ID once in an Arc<str>. The stored identifier may
outlive the plan without retaining any rule expressions or function closures.
Decision and error records keep their owned strings and wire shape.

## Dispatch

A per-event content comparison reduced allocations but scanning 64 KiB per
callback increased the two long-ID latencies by 27.61% and 38.00% on the
baseline host. Use a typed borrowed notification for the two rule-level
callbacks. Observer::on_rule forwards to on_hit or on_action by default.
The collector overrides it to clone the provided Arc, reusing one ID even
when the hit and action phases cover other rules in between. Silent runs,
explanation and ordinary observers never clone an Arc per notification.
Direct calls to the collector's string callbacks remain valid and compare
adjacent strings by value, never by the address of a caller's mutable buffer.

## Boundaries

Start and terminal events keep their existing fields. The event vector
still scales with the number of notifications. No dictionary, quota or
monitoring service is introduced. Verify callback order, independent runs,
retained event lifetimes, failures and short and long ID workloads.
