# Design

Keep the current public names and execution semantics. Root module files act
as small module boundaries and delegate implementation to files under the
corresponding module directory. Use the Edition 2024 `foo.rs` plus `foo/`
layout and do not add `mod.rs` files.

The compiler boundary exposes JSON parsing and plan compilation while the
pipeline implementation owns deserialization, normalization, rule
compilation, and visibility validation. The engine boundary keeps the engine
state, with construction, execution, and fact conversion in separate
implementation modules. Runtime context owns execution state, while payload
evaluation lives in its own context submodule. Matcher orchestration and
candidate scanning live in a matcher submodule, with lookup and budget code
remaining separate.

The refactor does not add compatibility aliases, change serialized names, or
alter error behavior.
