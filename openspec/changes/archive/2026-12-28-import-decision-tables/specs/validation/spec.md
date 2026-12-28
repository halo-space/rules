## ADDED Requirements

### Requirement: Host-side decision table import

An independent host tool SHALL convert a bounded UTF-8 CSV sheet into the existing Rule JSON format and validate it using the public rule compiler. It SHALL NOT run rules, invoke host code, dispatch actions or add table-only fields to the definition.

#### Scenario: Preserve the authored order

- **WHEN** the input includes ranks, ties, disabled rows, multiple patterns, or empty action cells
- **THEN** each row produces one rule in source order and each emitted variable, pattern and action keeps its relative column order
- **AND** empty action cells consume no action index, an explicit wildcard retains its fact binding, and a blank predicate is rejected

#### Scenario: Equivalent execution

- **WHEN** the same facts are executed with imported and equivalent handwritten rules
- **THEN** all, first, priority and unique preserve matching, selection, updates, event and command order and policy failures
- **AND** actions observe earlier updates exactly as in the ordinary rule engine

#### Scenario: Forward and reverse source locations

- **WHEN** a host requests the map for a valid input
- **THEN** the tool returns headers, one-based logical record and column numbers, rule IDs and zero-based generated paths separate from the rules
- **AND** a nested expression or template error retains the compiler diagnostic and resolves to its originating cell even after omitted actions or disabled rows

#### Scenario: Fail before publishing output

- **WHEN** CSV structure, metadata, a template, the generated definition or a resource limit is invalid
- **THEN** the tool exits with a diagnostic, including available coordinates, and no partial definition or map
- **AND** input and expanded output are bounded independently
