## ADDED Requirements

### Requirement: Equality borrows completed literal arrays

Equality and inequality SHALL compare fully evaluated array operands without cloning borrowed elements into temporary JSON arrays. They SHALL preserve expression evaluation order, logical budgets, strict type errors and ordered comparison. Existing JSON pairs SHALL retain their direct iterative comparison.

#### Scenario: Large borrowed elements appear repeatedly

- **WHEN** a literal array references a large field multiple times and is compared with another literal or a JSON array
- **THEN** each occurrence still consumes its logical value budget
- **AND** comparison uses borrowed elements with traversal storage determined by nesting rather than field size

#### Scenario: Evaluation precedes comparison

- **WHEN** operands differ at the first element or in length and a later reached expression fails evaluation or a limit
- **THEN** the evaluation failure retains its original priority, location and callback order
- **AND** an outer boolean short-circuit still skips an unreachable comparison

#### Scenario: A type mismatch is conditional

- **WHEN** both operands have been evaluated
- **THEN** unequal lengths or an earlier unequal element skip later type mismatches
- **AND** a reached mismatch retains its original left and right types for both operators

#### Scenario: A maintainer measures the change

- **WHEN** comparing implementations on the same complete execution workloads
- **THEN** allocation calls and peak additional bytes are measured separately from latency, with existing JSON arrays and scalar controls
