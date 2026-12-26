## ADDED Requirements

### Requirement: Direct variable aliases share one lazy result

A bare reference to a previously declared variable SHALL resolve to the
same lazy slot as its source, transitively. Distinct expressions SHALL have
independent slots. The engine SHALL retain the original variable declarations
for inspection, visibility checks, limit counting and diagnostics.

#### Scenario: A chain is read through different names

- **WHEN** a source invokes a host function and several aliases refer to it
- **THEN** reading the source and its aliases in one scope executes the function once
- **AND** a skipped chain performs no work and consumes no call budget

#### Scenario: An expression fails through an alias

- **WHEN** an alias is the first read of a failing variable
- **THEN** the first error still identifies the original failing declaration
- **AND** projections, argument arrays and constructed values keep their original checks

#### Scenario: A candidate or action changes

- **WHEN** an expression is used on another candidate or after an assignment
- **THEN** the new scope evaluates against current bindings without reusing previous results
- **AND** missing and null semantics and short-circuit order remain unchanged
