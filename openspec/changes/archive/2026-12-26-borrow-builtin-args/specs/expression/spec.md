## ADDED Requirements

### Requirement: Borrowed builtin arguments

Read-only value builtins SHALL consume existing immutable JSON arguments
without deep copies while retaining owned temporaries through dispatch.
The evaluator SHALL keep the same order, argument accounting, type checks
and short circuits in static preparation and runtime evaluation.

#### Scenario: A large list is already available

- **WHEN** list.length or list.contains reads a list from a fact, payload or variable
- **THEN** collection borrows that list only within this evaluation
- **AND** each occurrence is charged at its full compact size even on a first-element hit

#### Scenario: Argument failures take precedence over type checks

- **WHEN** collecting the arguments of a read-only builtin
- **THEN** brackets and separators are reserved first and each argument is evaluated and charged left to right
- **AND** a failure stops later calls before dispatch or type checking
- **AND** successful collection preserves existing result bounds and comparison errors

#### Scenario: Temporary values and skipped calls

- **WHEN** an argument is computed or a later argument reads a lazy variable
- **THEN** earlier arguments remain valid through dispatch without leaking across candidates
- **AND** a skipped boolean branch performs no calls or argument charges
