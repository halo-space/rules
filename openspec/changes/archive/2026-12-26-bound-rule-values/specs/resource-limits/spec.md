## ADDED Requirements

### Requirement: Rule input depth is independent of expression evaluation

Rule admission SHALL bound each Fact data object to 127 nested JSON containers
before recursively encoding it. Check and execution SHALL use the same
admission logic. A smaller expression depth budget SHALL apply only on use.

#### Scenario: An input contains excessive nesting

- **WHEN** the data of a fact contains a 128th nested object or array
- **THEN** admission reports ResourceLimitExceeded with limit name `fact depth` and the indexed data path before any execution callback
- **AND** all owned facts are safely released even when another error is reported first

#### Scenario: A later item is valid

- **WHEN** a batch contains a rejected item and then a valid item
- **THEN** the next requested item is checked or run independently

### Requirement: Rule values preserve safe JSON depth across writes and calls

The engine SHALL enforce at most 127 nested containers for expression values
and host function results even when configured limits are higher. Smaller
configured phase limits SHALL take precedence. Assignments SHALL preserve the
fact data ceiling, accounting for enclosing objects and arrays at the target.

#### Scenario: A host returns an excessively deep result

- **WHEN** a static or runtime callback returns an over-depth value
- **THEN** the engine safely disposes of it and reports the `function result depth` limit with source context

#### Scenario: A write would exceed the structural ceiling

- **WHEN** the resolved target depth plus the assigned value depth exceeds 127
- **THEN** the engine rejects the action with the `fact depth` limit before modifying the fact or notifying a successful action
- **AND** the same assignment at exactly 127 containers succeeds
