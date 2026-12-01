# Design: Add structured flow execution error context

`Error` stores optional `node` and `step` metadata. Compile-time errors keep
these fields empty. During `Runner::run_with`, each dequeued Work receives a
one-based step number after the step budget is checked. Errors produced while
executing that Work or validating its emitted routes are annotated with the
current node and step.

The message remains human-readable and continues to include the node name, but
callers use accessors instead of parsing it. Completion and successful output
are unchanged.
