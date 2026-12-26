## ADDED Requirements

### Requirement: Definition errors retain their original field paths

For the same normalized definition, text and owned JSON inputs SHALL report
the same source path. Paths SHALL use the JSON field names, zero-based array
indexes and JSON-quoted brackets for keys that would be ambiguous. Errors
without a more specific JSON location SHALL use `$` for the document root.

#### Scenario: A typed rule or nested action field fails

- **WHEN** a rule contains an invalid rank, a malformed pattern or a missing required action field
- **THEN** the rules error and its snapshot SHALL retain the original field path and compile location, including the original indexes of disabled rules

#### Scenario: A Flow definition fails

- **WHEN** a definition has an invalid node, edge, join source or registration
- **THEN** both `Error::path()` and `error::Info::path()` SHALL identify the failing field or element without inventing an execution step
- **AND** the Flow snapshot SHALL preserve that path through JSON serialization and deserialization

#### Scenario: A decision node contains a malformed rule

- **WHEN** a rule inside a decision configuration fails compilation at `rules[0].rank`
- **THEN** the Flow path SHALL include the node index, `config.rules` and that rule path
- **AND** the original rule source SHALL keep its own relative path and phase

#### Scenario: A failure has no definition field

- **WHEN** a component fails during execution
- **THEN** Flow SHALL preserve node, step and any typed cause without assigning a definition path or changing the execution snapshot shape

#### Scenario: Several action fields are invalid

- **WHEN** a tagged action has more than one invalid field
- **THEN** tag selection SHALL preserve normalized field order so all supported JSON feature combinations report the same first field

#### Scenario: A collection count exceeds its compile limit

- **WHEN** a rule or Flow array exceeds a configured item count
- **THEN** the source path SHALL identify the first excess item in declaration order while preserving the original resource limit diagnostic
