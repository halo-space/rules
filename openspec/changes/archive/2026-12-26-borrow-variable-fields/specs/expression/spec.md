## ADDED Requirements

### Requirement: Independent variables can borrow immutable JSON fields

Each reached variable source SHALL still be evaluated independently in
declaration scope. A checked field of an immutable fact or prepared payload
MAY be borrowed for the current candidate or action. A slot SHALL NOT retain
a reference to another slot's owned value. Changing candidates SHALL clear
borrowed and owned results alike. Public results SHALL remain owned.

#### Scenario: Aliases, projections and independent calls

- **WHEN** two variables read the same field, an alias references one, and two independent sources call a host function
- **THEN** every reached source observes the same input as before, the alias reuses its source and both reached host calls execute once in demand order
- **AND** short-circuited sources are never read or charged

#### Scenario: Candidate or action changes

- **WHEN** a later candidate has different fields or an assignment changes a prior field
- **THEN** its variable reads see the new data and no previous result
- **AND** a failed read retains the first failing source path and budget name
