# Spec: Module Responsibilities M9.4.5

## ADDED Requirements

### Requirement: production modules have one primary responsibility

Each production Rust file SHALL own one primary domain responsibility and SHALL
not combine orchestration, an independent optimization subsystem, and unrelated
tests in the same file.

#### Scenario: matcher lookup changes

- GIVEN a change only affects execution-local Join lookup
- WHEN the contributor locates the implementation
- THEN lookup code is owned by the matcher lookup module
- AND matcher orchestration and Network topology are not modified merely to
  locate lookup code

### Requirement: Network topology and state have separate owners

Candidate Network topology SHALL be immutable and separate from propagation
state, snapshot settling, and Network tests.

#### Scenario: two candidate states share topology

- GIVEN two test States use one Network
- WHEN one State receives a Fact
- THEN only that State changes
- AND topology and the other State remain unchanged

### Requirement: runtime does not depend on Engine internals

Runtime modules SHALL NOT import Fact validation or other helpers from the
public `engine` entrypoint module.

#### Scenario: runtime validates a Fact

- GIVEN runtime code needs Fact shape validation
- WHEN validation is called
- THEN it uses the Fact or runtime input ownership boundary
- AND the dependency graph does not point from runtime back to engine

### Requirement: public behavior remains unchanged

The refactor SHALL preserve the public API, Rule IR, matching behavior, action
behavior, error behavior, and production scan matcher selection.

#### Scenario: existing application executes rules

- GIVEN a caller uses `Engine::from_json(rule_json)?.execute(facts)?`
- WHEN the refactored crate executes
- THEN the public Output and Error behavior remain unchanged
- AND no Network backend selection becomes public
