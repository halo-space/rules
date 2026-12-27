## ADDED Requirements

### Requirement: Actions borrow evaluated values through staged checks

Assignments and expression fields in event and command templates SHALL avoid copying borrowed value data for the destination until the corresponding staged charge succeeds. They SHALL preserve quotas, target and depth validation, original compact write order, error locations, update visibility and callback order.

#### Scenario: Assignment errors compete

- **WHEN** an assignment would exceed the staged decision budget
- **THEN** quota, expression, target and composed depth errors retain priority in that order
- **AND** a rejected update does not write the fact, emit a successful action callback or rerun the expression

#### Scenario: A template field would not fit

- **WHEN** a borrowed value or completed array exceeds the remaining field budget
- **THEN** the first excessive write and nested path are preserved without materializing that field
- **AND** later expressions are skipped and previously completed action callbacks are preserved

#### Scenario: Successful assignments feed later actions

- **WHEN** a staged update fits
- **THEN** later actions see the updated fact, earlier records retain their independent values and each committed action is observed exactly once
- **AND** complete decision admission still occurs after the final action and may fail separately

#### Scenario: A maintainer compares copy costs

- **WHEN** a host measures assignments and templates
- **THEN** separate allocation and latency runs include success, staged rejection and final decision rejection controls
