# Change: Separate Flow variable and node names

## Why

The root `Context` contains caller-owned business variables while
`flow::Context` contains one component invocation's node, step and controls.
Both names are public and easy to import together, which makes component code
and batch call sites ambiguous.

## What changes

- Rename the root business-variable type to `Vars`.
- Rename `flow::Context` to `flow::Node`.
- Rename the node view of the business variables from `context()` to `vars()`.
- Update component signatures, examples, tests and public documentation.
- Do not keep compatibility aliases.

## Non-goals

- No runtime behavior, scheduling, cancellation or serialization semantics
  change.
- No new mutable state or host-owned persistence is introduced.
