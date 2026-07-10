# Spec: Strict Canonical Input Validation

## ADDED Requirements

### Requirement: duplicate JSON object keys are rejected

The Rule IR loader SHALL reject repeated keys in every JSON object before an
earlier value can be overwritten.

#### Scenario: duplicate rule-set id

- GIVEN Rule JSON containing two top-level `id` members
- WHEN `Engine::from_json` is called
- THEN construction fails with `InvalidSchema`

#### Scenario: duplicate nested Action field

- GIVEN an Action object containing the same field twice
- WHEN `Engine::from_json` is called
- THEN construction fails with `InvalidSchema`

### Requirement: Pattern bindings follow expression identifier syntax

The compiler SHALL accept Pattern bindings only when they are valid expression
identifiers and are not reserved keywords.

#### Scenario: punctuation in a binding

- GIVEN a Pattern with binding `order-item`
- WHEN `Engine::from_json` is called
- THEN construction fails with `InvalidSchema`

#### Scenario: reserved binding

- GIVEN a Pattern with binding `true`
- WHEN `Engine::from_json` is called
- THEN construction fails with `InvalidSchema`

### Requirement: unmatched template closing delimiters are rejected

The compiler SHALL reject an unmatched `}}` in any literal template segment.

#### Scenario: stray delimiter before interpolation

- GIVEN template text `invalid }} {{order.id}}`
- WHEN the Rule is compiled
- THEN construction fails with `InvalidSchema`
- AND the error identifies the active rule
