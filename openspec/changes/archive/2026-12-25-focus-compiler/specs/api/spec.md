## MODIFIED Requirements

### Requirement: Construction uses one source-shaped API

The rules crate SHALL accept text and owned serde_json::Value through json::Source at Engine::build, Compiler::validate, Compiler::compile and Compiler::compile_cached. Engine SHALL expose no other definition entry or legacy alias.

#### Scenario: Text and value build the same plan

- **WHEN** equivalent definitions use the same limits
- **THEN** both yield the same behavior and text retains raw-byte and duplicate-key checks

#### Scenario: Cached construction

- **WHEN** a built-in compiler compiles with an explicit cache
- **THEN** it checks the source before lookup, uses the normalized definition and compilation limits as the key, and applies its own execution limits to each engine
