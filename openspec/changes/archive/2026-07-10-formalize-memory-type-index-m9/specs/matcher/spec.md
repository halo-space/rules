# Spec: Memory Type Index M9

## ADDED Requirements

### Requirement: execution memory owns fact lookup

Each execution SHALL build one execution-local Memory containing facts and a
fact-type index, and matcher candidate selection SHALL query that Memory.

#### Scenario: interleaved fact types

- GIVEN facts of multiple types in interleaved input order
- WHEN a pattern requests one fact type
- THEN Memory returns only facts of that type
- AND their relative input order is preserved

### Requirement: missing types have no candidates

Memory SHALL return an empty candidate set for a fact type absent from the
execution input.

#### Scenario: pattern type is absent

- GIVEN Memory containing only user facts
- WHEN matcher requests order candidates
- THEN no candidates are returned
- AND the rule does not match

### Requirement: execution memory is isolated

Memory and its index SHALL belong to one execution and SHALL NOT be stored in a
Plan Cache or shared by Engine executions.

#### Scenario: same Engine executes different facts

- GIVEN one Engine
- WHEN it executes twice with different fact sets
- THEN each match uses only the facts and type index from its own execution

### Requirement: existing matcher semantics are preserved

The type index SHALL NOT change pattern order, binding expansion, cardinality,
hit ordering, or action execution semantics.

#### Scenario: indexed multi-fact join

- GIVEN a rule joining user and order facts
- WHEN facts satisfy the existing join expression
- THEN the same ordered hits and bindings are produced as before indexing
