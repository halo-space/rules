## ADDED Requirements

### Requirement: Join scopes follow candidate selection

The matcher SHALL select candidates before allocating an expression scope or
variable slots for a prefix. A confirmed index miss SHALL skip evaluation
without changing visits, binding order, counters or diagnostic locations.

#### Scenario: Empty bucket followed by matches

- **WHEN** a prefix maps to an empty bucket and a later prefix matches
- **THEN** the empty prefix consumes no evaluation scope, host calls or additional visits
- **AND** matching candidates are visited and checked in their original order

#### Scenario: A probe declines

- **WHEN** an index build or a previous key cannot safely exclude candidates
- **THEN** the matcher uses the original ordered scan at the same stage or prefix
- **AND** construction visits remain charged and the next visit limit precedes predicate evaluation
- **AND** the first reached expression error keeps its original location

#### Scenario: Quantified joins

- **WHEN** an exists or not condition depends on a previous binding
- **THEN** it retains scan order, visit counts and first-witness short circuiting
- **AND** an empty candidate list keeps only not prefixes without allocating a condition scope
