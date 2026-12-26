## Inventory and ownership

The duplicate paths cover Error, Limits and Observer in each crate, plus rules Fact and Collector and flows Runner. Error, Limits, Observer, Fact and Runner stay at the root. Move Collector and the optional tracing adapter to rules::observer alongside the collected Event. Move BoxFuture beside flow::Node. Keep Component, Factory, decision::KIND and route labels available for graph integration.

The public fact::Input, json::Source, run::Input, limit phases, error details and inspect and explain rows are part of consumer signatures. They remain nameable. The existing root result types stay public. Internal graph storage, expression compilation, scheduling and matcher details remain private.

## Responsibilities

Rules and Flow expose error codes by value. A caller can create a rule input error and supply an input path. The engine owns rule attribution and the phase. Preserve budget locations and the original source path independently.

A Flow node exposes id, step, variables and cooperative controls. Vars owns lookup and iteration. Output exposes stats without per-field forwarding methods.

## Verification

Use independently compiled Rust clients for retained paths, including custom facts, Flow components, observers and typed causes. Check removed paths with compile failures outside the crates. Verify the optional tracing adapter only with its feature. Compare serialization and error snapshots, then test both published and checkout quick starts.
