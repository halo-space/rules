## ADDED Requirements

### Requirement: Rule preflight accepts borrowed facts

`Engine::check` and each item of `Engine::check_batch` SHALL accept `&Fact`,
`&[Fact]`, `&Vec<Fact>` and `&[Fact; N]` through `fact::Check` without copying
facts or JSON trees. Existing `fact::Input` implementations SHALL be accepted
without additional host code. Execution SHALL retain its owned input contract.

#### Scenario: Check and then execute

- **WHEN** a caller checks a borrowed fact or group and then moves the original into execution
- **THEN** the check leaves the input unchanged and execution validates the current contents again

#### Scenario: Group boundaries belong to the iterator

- **WHEN** a caller checks a batch of references to facts or slices
- **THEN** each requested item is validated independently using item-local indices and budgets
- **AND** stopping iteration leaves later items unrequested

#### Scenario: A host conversion fails

- **WHEN** a custom input reports a conversion error with its own field path
- **THEN** single check, batch check and execution report that same path and fact phase
