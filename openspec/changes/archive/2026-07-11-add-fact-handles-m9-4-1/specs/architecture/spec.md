# Spec: Stable Fact Handles M9.4.1

## ADDED Requirements

### Requirement: matcher identity uses an opaque Fact handle

Internal matcher bindings and candidate indexes SHALL store an opaque Fact
handle rather than a raw position in the Fact collection.

#### Scenario: storage position is not a binding contract

- GIVEN a Memory contains interleaved Facts
- WHEN a pattern creates a binding
- THEN the binding stores a Fact handle
- AND no public Output value exposes the handle representation

### Requirement: Memory resolves handles

Memory SHALL own handle-to-Fact resolution for immutable reads, mutable action
reads, and ordered candidate lookup.

#### Scenario: handle resolves the intended Fact

- GIVEN two Facts have different handles
- WHEN matcher or executor resolves one handle
- THEN it reads or mutates only the associated Fact
- AND it does not infer identity from binding map iteration order

### Requirement: public contracts remain handle-free

FactHandle SHALL remain crate-internal and SHALL NOT change FactRef, Matched,
Output, JSON Rule IR, or the primary Engine API.

#### Scenario: existing caller executes rules

- GIVEN a caller uses Engine::from_json(rule_json)?.execute(facts)?
- WHEN the handle-based matcher runs
- THEN the caller observes the same public Output shape
- AND no handle field is serialized
