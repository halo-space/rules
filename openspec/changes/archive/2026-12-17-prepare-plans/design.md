# Design

Payloads depend only on earlier declarations. Validate and evaluate while building the plan, with a default 4 MiB budget on the combined compact values. Share the immutable map with every execution and incremental layout. Keep candidate variables lazy. Split alpha and join traversal and share scope construction for actions and matches.

The graph compiler validates structural invariants before building components. For each node the compiler binds declared labels to ordered target lists. An absent label means undeclared, an empty list means unhandled and a nonempty list means dispatch. Explicit Complete remains independent. Use optional graph strict and per-node unhandled labels to catch missing edges while retaining the default terminal behavior. The runner owns lifecycle checks, dispatch resolves outcomes, and the buffer owns retained messages.

Expose rules::json::parse through the existing dependency. Use a new local rules minor version for the added API and earlier payload errors. Verify both package archives together without publishing.
