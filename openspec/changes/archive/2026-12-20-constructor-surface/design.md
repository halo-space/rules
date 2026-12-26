# Design

`json::Source` is already the shared input boundary. Construction methods take
`impl Into<Source>`, so callers can pass `&str`, `String` or `serde_json::Value`
without selecting a method by representation.

`build` uses default limits. `build_with` takes explicit limits. Cached
construction has the same two forms and receives a separate `Cache`. This keeps
cache ownership separate from compilation while removing repeated JSON/Value
combinations.

`Compiler::compile` and `Compiler::validate` use the same source dispatch. Text
keeps duplicate-key detection and rule-byte checks. Values use compact-byte
accounting. Flow `Plan` forwards the same source to its graph compiler.
