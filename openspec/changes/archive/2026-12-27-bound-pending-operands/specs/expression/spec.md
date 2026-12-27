## ADDED Requirements

### Requirement: Borrowed pending operands

During static preparation and execution the evaluator SHALL keep already
evaluated immutable fields borrowed across nested array construction and
pending operands. It SHALL preserve left-to-right evaluation, host argument
order, single evaluation, full logical byte and depth checks, lazy variable
storage costs and original diagnostics when the pending limit admits a value.

#### Scenario: Deferred array in a call

- **WHEN** many calls suspend an array of one input field before reading a variable
- **THEN** the waiting arrays share the field, and the innermost reached type error retains its source path

#### Scenario: Skipped and completed expressions

- **WHEN** boolean short circuit skips an expression or a final operand completes a group
- **THEN** no pending charge is made for that skipped or immediately consumed value, and the host receives the same arguments in the same order
