## ADDED Requirements

### Requirement: incremental matching uses execution scope semantics

The incremental matcher MUST evaluate compiled payloads once when a state is
loaded and MUST expose those values to every Pattern and Action scope used by
that state.

The incremental matcher MUST evaluate each rule's vars in
declaration order after the visible Fact bindings and payloads are inserted into
the candidate scope. It MAY skip vars that the current condition
does not reference.

The compiler MUST reject a var dependency on a Pattern binding that
is not visible at the Pattern or Action use site.

#### Scenario: payload filters an incremental Pattern

- **GIVEN** a rule Pattern references a compiled payload
- **WHEN** an incremental state is loaded and snapshotted
- **THEN** the result matches the primary matcher for the same facts

#### Scenario: future Pattern binding is rejected

- **GIVEN** a var used by an earlier Pattern references a later
  Pattern binding
- **WHEN** the RuleSet is compiled
- **THEN** compilation fails with an unknown Pattern reference error

#### Scenario: var filters an incremental Pattern

- **GIVEN** a rule var references a visible Fact binding
- **WHEN** an incremental state is loaded and snapshotted
- **THEN** the result matches the primary matcher for the same facts
