# Design

`ExecutionContext` wraps the caller's immutable business `Context` and adds
the current node id, one-based step, and a reference to `RunOptions`. Components
can continue reading variables through `get` and `variables`, inspect their
location, and call `check` during a long-running operation. `Runner` still
checks before and after every component, while component-level checks provide a
cooperative escape point inside a component future.

The Component trait receives `ExecutionContext` instead of the bare business
Context. This keeps scheduling controls and business variables in one generic
execution contract and does not introduce PDF, storage, embedding, or other
domain types into the Flow crate.
