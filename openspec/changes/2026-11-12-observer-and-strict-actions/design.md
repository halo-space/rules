# Design: Add execution observers and strict action targets

`Observer` is a synchronous, caller-owned trait. All methods have default
no-op implementations so callers can implement only the phase they need. The
engine calls observers in deterministic order: execution start, selected hit,
each successful action, failure if one occurs, and completion after the
Decision size limit passes.

The observer receives borrowed identifiers and the final `ExecutionStats`; it
does not own or mutate the execution Context and cannot change matching or
action behavior. Observer failures are not represented because callbacks are
infallible; a host that needs fallible export can record state and inspect it
after execution.

Assignment targets remain object paths. The final field may be new, but every
intermediate segment must resolve to an existing JSON object. Missing or
non-object intermediate segments return `ActionTargetNotFound` before any
mutation occurs.
