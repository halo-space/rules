## ADDED Requirements

### Requirement: Decision identities are charged before copying

A selected record or command SHALL admit borrowed fact identities before
copying their strings into owned output. Each record SHALL consume its
compact JSON size once, using the field order and sorted keys of the public
record. A rejected write SHALL produce the same first excess, error location
and rule as encoding the owned record.

#### Scenario: One long ID is repeated under many names

- **WHEN** a hit has several bindings and its encoded record exceeds the remaining budget
- **THEN** no owned copies of the rejected binding strings are made
- **AND** all selected hit notifications precede the terminal error and the rejected hit runs no actions

#### Scenario: An earlier action fails before another selected record

- **WHEN** the first selected record fits and its action fails
- **THEN** no later record can mask that error
- **AND** completed actions alone receive action notifications

#### Scenario: A command repeats admitted bindings

- **WHEN** a command would exceed the remaining budget before rendering its arguments
- **THEN** command count admission takes precedence and an oversized envelope skips argument evaluation
- **AND** a successful command consumes the full record once and leaves final decision validation unchanged
