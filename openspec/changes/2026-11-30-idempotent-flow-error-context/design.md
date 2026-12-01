# Design

`Error::with_context` checks whether the error already carries the same node
context. It keeps the existing message when the node is unchanged and updates
the step when a caller supplies one. A different node still adds an outer
context so errors retain the execution path.
