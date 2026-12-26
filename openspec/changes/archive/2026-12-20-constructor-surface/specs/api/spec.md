## ADDED Requirements

### Requirement: Construction uses one source-shaped API

The rules crate SHALL accept text and owned `serde_json::Value` through the
shared `json::Source` conversion at `Engine::build`, `Compiler::compile`, and
`Compiler::validate`. The Engine SHALL expose `build` and `build_with` for
uncached construction, plus `build_cached` and `build_cached_with` when a
`Cache` is supplied. The old JSON/Value constructor names SHALL not remain.

#### Scenario: Text and value build the same plan

- **WHEN** equivalent text and value inputs are passed to the corresponding
  build entry with equal limits
- **THEN** they produce equal compiled behavior and retain existing duplicate
  key semantics

#### Scenario: Cache is an explicit concern

- **WHEN** a caller uses `build_cached` or `build_cached_with`
- **THEN** the cache is consulted with the normalized source and the resulting
  Engine uses the requested limits

### Requirement: Flow Plan follows the same construction shape

The Flow crate SHALL expose `Plan::build` and `Plan::build_with`, accepting text
or owned values through the shared source conversion. It SHALL remove the
separate JSON and Value constructor names without changing graph validation or
resource-limit behavior.

#### Scenario: Flow receives either representation

- **WHEN** a caller builds a plan from text or an owned value
- **THEN** both paths apply the same graph limits, component construction and
  duplicate-key behavior already defined by the JSON boundary
