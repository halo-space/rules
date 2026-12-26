## ADDED Requirements

### Requirement: Shared bindings preserve ordered expansion

The matcher SHALL preserve logical rows, candidate and prefix ordering, policy
selection, first errors, statistics and sorted identity fields when expanding
shared prefixes. A binding SHALL identify the same fact through action writes.

#### Scenario: Siblings from the same prefix

- **WHEN** a pattern extends a prefix with multiple matching facts
- **THEN** each row has an independent last binding and the same prior identities
- **AND** subsequent quantified patterns retain no witness binding
- **AND** matches and command bindings are ordered by name

#### Scenario: Completion before selection

- **WHEN** a later candidate raises an error or crosses a matching budget
- **THEN** that error is reported even when first policy already has a hit
- **AND** a successful run counts every logical visit, partial binding and hit
