## ADDED Requirements

### Requirement: Optional host fields

Compiler SHALL accept per-fact-type field declarations for static checking
through validate, compile and compile_cached. Unconfigured definitions and
execution SHALL preserve dynamic behavior. The check SHALL NOT invoke host
functions or retain declarations in an engine.

#### Scenario: Closed, optional and open data

- **WHEN** a rule uses a misspelled field on a closed declared object, including in a presence test or safe access
- **THEN** compilation fails at the original expression with the rule id and offending path
- **AND** declared optional fields, unlisted fact types and extra keys of open objects remain usable

#### Scenario: Array items, aliases and identity

- **WHEN** a path uses an array index, quoted key or variable alias
- **THEN** the checker follows its declared shape, distinguishes identity from data and checks traversal kinds without assuming a particular array length

#### Scenario: Known conflicts

- **WHEN** an applicable rule contains incompatible known operands, a non-boolean predicate, a wrong builtin argument or an incompatible assignment
- **THEN** the compiler reports a compile error on the variable, condition, target, value or nested template field
- **AND** it checks disabled rules and untaken expressions without inferring a custom function's result

#### Scenario: No declarations

- **WHEN** no field list was supplied
- **THEN** unknown nested keys, missing and null semantics, short circuits, host calls, error phases and execution remain unchanged
