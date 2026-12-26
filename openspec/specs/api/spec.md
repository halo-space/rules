# api Specification

## Purpose
Define rule and Flow construction, source handling and batch admission.
## Requirements
### Requirement: Construction uses one source-shaped API

The rules crate SHALL accept text and owned serde_json::Value through json::Source at Engine::build, Compiler::validate, Compiler::compile and Compiler::compile_cached. Engine SHALL expose no other definition entry or legacy alias.

#### Scenario: Text and value build the same plan

- **WHEN** equivalent definitions use the same limits
- **THEN** both yield the same behavior and text retains raw-byte and duplicate-key checks

#### Scenario: Cached construction

- **WHEN** a built-in compiler compiles with an explicit cache
- **THEN** it checks the source before lookup, uses the normalized definition and compilation limits as the key, and applies its own execution limits to each engine

### Requirement: Flow Plan follows the same construction shape

The Flow crate SHALL expose `Runner::build` and `Runner::build_with`, accepting text
or owned values through the shared source conversion. It SHALL remove the
separate Plan wrapping step and JSON and Value constructor names without changing graph validation or
resource-limit behavior.

#### Scenario: Flow receives either representation

- **WHEN** a caller builds a plan from text or an owned value
- **THEN** both paths apply the same graph limits, component construction and
  duplicate-key behavior already defined by the JSON boundary

#### Scenario: A runner outlives the registry

- **WHEN** the caller builds and clones a runner and drops the registry
- **THEN** either handle exposes the graph id and executes without rebuilding components

### Requirement: Batch admission is lazy and per item

The rules crate SHALL expose `Engine::check_batch` as a lazy iterator of
`Result<(), Error>`. The Flow crate SHALL expose `Runner::check_batch` as a lazy
stream of per-message admission results. Each result SHALL use the existing
single-item check and SHALL be produced without rule matching, component calls
or side effects. The APIs SHALL not pull inputs that the consumer does not
request.

#### Scenario: The consumer stops early

- **WHEN** a caller requests only the first result from a batch admission API
- **THEN** later inputs are not pulled and no later admission check runs

#### Scenario: One item is invalid

- **WHEN** a batch contains valid and invalid items
- **THEN** each requested item returns its own admission result and the caller
  controls whether iteration stops or continues

### Requirement: Execution batches retain lazy independent semantics

`Engine::batch` and `Runner::batch` SHALL continue to pull inputs lazily,
preserve input order, apply bounded Flow windows and return independent item
errors. Adding admission APIs SHALL not cause execution batches to pre-consume
the complete input or change component invocation order.

#### Scenario: Batch execution is dropped

- **WHEN** a caller drops an execution iterator or stream before exhaustion
- **THEN** unrequested inputs are not pulled and unfinished Flow work is
  dropped according to the existing bounded-window behavior
