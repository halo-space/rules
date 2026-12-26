## Decisions

Use an external Flow test target with a bounded default iteration count and
an optional positive FLOW_SOAK_ROUNDS override. Keep repetition, cancellation
and host-controlled switching in separate modules. Exercise one immutable
runner with changing payloads, metadata and variables under tight limits.

Poll suspended work explicitly. A cancelled token stays cancelled. Recovery
uses a fresh token and the same runner. Verify listener and pending future
release while their cancellation source is still live, including early drop
of an ordered stream. No sleeps or scheduler timing assumptions.

Use a host-held runner snapshot for a batch. Pause its first item, replace
the active handle and run the replacement before draining the old batch.
Bind an actual cached rules engine to the component. Use weak references to
check the old component's engine ownership before and after drain, including
cache eviction and explicit clearing. Failed builds must leave the active
handle usable.

These checks prove the lifetime of observed resources. They do not estimate
whole-process memory usage or imply that the allocator returns pages to the OS.
