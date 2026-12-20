# Design

`Compiler::validate_value` calls the same owned-value preparation and plan
compilation as `Compiler::compile_value`, then discards the plan. It preserves
custom function registration and compiler limits.

`Engine::validate_value` delegates to a default `Compiler`, matching
`Engine::validate` for text. The method accepts an owned `Value` because
preparation sorts and consumes the definition. Text-only duplicate-key
rejection remains exclusive to `validate` and `from_json`.
